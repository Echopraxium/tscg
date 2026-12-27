// memvirt/examples/strict.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.1

//! Tracking reads: what it prevents, then what it costs compared with `Exclusive`.
use memvirt::{branch::{Branch, BranchMemory, Handle, Merge, Shared, SharedRef}, heap::Fault, inline::InlineHeap, vm::{Cpu, Event, Op::*}};
use std::{hint::black_box, time::Instant};

const LEN: i64 = 4096;
const REPS: i64 = 500;

fn compare(title: &str, mut f: impl FnMut(&mut Branch, SharedRef) -> i64) {
    let mut t = [Vec::new(), Vec::new()];
    for _ in 0..21 {
        for (k, rule) in [Merge::Exclusive, Merge::Strict].into_iter().enumerate() {
            let mut s = Shared::new();
            let x = s.add(rule, (0..LEN).collect());
            let mut b = s.fork();
            let t0 = Instant::now();
            black_box(f(&mut b, x));
            t[k].push(t0.elapsed().as_nanos() as f64 / (LEN * REPS) as f64);
        }
    }
    let [e, s] = t.map(|mut v| { v.sort_by(f64::total_cmp); v[v.len() / 2] });
    println!("  {title:<28} {e:>6.2} ns {s:>6.2} ns   x{:.2}", s / e);
}

fn main() {
    println!("== 1. Two doctors on call; each may leave if the other one stays");
    for rule in [Merge::Exclusive, Merge::Strict] {
        let mut s = Shared::new();
        let on_call = s.add(rule, vec![1, 1]);
        let leave = |me: i64| move |b: &mut Branch| -> Result<(), Fault> {
            if b.load(on_call, 0)? + b.load(on_call, 1)? == 2 { b.store(on_call, me, 0)?; }
            Ok(())
        };
        let rounds: Vec<_> = s.settle(&[leave(0), leave(1)]).iter().map(|e| e.round).collect();
        println!("{:<10} on call: {:?}, settled in rounds {rounds:?}", format!("{rule:?}"), s.get(on_call));
    }

    println!("\n== 2. Cost per read           Exclusive    Strict");
    compare("native, in order", |b, x| {
        let mut s = 0i64;
        for _ in 0..REPS { for i in 0..LEN { s = s.wrapping_add(b.load(x, i).unwrap()); } }
        s
    });
    compare("native, random", |b, x| {
        let (mut s, mut r) = (0i64, 88172645463325252u64);
        for _ in 0..REPS * LEN { r ^= r << 13; r ^= r >> 7; r ^= r << 17; s = s.wrapping_add(b.load(x, (r >> 32) as i64 % LEN).unwrap()); }
        s
    });
    compare("native, whole object (view)", |b, x| {
        let mut s = 0i64;
        for _ in 0..REPS { for page in black_box(b.view(x).unwrap()).chunks() { for v in page { s = s.wrapping_add(*v); } } }
        s
    });
    let prog = [Const(0, LEN), Const(3, 0), Const(4, REPS), Const(1, 0), Load(2, 0, 1), Add(5, 5, 2), AddI(1, 1, 1), Jlt(1, 0, 4), AddI(3, 3, 1), Jlt(3, 4, 3), Halt(5)];
    compare("bytecode, in order", |b, x| {
        let mut cpu = Cpu::default();
        cpu.p[0] = Handle::Shared(x);
        match cpu.run(&mut BranchMemory { local: InlineHeap::new(64), branch: b }, black_box(&prog), u64::MAX) { Event::Halt(v) => v, e => panic!("{e:?}") }
    });

    println!("\n== 3. Contention: 8 tasks, each moves 1 unit between 2 random accounts, 200 times over");
    for accounts in [4, 64, 1024] {
        let mut s = Shared::new();
        let bank = s.add(Merge::Strict, vec![100; accounts]);
        let mut r = 88172645463325252u64;
        let mut rnd = || { r ^= r << 13; r ^= r >> 7; r ^= r << 17; ((r >> 20) % accounts as u64) as i64 };
        let mut runs = 0;
        for _ in 0..200 {
            let tasks: Vec<_> = (0..8).map(|_| {
                let (from, to) = (rnd(), rnd());
                move |b: &mut Branch| {
                    let v = b.load(bank, from)?;
                    if v > 0 { b.store(bank, from, v - 1)?; let w = b.load(bank, to)?; b.store(bank, to, w + 1)?; }
                    Ok(())
                }
            }).collect();
            runs += s.settle(&tasks).iter().map(|e| e.round).sum::<usize>();
        }
        println!("{accounts:>5} accounts: {:.2} runs per task, total still {}", runs as f64 / 1600.0, s.get(bank).iter().sum::<i64>());
        assert_eq!(s.get(bank).iter().sum::<i64>(), 100 * accounts as i64);
    }
}
