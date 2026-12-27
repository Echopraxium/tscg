// memvirt/examples/transactions.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Atomic functions and invariants: a demo, then what they cost.
use memvirt::{branch::{Handle, Merge, Shared}, heap::{Commit, Memory}, transaction::{Abort, Store, TaskMemory}, vm::{Cpu, Event, Op::*, BROKEN}};
use std::{hint::black_box, sync::Mutex, thread, time::Instant};

const MOVES: usize = 200_000; // per thread

fn median(mut f: impl FnMut() -> f64) -> f64 {
    let mut t: Vec<f64> = (0..9).map(|_| f()).collect();
    t.sort_by(f64::total_cmp);
    t[4]
}

/// Pseudo-random pairs of accounts, different for each thread.
fn pairs(thread: usize, accounts: usize, mut f: impl FnMut(usize, usize)) {
    let mut x = 0x9E3779B97F4A7C15u64.wrapping_mul(thread as u64 + 1);
    let mut rnd = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 32) as usize % accounts };
    for _ in 0..MOVES { f(rnd(), rnd()); }
}

fn main() {
    println!("== 1. An atomic function in bytecode, and an invariant");
    let mut s = Shared::new();
    let accounts = s.add(Merge::Strict, vec![50, 0]);
    s.invariant("no debt", &[accounts], |o| o[0].iter().all(|v| *v >= 0));
    let store = Store::new(s);
    // Three withdrawals of 20 from an account of 50; the program never looks at the balance.
    let prog = [
        Const(1, 0), Const(2, 1), Const(3, 0), Const(4, 3), Const(12, BROKEN), Const(8, 0),
        /*6*/ CallAtomic(11, 9), Jlt(9, 12, 9), AddI(8, 8, 1), /*9*/ AddI(3, 3, 1), Jlt(3, 4, 6),
        /*11: also the exit*/ Jlt(3, 4, 13), Halt(8),
        Load(6, 0, 1), AddI(6, 6, -20), Store(0, 1, 6), Load(6, 0, 2), AddI(6, 6, 20), Store(0, 2, 6), Ret,
    ];
    let mut cpu = Cpu::default();
    cpu.p[0] = Handle::Shared(accounts);
    let end = cpu.run(&mut TaskMemory::new(&store, 64), &prog, 1000);
    println!("refused: {end:?}, accounts: {:?}", store.atomic(|b| Ok(b.view(accounts)?.to_vec())).unwrap().value);
    println!("from Rust: {:?}", store.atomic(|b| b.store(accounts, 0, -1)).map(|d| d.value) as Result<(), Abort>);

    println!("\n== 2. Private memory, in bytecode (write + read, in a loop)");
    const N: i64 = 1_000_000;
    let body = [Store(1, 0, 1), Load(2, 1, 0), AddI(1, 1, 1), Jlt(1, 3, 0)];
    let time = |inside: bool| median(|| {
        let mut m = TaskMemory::new(&store, 64);
        let mut cpu = Cpu::default();
        cpu.p[1] = m.alloc(1).unwrap();
        cpu.r[3] = N;
        if inside { m.begin().unwrap(); }
        let t0 = Instant::now();
        assert!(matches!(cpu.run(&mut m, black_box(&body), u64::MAX), Event::BadProgram(4))); // falls off the end
        if inside { assert_eq!(m.commit(), Ok(Commit::Done)); }
        t0.elapsed().as_nanos() as f64 / N as f64
    });
    println!("  outside a transaction {:>6.1} ns\n  inside (journal)      {:>6.1} ns", time(false), time(true));

    let threads = thread::available_parallelism().map_or(2, |n| n.get()).clamp(2, 8);
    println!("\n== 3. Transfers between two random accounts, {threads} threads (time per transfer, all threads together)");
    println!("  accounts      lock   transaction   runs per transfer");
    for n in [16, 256, 4096] {
        let per = |t0: Instant| t0.elapsed().as_nanos() as f64 / (MOVES * threads) as f64;
        let lock = median(|| {
            let v = Mutex::new(vec![100i64; n]);
            let t0 = Instant::now();
            thread::scope(|s| for t in 0..threads { let v = &v; s.spawn(move || pairs(t, n, |a, b| { let mut v = v.lock().unwrap(); v[a] -= 1; v[b] += 1; })); });
            per(t0)
        });
        let mut runs = 0;
        let tx = median(|| {
            let mut s = Shared::new();
            let x = s.add(Merge::Strict, vec![100; n]);
            let store = Store::new(s);
            let t0 = Instant::now();
            runs = thread::scope(|s| {
                let t: Vec<_> = (0..threads).map(|t| { let store = &store; s.spawn(move || {
                    let mut runs = 0u64;
                    pairs(t, n, |from, to| {
                        runs += store.atomic(|b| {
                            let v = b.load(x, from as i64)?;
                            b.store(x, from as i64, v - 1)?;
                            let v = b.load(x, to as i64)?;
                            b.store(x, to as i64, v + 1)
                        }).unwrap().runs as u64;
                    });
                    runs
                })}).collect();
                t.into_iter().map(|t| t.join().unwrap()).sum()
            });
            let time = per(t0);
            assert_eq!(store.into_inner().get(x).iter().sum::<i64>(), 100 * n as i64);
            time
        });
        println!("  {n:>8} {lock:>6.0} ns   {tx:>8.0} ns   {:.2}", runs as f64 / (MOVES * threads) as f64);
    }
}
