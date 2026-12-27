// memvirt/tests/inline.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

use memvirt::{heap::{Fault::*, Heap, Memory, Ref}, inline::{InlineHeap, InlineRef}, vm::{Cpu, Event, Op::*}};

/// 300,000 random operations, stale and out-of-bounds ones included, sent to both cores:
/// every result must be identical.
#[test]
fn both_cores_agree() {
    let (mut a, mut b) = (Heap::new(1 << 24), InlineHeap::new(1 << 24));
    let mut refs: Vec<(Ref, InlineRef)> = vec![(Ref::NULL, InlineRef::NULL)]; // live and dead
    let mut x = 0x9E3779B97F4A7C15u64;
    let mut rnd = move |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 11) as usize % n };
    let (mut oks, mut stale) = (0, 0);
    for step in 0..300_000i64 {
        // Recent references are favoured, old ones are mostly dead.
        let k = if rnd(4) == 0 { rnd(refs.len()) } else { refs.len() - 1 - rnd(refs.len().min(50)) };
        let (ra, rb) = refs[k];
        let span = if rnd(3) == 0 { 140 } else { 4 };
        let i = rnd(span) as i64 - 1;
        let result = match rnd(12) {
            0..=1 => {
                let span = if rnd(4) == 0 { 130 } else { 6 };
                let n = rnd(span) as i64;
                match (a.alloc(n), b.alloc(n)) {
                    (Ok(p), Ok(q)) => { refs.push((p, q)); Ok(()) }
                    (p, q) => { assert_eq!(p.err(), q.err()); Err(BadSize) }
                }
            }
            2 => { let r = a.free(ra); assert_eq!(r, b.free(rb)); r }
            3..=5 => { let r = a.store(ra, i, step); assert_eq!(r, b.store(rb, i, step)); r }
            6..=7 => {
                let (va, vb) = refs[rnd(refs.len())];
                let r = a.store_ref(ra, i, va);
                assert_eq!(r, b.store_ref(rb, i, vb));
                r
            }
            8 if rnd(20) == 0 => { let r = a.freeze(ra); assert_eq!(r, b.freeze(rb)); r }
            9 => match (a.load_ref(ra, i), b.load_ref(rb, i)) {
                (Ok(p), Ok(q)) => { assert_eq!(a.load(p, 0).is_ok(), b.load(q, 0).is_ok()); Ok(()) }
                (p, q) => { assert_eq!(p.err(), q.err()); p.map(|_| ()) }
            },
            _ => match (a.load_ref(ra, i), a.load(ra, i), b.load(rb, i)) {
                (Ok(_), Ok(_), Ok(_)) => Ok(()), // raw bits of a reference differ by design
                (_, p, q) => { assert_eq!(p, q); p.map(|_| ()) }
            },
        };
        match result { Ok(()) => oks += 1, Err(StaleRef) => stale += 1, _ => {} }
    }
    assert!(oks > 50_000 && stale > 10_000, "weak test: {oks} ok, {stale} stale");
}

#[test]
fn vm_reports_the_faulty_instruction() {
    let prog = [Const(0, 2), Const(1, 0), Const(2, 5), Alloc(0, 0), MovRef(1, 0), Free(0), Alloc(2, 0), Store(1, 1, 2), Halt(2)];
    assert_eq!(Cpu::<InlineHeap>::default().run(&mut InlineHeap::new(64), &prog, 100), Event::Fault(StaleRef, 7));
}

/// The price of inline headers: free space of one size can't serve another.
#[test]
fn fragmentation_is_not_recoverable_here() {
    let (mut a, mut b) = (Heap::new(64), InlineHeap::new(64));
    let ra: Vec<_> = std::iter::from_fn(|| a.alloc(1).ok()).collect();
    let rb: Vec<_> = std::iter::from_fn(|| b.alloc(1).ok()).collect();
    for r in &ra[1..] { a.free(*r).unwrap(); }
    for r in &rb[1..] { b.free(*r).unwrap(); }
    assert!(a.alloc(16).is_ok()); // compacts, then succeeds
    assert_eq!(b.alloc(16), Err(QuotaExceeded));
}
