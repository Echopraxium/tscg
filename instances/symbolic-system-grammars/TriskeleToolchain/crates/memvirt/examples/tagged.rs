// memvirt/examples/tagged.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Cost of tagged C pointers, compared with a check of the memory limit only.
use memvirt::tagged::TaggedMemory;
use std::{hint::black_box, time::Instant};

trait Bytes {
    fn get<const N: usize>(&self, p: u64) -> [u8; N];
}
struct LimitOnly(Vec<u8>);
impl Bytes for LimitOnly {
    #[inline(always)]
    fn get<const N: usize>(&self, p: u64) -> [u8; N] {
        let at = p as u32 as usize;
        self.0[at..at + N].try_into().unwrap()
    }
}
impl<const E: bool> Bytes for TaggedMemory<E> {
    #[inline(always)]
    fn get<const N: usize>(&self, p: u64) -> [u8; N] {
        self.load(p).expect("correct program")
    }
}

/// Minimal interpreter with one register bank, as in a C virtual machine.
#[derive(Clone, Copy)]
enum Op {
    Add(u8, u8),
    AddI(u8, i64),
    Load1(u8, u8),
    Load8(u8, u8, i64),
    JumpIfLess(u8, u8, u32),
}
fn interpret<M: Bytes>(m: &M, prog: &[Op], mut r: [u64; 8]) -> u64 {
    let mut pc = 0;
    while let Some(&op) = prog.get(pc) {
        pc += 1;
        match op {
            Op::Add(d, a) => r[d as usize & 7] = r[d as usize & 7].wrapping_add(r[a as usize & 7]),
            Op::AddI(d, v) => r[d as usize & 7] = r[d as usize & 7].wrapping_add(v as u64),
            Op::Load1(d, a) => r[d as usize & 7] = m.get::<1>(r[a as usize & 7])[0] as u64,
            Op::Load8(d, a, off) => r[d as usize & 7] = u64::from_le_bytes(m.get(r[a as usize & 7].wrapping_add(off as u64))),
            Op::JumpIfLess(a, b, t) => if r[a as usize & 7] < r[b as usize & 7] { pc = t as usize },
        }
    }
    r[0]
}

const HOPS: u64 = 2_000_000;

fn compare(title: &str, ops: u64, runs: [&dyn Fn() -> u64; 3]) {
    let mut t = [const { Vec::new() }; 3];
    let expect = runs[0]();
    for _ in 0..21 {
        for (k, f) in runs.iter().enumerate() {
            let t0 = Instant::now();
            assert_eq!(black_box(f()), expect);
            t[k].push(t0.elapsed().as_nanos() as f64 / ops as f64);
        }
    }
    let m = t.map(|mut v: Vec<f64>| { v.sort_by(f64::total_cmp); v[v.len() / 2] });
    println!("{title:<34} {:>6.2} ns {:>7.2} ns x{:.2} {:>7.2} ns x{:.2}", m[0], m[1], m[1] / m[0], m[2], m[2] / m[0]);
}

/// Same data in the three memories, and the pointer to start from in each.
fn three(build: impl Fn(&mut dyn FnMut(usize) -> u64, &mut Vec<(u64, u64)>) -> u64) -> (LimitOnly, TaggedMemory<false>, TaggedMemory<true>, u64) {
    let (mut a, mut b) = (TaggedMemory::<false>::new(0, 16 << 20), TaggedMemory::<true>::new(0, 16 << 20));
    let (mut wa, mut wb) = (Vec::new(), Vec::new());
    let start = build(&mut |n| a.malloc(n), &mut wa);
    assert_eq!(build(&mut |n| b.malloc(n), &mut wb), start); // same allocator, same tags
    for (p, v) in wa { a.store(p, v.to_le_bytes()).unwrap(); }
    for (p, v) in wb { b.store(p, v.to_le_bytes()).unwrap(); }
    (LimitOnly(b.raw().to_vec()), a, b, start)
}

fn bytes<M: Bytes>(m: &M, p: u64, n: u64) -> u64 {
    let mut s = 0;
    for _ in 0..500 { let p = black_box(p); for i in 0..n { s += m.get::<1>(p + i)[0] as u64; } }
    s
}
fn walk<M: Bytes>(m: &M, mut p: u64) -> u64 {
    let mut s = 0u64;
    for _ in 0..HOPS { s = s.wrapping_add(u64::from_le_bytes(m.get(p))); p = u64::from_le_bytes(m.get(p + 8)); }
    s
}

fn main() {
    println!("{:<34} {:>9} {:>16} {:>16}", "", "limit", "to 16 bytes", "to the byte");
    let n = 4096u64;
    let (l, g, e, p) = three(|malloc, w| {
        let p = malloc(n as usize);
        for i in 0..n / 8 { w.push((p + i * 8, i.wrapping_mul(0x9E3779B97F4A7C15))); }
        p
    });
    compare("native, bytes in order", n * 500, [&|| bytes(&l, p, n), &|| bytes(&g, p, n), &|| bytes(&e, p, n)]);
    let prog = [Op::AddI(1, 0), Op::Load1(2, 1), Op::Add(0, 2), Op::AddI(1, 1), Op::JumpIfLess(1, 3, 1)];
    let r = [0, p, 0, p + n, 0, 0, 0, 0];
    compare("interpreted, bytes in order", n, [&|| interpret(&l, &prog, r), &|| interpret(&g, &prog, r), &|| interpret(&e, &prog, r)]);
    for nodes in [256usize, 65536] {
        let (l, g, e, p) = three(|malloc, w| {
            let p: Vec<u64> = (0..nodes).map(|_| malloc(16)).collect();
            let mut order: Vec<usize> = (0..nodes).collect();
            let mut x = 88172645463325252u64;
            for i in (1..nodes).rev() { x ^= x << 13; x ^= x >> 7; x ^= x << 17; order.swap(i, (x % (i as u64 + 1)) as usize); }
            for i in 0..nodes { w.push((p[order[i]], i as u64)); w.push((p[order[i]] + 8, p[order[(i + 1) % nodes]])); }
            p[order[0]]
        });
        compare(&format!("native, list of {nodes}"), HOPS, [&|| walk(&l, p), &|| walk(&g, p), &|| walk(&e, p)]);
        let prog = [Op::Load8(2, 1, 0), Op::Add(0, 2), Op::Load8(1, 1, 8), Op::AddI(4, 1), Op::JumpIfLess(4, 5, 0)];
        let r = [0, p, 0, 0, 0, HOPS, 0, 0];
        compare(&format!("interpreted, list of {nodes}"), HOPS, [&|| interpret(&l, &prog, r), &|| interpret(&g, &prog, r), &|| interpret(&e, &prog, r)]);
    }
}
