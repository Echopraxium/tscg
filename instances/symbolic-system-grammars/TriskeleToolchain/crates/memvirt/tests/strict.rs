// memvirt/tests/strict.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

use memvirt::{branch::{Branch, Merge::*, Outcome, Refusal, Shared, SharedRef}, heap::Fault};

/// Leave only if everybody is on call. Rule to protect: at least one must stay.
fn leave(on_call: SharedRef, me: i64) -> impl Fn(&mut Branch) -> Result<(), Fault> {
    move |b| {
        if b.load(on_call, 0)? + b.load(on_call, 1)? == 2 { b.store(on_call, me, 0)?; }
        Ok(())
    }
}

fn conflicts(r: Result<(), Refusal>) -> Vec<memvirt::branch::Conflict> {
    match r { Err(Refusal::Conflicts(c)) => c, r => panic!("{r:?}") }
}

#[test]
fn write_skew_is_refused() {
    let mut s = Shared::new();
    let on_call = s.add(Strict, vec![1, 1]);
    let out = s.rendezvous(&[leave(on_call, 0), leave(on_call, 1)]);
    assert_eq!(out[0], Outcome::Merged);
    let Outcome::Conflicts(c) = &out[1] else { panic!("{out:?}") };
    assert_eq!((c.len(), c[0].index, c[0].base, c[0].ours, c[0].theirs), (1, 0, 1, 0, 1));
    assert_eq!(s.get(on_call), [0, 1]);
}

#[test]
fn a_refused_task_runs_again_and_changes_its_mind() {
    let mut s = Shared::new();
    let on_call = s.add(Strict, vec![1, 1]);
    let end = s.settle(&[leave(on_call, 0), leave(on_call, 1)]);
    assert_eq!((end[0].round, end[1].round), (1, 2));
    assert!(end.iter().all(|e| e.outcome == Outcome::Merged));
    assert_eq!(s.get(on_call), [0, 1]);
}

#[test]
fn only_touched_words_count() {
    let mut s = Shared::new();
    let x = s.add(Strict, vec![0; 200]);
    let (mut a, mut b, c, mut d) = (s.fork(), s.fork(), s.fork(), s.fork());
    a.store(x, 130, 5).unwrap();
    b.load(x, 131).unwrap();
    b.store(x, 199, 7).unwrap();
    c.view(x).unwrap(); // reads everything
    d.store(x, 130, 0).unwrap(); // writes the value it had at the fork: still a write
    s.join(a).unwrap();
    s.join(b).unwrap();
    assert_eq!((s.get(x)[130], s.get(x)[199]), (5, 7));
    assert_eq!(conflicts(s.join(c)).len(), 2);
    assert_eq!(conflicts(s.join(d))[0].index, 130);
}

#[test]
fn a_stale_read_blocks_writes_to_other_objects() {
    let mut s = Shared::new();
    let (price, orders) = (s.add(Strict, vec![10]), s.add(Sum, vec![0]));
    let (mut a, mut b) = (s.fork(), s.fork());
    a.store(price, 0, 99).unwrap();
    if b.load(price, 0).unwrap() < 50 { b.store(orders, 0, 1).unwrap(); }
    s.join(a).unwrap();
    // A resolver can't wave it through either.
    assert!(s.join_with(b, |_| unreachable!()).is_err());
    assert_eq!(s.get(orders), [0]);
}

#[test]
fn faults_and_panics_are_not_retried() {
    let mut s = Shared::new();
    let x = s.add(Strict, vec![0]);
    let tasks: Vec<_> = (0..3).map(|k| move |b: &mut Branch| match k {
        0 => b.load(x, 9).map(|_| ()),
        1 => std::panic::resume_unwind(Box::new("silent")),
        _ => b.store(x, 0, 1),
    }).collect();
    let end: Vec<_> = s.settle(&tasks).into_iter().map(|e| (e.outcome, e.round)).collect();
    assert_eq!(end, [(Outcome::Faulted(Fault::OutOfBounds), 1), (Outcome::Panicked, 1), (Outcome::Merged, 1)]);
}

/// The promise of `Strict`: whatever the tasks do, the result is the one obtained by running
/// them one at a time, in the order they settled.
#[test]
fn random_tasks_are_serializable() {
    let mut x = 0x9E3779B97F4A7C15u64;
    let mut rnd = move |n: u64| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) % n };
    let mut retried = 0;
    for _ in 0..1000 {
        // Steps (write?, object, index). Values and even addresses depend on what was read.
        let scripts: Vec<Vec<(bool, usize, i64)>> = (0..4)
            .map(|_| (0..1 + rnd(5)).map(|_| (rnd(2) == 0, rnd(2) as usize, rnd(4) as i64)).collect()).collect();
        let fresh = || { let mut s = Shared::new(); let o = [s.add(Strict, vec![1; 4]), s.add(Strict, vec![2; 4])]; (s, o) };
        let (mut s, o) = fresh();
        let tasks: Vec<_> = scripts.iter().enumerate().map(|(k, script)| move |b: &mut Branch| {
            let mut acc = k as i64;
            for &(write, obj, i) in script {
                let at = (i + acc).rem_euclid(4);
                if write { b.store(o[obj], at, acc % 3)?; } else { acc += b.load(o[obj], at)?; }
            }
            Ok(())
        }).collect();
        let end = s.settle(&tasks);
        retried += end.iter().filter(|e| e.round > 1).count();

        let (mut one, o1) = fresh();
        let mut order: Vec<usize> = (0..4).collect();
        order.sort_by_key(|&k| (end[k].round, k));
        for k in order { let mut b = one.fork(); tasks[k](&mut b).unwrap(); one.join(b).unwrap(); }
        for k in 0..2 { assert_eq!(s.get(o[k]), one.get(o1[k]), "{scripts:?}"); }
    }
    assert!(retried > 500, "weak test: {retried} retries");
}
