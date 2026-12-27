// memvirt/tests/transaction.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.1

use memvirt::{branch::{Branch, Handle, Merge::{self, *}, Outcome, Refusal, Shared, SharedRef}, heap::{Commit, Fault, Heap, Memory}, transaction::{Abort, Store, TaskMemory}, vm::{Cpu, Event, Op::{self, *}, BROKEN, CANCELLED, COMMITTED}};
use std::{cell::Cell, sync::Barrier, thread};

fn one(rule: Merge, data: Vec<i64>) -> (Shared, SharedRef) {
    let mut s = Shared::new();
    let x = s.add(rule, data);
    (s, x)
}
fn cpu<'a>(x: SharedRef) -> Cpu<TaskMemory<'a>> {
    let mut c = Cpu::default();
    c.p[0] = Handle::Shared(x);
    c
}
fn someone_on_call(s: &mut Shared, x: SharedRef) {
    s.invariant("someone on call", &[x], |o| o[0].iter().sum::<i64>() >= 1);
}

#[test]
fn an_invariant_stops_write_skew_even_with_exclusive() {
    let (mut s, x) = one(Exclusive, vec![1, 1]);
    someone_on_call(&mut s, x);
    let leave = |me: i64| move |b: &mut Branch| {
        if b.load(x, 0)? + b.load(x, 1)? == 2 { b.store(x, me, 0)?; }
        Ok(())
    };
    assert_eq!(s.rendezvous(&[leave(0), leave(1)]), [Outcome::Merged, Outcome::Broken("someone on call")]);
    assert_eq!(s.get(x), [0, 1]);
    // On stale data the task runs again; on current data the refusal is final.
    let (mut s, x) = one(Exclusive, vec![1, 1]);
    someone_on_call(&mut s, x);
    let end = s.settle(&[leave(0), leave(1)]);
    assert_eq!((end[1].outcome.clone(), end[1].round), (Outcome::Merged, 2));
    let end = s.settle(&[|b: &mut Branch| b.store(x, 1, 0)]);
    assert_eq!((end[0].outcome.clone(), end[0].round), (Outcome::Broken("someone on call"), 1));
}

#[test]
fn an_invariant_can_link_objects() {
    let mut s = Shared::new();
    let (stock, sold, other) = (s.add(Sum, vec![5]), s.add(Sum, vec![0]), s.add(Sum, vec![0]));
    s.invariant("nothing lost", &[stock, sold], |o| o[0][0] + o[1][0] == 5);
    let mut b = s.fork();
    b.store(stock, 0, 4).unwrap();
    assert_eq!(s.join(b), Err(Refusal::Broken("nothing lost")));
    let mut b = s.fork();
    for (r, v) in [(stock, 4), (sold, 1), (other, 9)] { b.store(r, 0, v).unwrap(); }
    s.join(b).unwrap();
    assert_eq!((s.get(stock)[0], s.get(sold)[0], s.version()), (4, 1, 1));
}

#[test]
#[should_panic(expected = "already broken")]
fn a_false_invariant_is_refused() {
    let (mut s, x) = one(Sum, vec![0]);
    someone_on_call(&mut s, x);
}

#[test]
fn shared_objects_need_a_transaction_and_private_ones_do_not() {
    let (s, x) = one(Strict, vec![0]);
    let store = Store::new(s);
    let run = |prog: &[Op]| cpu(x).run(&mut TaskMemory::new(&store, 64), prog, 1000);
    assert_eq!(run(&[Load(1, 0, 0), Halt(1)]), Event::Fault(Fault::NoTransaction, 0));
    assert_eq!(run(&[Store(0, 0, 0), Halt(1)]), Event::Fault(Fault::NoTransaction, 0));
    assert_eq!(run(&[Cancel]), Event::Fault(Fault::NoTransaction, 0));
    assert_eq!(run(&[Const(1, 1), Alloc(1, 1), Store(1, 0, 1), Load(2, 1, 0), Halt(2)]), Event::Halt(1));
    // A memory without shared objects has no atomic functions, but has plain ones.
    let prog = [Const(0, 2), Call(3), Halt(0), Add(0, 0, 0), Ret];
    assert_eq!(Cpu::<Heap>::default().run(&mut Heap::new(8), &prog, 100), Event::Halt(4));
    assert_eq!(Cpu::<Heap>::default().run(&mut Heap::new(8), &[CallAtomic(1, 0), Ret], 100), Event::Fault(Fault::NoTransaction, 0));
    assert_eq!(Cpu::<Heap>::default().run(&mut Heap::new(8), &[Call(0)], 1 << 20), Event::Fault(Fault::StackOverflow, 0));
    assert_eq!(Cpu::<Heap>::default().run(&mut Heap::new(8), &[Ret], 100), Event::BadProgram(0));
}

#[test]
fn effects_are_refused_inside() {
    let (s, x) = one(Strict, vec![0]);
    let store = Store::new(s);
    for effect in [Send(0, 0), Recv(0), Halt(0)] {
        let prog = [CallAtomic(2, 9), Halt(9), effect, Ret];
        assert_eq!(cpu(x).run(&mut TaskMemory::new(&store, 64), &prog, 100), Event::Fault(Fault::EffectInTransaction, 2));
    }
}

/// Interference is forced at a chosen instruction: the function must run again on fresh data,
/// and its private counter must count one call, not two attempts.
#[test]
fn a_retry_leaves_nothing_behind() {
    let (s, x) = one(Strict, vec![10]);
    let store = Store::new(s);
    let prog = [
        Const(1, 1), Alloc(1, 1), Const(7, 5), CallAtomic(6, 9), Load(8, 1, 0), Halt(8),
        // 6: private += 1; r7 += 1; shared *= 2
        Load(2, 1, 0), AddI(2, 2, 1), Store(1, 0, 2), AddI(7, 7, 1), Load(3, 0, 0), Add(3, 3, 3), Store(0, 0, 3), Ret,
    ];
    let mut mem = TaskMemory::new(&store, 64);
    let mut c = cpu(x);
    assert_eq!(c.run(&mut mem, &prog, 10), Event::OutOfFuel); // stopped inside the function
    store.atomic(|b| b.store(x, 0, 100)).unwrap();
    assert_eq!(c.run(&mut mem, &prog, 1000), Event::Halt(1));
    assert_eq!((mem.retries, mem.commits, c.r[7], c.r[9]), (1, 1, 6, COMMITTED));
    drop(mem);
    assert_eq!(store.into_inner().get(x), [200]);
}

#[test]
fn cancel_and_broken_restore_everything() {
    for (exit, status) in [(Cancel, CANCELLED), (Ret, BROKEN)] {
        let (mut s, x) = one(Strict, vec![5]);
        s.invariant("positive", &[x], |o| o[0][0] >= 0);
        let store = Store::new(s);
        let prog = [
            Const(1, 1), Const(2, 42), Alloc(1, 1), Store(1, 0, 2), CallAtomic(7, 9), Load(8, 1, 0), Halt(8),
            // 7: spoil private memory, a register and the shared object, through an inner atomic call
            CallAtomic(9, 10), exit,
            Const(2, -1), Store(1, 0, 2), Free(1), Store(0, 0, 2), Ret,
        ];
        let mut mem = TaskMemory::new(&store, 64);
        let mut c = cpu(x);
        assert_eq!(c.run(&mut mem, &prog, 1000), Event::Halt(42));
        assert_eq!((c.r[2], c.r[9], mem.retries), (42, status, 0));
        drop(mem);
        assert_eq!(store.into_inner().get(x), [5]);
    }
}

/// Random private changes, undone: every object is back, tags included, and nothing new survives.
#[test]
fn rollback_restores_private_memory() {
    let (s, _) = one(Strict, vec![0]);
    let store = Store::new(s);
    let mut m = TaskMemory::new(&store, 1 << 20);
    let mut r = 0x9E3779B97F4A7C15u64;
    let mut rnd = move |n: usize| { r ^= r << 13; r ^= r >> 7; r ^= r << 17; (r >> 11) as usize % n };
    let mut live: Vec<(Handle, i64)> = Vec::new();
    for round in 0..2000 {
        let see = |m: &TaskMemory, live: &[(Handle, i64)]| -> Vec<_> {
            live.iter().flat_map(|&(h, n)| (0..n).map(move |i| (h, i))).map(|(h, i)| (m.load(h, i), m.load_ref(h, i))).collect()
        };
        let before = see(&m, &live);
        let mut now = live.clone();
        let mut fresh = Vec::new();
        let commit = round % 3 == 0;
        m.begin().unwrap();
        for _ in 0..rnd(12) {
            match rnd(5) {
                0..=1 if now.len() < 40 => {
                    let n = 1 + if rnd(6) == 0 { 60 + rnd(20) } else { rnd(5) } as i64;
                    let h = m.alloc(n).unwrap();
                    now.push((h, n));
                    fresh.push(h);
                }
                2 if !now.is_empty() => { let (h, _) = now.swap_remove(rnd(now.len())); m.free(h).unwrap(); assert_eq!(m.load(h, 0), Err(Fault::StaleRef)); }
                _ if !now.is_empty() => {
                    let ((h, n), (v, _)) = (now[rnd(now.len())], now[rnd(now.len())]);
                    let i = rnd(n as usize) as i64;
                    if rnd(2) == 0 { m.store(h, i, rnd(100) as i64).unwrap(); } else { m.store_ref(h, i, v).unwrap(); }
                }
                _ => {}
            }
        }
        if commit {
            let after = see(&m, &now);
            assert_eq!(m.commit(), Ok(Commit::Done));
            assert_eq!(see(&m, &now), after);
            live = now;
        } else {
            m.rollback();
            assert_eq!(see(&m, &live), before);
            for h in fresh { assert_eq!(m.load(h, 0), Err(Fault::StaleRef)); }
        }
    }
}

#[test]
fn bytecode_transfers_keep_the_total() {
    const N: i64 = 8;
    let (mut s, x) = one(Strict, vec![3; N as usize]);
    s.invariant("total", &[x], |o| o[0].iter().sum::<i64>() == 3 * N);
    s.invariant("no debt", &[x], |o| o[0].iter().all(|v| *v >= 0));
    let store = Store::new(s);
    let (commits, refused) = thread::scope(|scope| {
        let t: Vec<_> = (0..4i64).map(|k| {
            let store = &store;
            scope.spawn(move || {
                // 2000 times: move units from account r1 to r2 without checking the balance; count refusals.
                // The last thread asks for more than the bank holds: always refused.
                let units = if k == 3 { 100 } else { 2 };
                let prog = [
                    Const(1, k), Const(2, k + 3), Const(3, 0), Const(4, 2000), Const(5, N), Const(8, 0), Const(12, BROKEN),
                    /*7*/ CallAtomic(20, 9),
                    Jlt(9, 12, 10), AddI(8, 8, 1),
                    /*10*/ AddI(1, 1, 1), Jlt(1, 5, 13), Const(1, 0),
                    /*13*/ AddI(2, 2, 3), Jlt(2, 5, 16), AddI(2, 2, -N),
                    /*16*/ AddI(3, 3, 1), Jlt(3, 4, 7), Halt(8), Halt(8),
                    /*20*/ Load(6, 0, 1), AddI(6, 6, -units), Store(0, 1, 6), Load(6, 0, 2), AddI(6, 6, units), Store(0, 2, 6), Ret,
                ];
                let mut m = TaskMemory::new(store, 64);
                let Event::Halt(refused) = cpu(x).run(&mut m, &prog, u64::MAX) else { panic!() };
                (m.commits, refused as u64)
            })
        }).collect();
        t.into_iter().map(|t| t.join().unwrap()).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
    });
    assert_eq!(commits + refused, 8000);
    assert!(commits > 0 && refused >= 2000);
    let s = store.into_inner();
    assert_eq!(s.get(x).iter().sum::<i64>(), 3 * N);
}

/// Real threads, free-running commits: the result is that of a one-at-a-time run in commit order.
/// On its first run, each transaction waits until all 4 threads have one open, so that they
/// overlap on any machine. Later runs don't wait.
#[test]
fn free_running_transactions_are_serializable() {
    let mut x = 0x9E3779B97F4A7C15u64;
    let mut rnd = move |n: u64| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) % n };
    let mut runs = 0;
    for _ in 0..200 {
        let scripts: Vec<Vec<(bool, i64)>> = (0..60).map(|_| (0..1 + rnd(5)).map(|_| (rnd(2) == 0, rnd(4) as i64)).collect()).collect();
        let (s, o) = one(Strict, vec![1; 4]);
        let task = |k: usize| { let script = &scripts[k]; move |b: &mut Branch| {
            let (mut acc, mut wrote) = (k as i64, false);
            for &(write, i) in script {
                let at = (i + acc).rem_euclid(4);
                if write { b.store(o, at, acc % 5)?; wrote = true; } else { acc += b.load(o, at)?; }
            }
            Ok(wrote)
        }};
        let store = Store::new(s);
        let all_open = Barrier::new(4);
        let mut done: Vec<_> = thread::scope(|scope| {
            let t: Vec<_> = (0..4).map(|t| { let (store, task, all_open) = (&store, &task, &all_open); scope.spawn(move || {
                (0..15).map(|n| { 
                    let (k, first) = (t * 15 + n, Cell::new(true));
                    let done = store.atomic(|b| { if first.replace(false) { all_open.wait(); } task(k)(b) });
                    (done.unwrap(), k)
                }).collect::<Vec<_>>()
            })}).collect();
            t.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        runs += done.iter().map(|(d, _)| d.runs).sum::<u32>();
        done.sort_by_key(|(d, _)| (d.version, !d.value)); // a reader comes after the writer it saw
        let (mut one, _) = one(Strict, vec![1; 4]);
        for (_, k) in &done { let mut b = one.fork(); task(*k)(&mut b).unwrap(); one.join(b).unwrap(); }
        assert_eq!(store.into_inner().get(o), one.get(o));
    }
    assert!(runs > 12_100, "weak test: {} retries", runs - 12_000);
}

#[test]
fn native_transactions_report_faults_and_broken_invariants() {
    let (mut s, x) = one(Exclusive, vec![1, 0]);
    someone_on_call(&mut s, x);
    let store = Store::new(s);
    assert_eq!(store.atomic(|b| b.load(x, 9)), Err(Abort::Fault(Fault::OutOfBounds)));
    assert_eq!(store.atomic(|b| b.store(x, 0, 0)), Err(Abort::Broken("someone on call")));
    assert_eq!(store.atomic(|b| b.load(x, 0)).unwrap().value, 1);
}
