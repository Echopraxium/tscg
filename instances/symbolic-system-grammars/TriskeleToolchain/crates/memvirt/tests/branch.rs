// memvirt/tests/branch.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

use memvirt::{branch::{Branch, BranchMemory, Handle, Merge::*, Outcome, Refusal, Shared, SharedRef}, heap::{Fault, Memory}, inline::InlineHeap, vm::{Cpu, Event, Op::{self, *}}};

fn run(b: &mut Branch, shared: SharedRef, prog: &[Op]) -> Result<(), Fault> {
    let mut mem = BranchMemory { local: InlineHeap::new(1024), branch: b };
    let mut cpu = Cpu::default();
    cpu.p[0] = Handle::Shared(shared);
    match cpu.run(&mut mem, prog, 1 << 40) {
        Event::Halt(_) => Ok(()),
        Event::Fault(f, _) => Err(f),
        e => panic!("{e:?}"),
    }
}

#[test]
fn isolation_until_the_join() {
    let mut s = Shared::new();
    let x = s.add(Sum, vec![10]);
    let (mut a, mut b) = (s.fork(), s.fork());
    a.store(x, 0, 11).unwrap();
    assert_eq!((a.load(x, 0), b.load(x, 0), s.get(x)[0]), (Ok(11), Ok(10), 10));
    b.store(x, 0, 15).unwrap();
    s.join(a).unwrap();
    s.join(b).unwrap();
    assert_eq!(s.get(x), [16]); // +1 and +5
}

#[test]
fn conflicts_are_reported_and_change_nothing() {
    let mut s = Shared::new();
    let (count, name) = (s.add(Sum, vec![0]), s.add(Exclusive, vec![1, 1, 1]));
    let (mut a, mut b, mut c) = (s.fork(), s.fork(), s.fork());
    a.store(name, 0, 2).unwrap();
    b.store(count, 0, 7).unwrap();
    b.store(name, 0, 3).unwrap();
    c.store(name, 0, 2).unwrap(); // same value as a: no conflict
    c.store(name, 2, 9).unwrap(); // other word: no conflict
    s.join(a).unwrap();
    let Err(Refusal::Conflicts(conflicts)) = s.join(b) else { panic!() };
    assert_eq!(conflicts.len(), 1);
    assert_eq!((conflicts[0].object, conflicts[0].index), (name, 0));
    assert_eq!((conflicts[0].base, conflicts[0].ours, conflicts[0].theirs), (1, 2, 3));
    assert_eq!(s.get(count), [0]); // all or nothing
    s.join(c).unwrap();
    assert_eq!(s.get(name), [2, 1, 9]);
}

#[test]
fn a_resolver_decides_conflicts() {
    let mut s = Shared::new();
    let x = s.add(Exclusive, vec![0]);
    let (mut a, mut b) = (s.fork(), s.fork());
    a.store(x, 0, 4).unwrap();
    b.store(x, 0, 6).unwrap();
    s.join(a).unwrap();
    s.join_with(b, |c| c.ours * 10 + c.theirs).unwrap();
    assert_eq!(s.get(x), [46]);
}

/// Sum, Max and Union give the same result whatever the join order.
#[test]
fn mergeable_rules_ignore_the_order() {
    let mut x = 0x9E3779B97F4A7C15u64;
    let mut rnd = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) as i64 % 64 };
    for _ in 0..500 {
        let writes: Vec<(usize, i64, i64)> = (0..12).map(|_| (rnd() as usize % 3, rnd() % 4, rnd())).collect();
        let result = |order: [usize; 3]| {
            let mut s = Shared::new();
            let o = [s.add(Sum, vec![5; 4]), s.add(Max, vec![5; 4]), s.add(Union, vec![5; 4])];
            let mut b: Vec<_> = (0..3).map(|_| Some(s.fork())).collect();
            for &(k, i, v) in &writes { for r in o { b[k].as_mut().unwrap().store(r, i, v).unwrap(); } }
            for k in order { s.join(b[k].take().unwrap()).unwrap(); }
            o.map(|r| s.get(r).to_vec())
        };
        let first = result([0, 1, 2]);
        for order in [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] { assert_eq!(result(order), first); }
    }
}

#[test]
fn bytecode_tasks_on_real_threads() {
    let mut s = Shared::new();
    let x = s.add(Sum, vec![0]);
    // 10,000 times: shared[0] += 1
    let prog = [Const(1, 0), Const(2, 10_000), Const(3, 0), Load(4, 0, 3), AddI(4, 4, 1), Store(0, 3, 4), AddI(1, 1, 1), Jlt(1, 2, 3), Halt(0)];
    let task = |b: &mut Branch| run(b, x, &prog);
    assert!(s.rendezvous(&[task; 8]).iter().all(|o| *o == Outcome::Merged));
    assert_eq!(s.get(x), [80_000]);
}

#[test]
fn a_faulty_task_leaves_no_trace() {
    let mut s = Shared::new();
    let x = s.add(Sum, vec![0; 2]);
    let good = [Const(0, 1), Const(1, 0), Store(0, 1, 0), Halt(0)];
    let bad = [Const(0, 100), Const(1, 0), Store(0, 1, 0), Store(0, 0, 0), Halt(0)];
    let tasks: Vec<_> = [&good[..], &bad[..], &good[..]].into_iter().map(|p| move |b: &mut Branch| run(b, x, p)).collect();
    assert_eq!(s.rendezvous(&tasks), [Outcome::Merged, Outcome::Faulted(Fault::OutOfBounds), Outcome::Merged]);
    assert_eq!(s.get(x), [2, 0]);
}

#[test]
fn private_memory_cannot_leak() {
    let mut s = Shared::new();
    let x = s.add(Sum, vec![0]);
    let mut b = s.fork();
    let mut m = BranchMemory { local: InlineHeap::new(64), branch: &mut b };
    let private = m.alloc(1).unwrap();
    assert_eq!(m.store_ref(Handle::Shared(x), 0, private), Err(Fault::NotARef));
    assert_eq!(m.free(Handle::Shared(x)), Err(Fault::ReadOnly));
}

/// Limit of `Exclusive`, kept visible (tests/strict.rs has the cure): each branch checks a rule on a stale read, both merge, the rule breaks.
#[test]
fn write_skew_is_not_detected() {
    let mut s = Shared::new();
    let on_call = s.add(Exclusive, vec![1, 1]); // rule: at least one must stay at 1
    let leave = |me: i64| move |b: &mut Branch| {
        if b.load(on_call, 0)? + b.load(on_call, 1)? == 2 { b.store(on_call, me, 0)?; }
        Ok(())
    };
    assert_eq!(s.rendezvous(&[leave(0), leave(1)]), [Outcome::Merged, Outcome::Merged]);
    assert_eq!(s.get(on_call), [0, 0]);
}

#[test]
#[should_panic(expected = "foreign store")]
fn foreign_branch_is_refused() {
    let (a, mut b) = (Shared::new(), Shared::new());
    let _ = b.join(a.fork());
}
