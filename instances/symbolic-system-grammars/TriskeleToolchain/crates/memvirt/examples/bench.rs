// memvirt/examples/bench.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.1

//! Cost of supervision against flat memory (arena edge checked) and raw memory (nothing checked).
use memvirt::{heap::{Fault, Heap, Memory}, inline::InlineHeap, linear::Linear, vm::{Cpu, Event, Op, Op::*}};
use std::{hint::black_box, time::Instant};

// SAFETY: `Raw` checks nothing. It is sound only because every program and loop in this
// file stays inside live objects; it must never leave this benchmark.
/// Flat memory without any check on loads and stores. Benchmark only: the programs below are correct.
#[derive(Default)]
struct Raw { words: Vec<u64>, free: [Vec<u64>; 32] }
impl Memory for Raw {
    type Handle = u64;
    const NULL: u64 = 0;
    fn alloc(&mut self, len: i64) -> Result<u64, Fault> {
        let size = (len as usize).next_power_of_two();
        let class = size.trailing_zeros() as usize;
        if let Some(a) = self.free[class].pop() {
            self.words[a as usize..a as usize + size].fill(0);
            return Ok(a);
        }
        self.words.push(class as u64);
        let a = self.words.len();
        self.words.resize(a + size, 0);
        Ok(a as u64)
    }
    fn free(&mut self, a: u64) -> Result<(), Fault> {
        let class = self.words[a as usize - 1];
        self.free[class as usize].push(a);
        Ok(())
    }
    #[inline(always)]
    fn load(&self, a: u64, i: i64) -> Result<i64, Fault> {
        Ok(unsafe { *self.words.get_unchecked((a + i as u64) as usize) } as i64)
    }
    #[inline(always)]
    fn store(&mut self, a: u64, i: i64, v: i64) -> Result<(), Fault> {
        unsafe { *self.words.get_unchecked_mut((a + i as u64) as usize) = v as u64 };
        Ok(())
    }
    #[inline(always)]
    fn load_ref(&self, a: u64, i: i64) -> Result<u64, Fault> { self.load(a, i).map(|v| v as u64) }
    #[inline(always)]
    fn store_ref(&mut self, a: u64, i: i64, v: u64) -> Result<(), Fault> { self.store(a, i, v as i64) }
}

const LEN: i64 = 4096;
const REPS: i64 = 500;
const NODES: usize = 1 << 16;
const HOPS: i64 = 2_000_000;
const CHURN: i64 = 500_000;

fn vm_array() -> Vec<Op> {
    vec![
        Const(0, LEN), Alloc(0, 0), Const(1, 0),
        Store(0, 1, 1), AddI(1, 1, 1), Jlt(1, 0, 3),
        Const(3, 0), Const(4, REPS), Const(5, 0),
        Const(1, 0),
        Load(2, 0, 1), Add(5, 5, 2), AddI(1, 1, 1), Jlt(1, 0, 10),
        AddI(3, 3, 1), Jlt(3, 4, 9),
        Halt(5),
    ]
}
fn vm_churn() -> Vec<Op> {
    vec![
        Const(0, 4), Const(1, 0), Const(2, CHURN), Const(3, 0),
        Alloc(0, 0), Store(0, 3, 1), Load(4, 0, 3), Add(5, 5, 4), Free(0),
        AddI(1, 1, 1), Jlt(1, 2, 4), Halt(5),
    ]
}
fn vm_run<M: Memory>(m: &mut M, prog: &[Op]) -> i64 {
    match Cpu::<M>::default().run(m, black_box(prog), u64::MAX) { Event::Halt(v) => v, e => panic!("{e:?}") }
}

/// Same walk as `chase`, in bytecode.
fn vm_chase<M: Memory>(m: &mut M, start: M::Handle) -> i64 {
    let prog = [Const(6, 0), Const(7, 1), Const(2, HOPS), Load(4, 0, 6), Add(5, 5, 4), LoadRef(0, 0, 7), AddI(1, 1, 1), Jlt(1, 2, 3), Halt(5)];
    let mut cpu = Cpu::<M>::default();
    cpu.p[0] = start;
    match cpu.run(m, black_box(&prog), u64::MAX) { Event::Halt(v) => v, e => panic!("{e:?}") }
}

/// Ring of `n` nodes [value, next] linked in shuffled order.
fn ring<M: Memory>(m: &mut M, n: usize) -> M::Handle {
    let nodes: Vec<_> = (0..n).map(|_| m.alloc(2).unwrap()).collect();
    let mut order: Vec<usize> = (0..n).collect();
    let mut x = 88172645463325252u64;
    for i in (1..n).rev() {
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        order.swap(i, (x % (i as u64 + 1)) as usize);
    }
    for i in 0..n {
        m.store(nodes[order[i]], 0, i as i64).unwrap();
        m.store_ref(nodes[order[i]], 1, nodes[order[(i + 1) % n]]).unwrap();
    }
    nodes[order[0]]
}
fn chase<M: Memory>(m: &M, start: M::Handle) -> i64 {
    let (mut h, mut s) = (start, 0i64);
    for _ in 0..HOPS { s = s.wrapping_add(m.load(h, 0).unwrap()); h = m.load_ref(h, 1).unwrap(); }
    s
}
fn array<M: Memory>(m: &mut M) -> M::Handle {
    let a = m.alloc(LEN).unwrap();
    for i in 0..LEN { m.store(a, i, i).unwrap(); }
    a
}
fn sum<M: Memory>(m: &M, a: M::Handle) -> i64 {
    let mut s = 0i64;
    for _ in 0..REPS { let a = black_box(a); for i in 0..LEN { s = s.wrapping_add(m.load(a, i).unwrap()); } }
    s
}

/// Interleaved runs; keeps the median of each, in ns per operation.
fn compare(title: &str, ops: i64, runs: &mut [(&str, Box<dyn FnMut() -> i64>)]) {
    let mut t = vec![Vec::new(); runs.len()];
    let mut expect = None;
    for _ in 0..21 {
        for (k, (_, f)) in runs.iter_mut().enumerate() {
            let t0 = Instant::now();
            let v = black_box(f());
            t[k].push(t0.elapsed().as_nanos() as f64 / ops as f64);
            assert_eq!(*expect.get_or_insert(v), v, "results differ");
        }
    }
    println!("\n{title}");
    let mut base = 0.0;
    for (k, (name, _)) in runs.iter().enumerate() {
        t[k].sort_by(f64::total_cmp);
        let med = t[k][t[k].len() / 2];
        if k == 0 { base = med }
        println!("  {name:<24} {med:>7.2} ns   x{:.2}", med / base);
    }
}

fn main() {
    let big = 1 << 24;
    compare("VM, array sum (per element)", LEN * REPS, &mut [
        ("raw", Box::new(|| vm_run(&mut Raw::default(), &vm_array()))),
        ("flat", Box::new(|| vm_run(&mut Linear::default(), &vm_array()))),
        ("slot table", Box::new(move || vm_run(&mut Heap::new(big), &vm_array()))),
        ("inline header", Box::new(move || vm_run(&mut InlineHeap::new(big), &vm_array()))),
    ]);
    compare("VM, alloc/store/load/free (per cycle)", CHURN, &mut [
        ("raw", Box::new(|| vm_run(&mut Raw::default(), &vm_churn()))),
        ("flat", Box::new(|| vm_run(&mut Linear::default(), &vm_churn()))),
        ("slot table", Box::new(move || vm_run(&mut Heap::new(big), &vm_churn()))),
        ("inline header", Box::new(move || vm_run(&mut InlineHeap::new(big), &vm_churn()))),
    ]);
    let (mut a, mut b, mut c, mut d, mut e) = (Raw::default(), Linear::default(), Heap::new(big), Heap::new(big), InlineHeap::new(big));
    let (ha, hb, hc, hd, he) = (array(&mut a), array(&mut b), array(&mut c), array(&mut d), array(&mut e));
    compare("Native, array sum (per element)", LEN * REPS, &mut [
        ("raw", Box::new(move || sum(&a, ha))),
        ("flat", Box::new(move || sum(&b, hb))),
        ("slot table", Box::new(move || sum(&c, hc))),
        ("inline header", Box::new(move || sum(&e, he))),
        ("slot table, checked once", Box::new(move || {
            let mut s = 0i64;
            for _ in 0..REPS { for &w in d.view(black_box(hd)).unwrap() { s = s.wrapping_add(w as i64); } }
            s
        })),
    ]);
    for n in [256, NODES] {
        let (mut a, mut b, mut c, mut d) = (Raw::default(), Linear::default(), Heap::new(big), InlineHeap::new(big));
        let (ha, hb, hc, hd) = (ring(&mut a, n), ring(&mut b, n), ring(&mut c, n), ring(&mut d, n));
        compare(&format!("VM, shuffled linked list, {n} nodes (per hop)"), HOPS, &mut [
            ("raw", Box::new(move || vm_chase(&mut a, ha))),
            ("flat", Box::new(move || vm_chase(&mut b, hb))),
            ("slot table", Box::new(move || vm_chase(&mut c, hc))),
            ("inline header", Box::new(move || vm_chase(&mut d, hd))),
        ]);
        let (mut a, mut b, mut c, mut d) = (Raw::default(), Linear::default(), Heap::new(big), InlineHeap::new(big));
        let (ha, hb, hc, hd) = (ring(&mut a, n), ring(&mut b, n), ring(&mut c, n), ring(&mut d, n));
        compare(&format!("Native, shuffled linked list, {n} nodes (per hop)"), HOPS, &mut [
            ("raw", Box::new(move || chase(&a, ha))),
            ("flat", Box::new(move || chase(&b, hb))),
            ("slot table", Box::new(move || chase(&c, hc))),
            ("inline header", Box::new(move || chase(&d, hd))),
        ]);
    }
}
