// memvirt/tests/faults.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

use memvirt::{heap::{Fault::*, Heap, Memory, Ref}, linear::Linear, supervisor::{State, Supervisor}, vm::{Cpu, Event, Op::*}};

#[test]
fn stale_references() {
    let mut h = Heap::new(64);
    let a = h.alloc(4).unwrap();
    let copy = a;
    h.free(a).unwrap();
    assert_eq!(h.load(copy, 0), Err(StaleRef));
    assert_eq!(h.store(copy, 0, 1), Err(StaleRef));
    assert_eq!(h.free(copy), Err(StaleRef)); // double free
    let b = h.alloc(4).unwrap(); // recycles slot and block
    h.store(b, 0, 7).unwrap();
    assert_eq!(h.load(copy, 0), Err(StaleRef));
    assert_eq!(h.load(Ref::NULL, 0), Err(StaleRef));
    assert_eq!(h.free(Ref::NULL), Err(StaleRef));
}

#[test]
fn bounds_use_the_real_length_not_the_block_size() {
    let mut h = Heap::new(64);
    let a = h.alloc(5).unwrap();
    h.alloc(8).unwrap();
    assert!(h.store(a, 4, 1).is_ok());
    for i in [5, 7, 8, -1, i64::MIN, i64::MAX] {
        assert_eq!(h.load(a, i), Err(OutOfBounds));
        assert_eq!(h.store(a, i, 1), Err(OutOfBounds));
    }
}

#[test]
fn data_cannot_become_a_reference() {
    let mut h = Heap::new(64);
    let (a, b) = (h.alloc(2).unwrap(), h.alloc(1).unwrap());
    h.store_ref(a, 0, b).unwrap();
    assert_eq!(h.load_ref(a, 0), Ok(b));
    let bits = h.load(a, 0).unwrap();
    h.store(a, 1, bits).unwrap(); // same bits, written as data
    assert_eq!(h.load_ref(a, 1), Err(NotARef));
    h.store(a, 0, bits).unwrap();
    assert_eq!(h.load_ref(a, 0), Err(NotARef));
}

#[test]
fn recycled_memory_is_clean() {
    let mut h = Heap::new(64);
    let a = h.alloc(2).unwrap();
    h.store(a, 0, 42).unwrap();
    h.store_ref(a, 1, a).unwrap();
    h.free(a).unwrap();
    let b = h.alloc(2).unwrap();
    assert_eq!(h.load(b, 0), Ok(0));
    assert_eq!(h.load_ref(b, 1), Err(NotARef));
}

#[test]
fn rights_quota_sizes() {
    let mut h = Heap::new(8);
    let a = h.alloc(4).unwrap();
    h.freeze(a).unwrap();
    assert_eq!(h.store(a, 0, 1), Err(ReadOnly));
    assert_eq!(h.store_ref(a, 0, a), Err(ReadOnly));
    assert_eq!(h.load(a, 0), Ok(0));
    assert_eq!(h.alloc(5), Err(QuotaExceeded));
    assert_eq!(h.alloc(0), Err(BadSize));
    assert_eq!(h.alloc(-3), Err(BadSize));
    assert!(h.alloc(4).is_ok());
}

#[test]
fn cycles_are_plain_data() {
    let mut h = Heap::new(64);
    let (parent, child) = (h.alloc(1).unwrap(), h.alloc(1).unwrap());
    h.store_ref(parent, 0, child).unwrap();
    h.store_ref(child, 0, parent).unwrap();
    h.free(parent).unwrap();
    let back = h.load_ref(child, 0).unwrap();
    assert_eq!(h.load(back, 0), Err(StaleRef)); // dangling link fails cleanly
}

#[test]
fn fragmented_heap_stays_inside_its_quota() {
    let mut h = Heap::new(64);
    let small: Vec<_> = (0..64).map(|_| h.alloc(1).unwrap()).collect();
    for r in &small[1..] { h.free(*r).unwrap(); }
    h.store(small[0], 0, 9).unwrap();
    assert!(h.alloc(32).is_ok());
    assert!(h.footprint() <= 64);
    assert_eq!(h.load(small[0], 0), Ok(9));
}

/// 200,000 random operations compared with a simple model, compaction included.
#[test]
fn random_against_model() {
    let mut h = Heap::new(4096);
    let mut live: Vec<(Ref, Vec<i64>)> = Vec::new();
    let mut dead: Vec<Ref> = Vec::new();
    let mut x = 0x9E3779B97F4A7C15u64;
    let mut rnd = move |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 11) as usize % n };
    for step in 0..200_000 {
        match rnd(10) {
            0..=2 => {
                let n = 1 + rnd(20);
                match h.alloc(n as i64) {
                    Ok(r) => live.push((r, vec![0; n])),
                    Err(e) => assert_eq!(e, QuotaExceeded),
                }
            }
            3..=4 if !live.is_empty() => {
                let (r, _) = live.swap_remove(rnd(live.len()));
                h.free(r).unwrap();
                dead.push(r);
            }
            5..=7 if !live.is_empty() => {
                let k = rnd(live.len());
                let i = rnd(live[k].1.len());
                h.store(live[k].0, i as i64, step).unwrap();
                live[k].1[i] = step;
            }
            8 if !dead.is_empty() => assert_eq!(h.load(dead[rnd(dead.len())], 0), Err(StaleRef)),
            _ => {
                if rnd(200) == 0 { h.compact(); }
                if !live.is_empty() {
                    let (r, model) = &live[rnd(live.len())];
                    for (i, v) in model.iter().enumerate() { assert_eq!(h.load(*r, i as i64), Ok(*v)); }
                    assert_eq!(h.load(*r, model.len() as i64), Err(OutOfBounds));
                }
            }
        }
        assert!(h.footprint() <= 4096);
    }
    assert!(dead.len() > 1000);
}

#[test]
fn vm_reports_the_faulty_instruction_where_flat_memory_corrupts() {
    let prog = [Const(0, 2), Const(1, 0), Const(2, 5), Alloc(0, 0), MovRef(1, 0), Free(0), Alloc(2, 0), Store(1, 1, 2), Load(3, 2, 1), Halt(3)];
    assert_eq!(Cpu::<Heap>::default().run(&mut Heap::new(64), &prog, 100), Event::Fault(StaleRef, 7));
    assert_eq!(Cpu::<Linear>::default().run(&mut Linear::default(), &prog, 100), Event::Halt(5));
}

#[test]
fn a_task_that_always_crashes_is_stopped_without_hurting_others() {
    let mut s = Supervisor::new(2);
    let bad = s.spawn("bad", vec![Free(0)], 8);
    let good = s.spawn("good", vec![Const(1, 1000), AddI(0, 0, 1), Jlt(0, 1, 1), Halt(0)], 8);
    s.run(50, 10_000);
    assert_eq!(s.tasks[bad].state, State::Dead);
    assert_eq!((s.tasks[bad].restarts, s.incidents.len()), (2, 3));
    assert_eq!(s.tasks[good].state, State::Done(1000));
}
