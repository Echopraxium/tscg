// memvirt/examples/branches.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.1

//! Branches and rendezvous: a short demo, then the cost against a lock and atomics.
use memvirt::{branch::{Branch, Merge, Shared}, heap::Fault};
use std::{hint::black_box, sync::{atomic::{AtomicI64, Ordering::Relaxed}, Mutex}, thread, time::Instant};

const BINS: usize = 1024;
const OPS: usize = 4_000_000; // per thread

/// Pseudo-random bin sequence, different for each thread.
fn bins(thread: usize, n: usize, mut f: impl FnMut(usize)) {
    let mut x = 0x9E3779B97F4A7C15u64.wrapping_mul(thread as u64 + 1);
    for _ in 0..n { x ^= x << 13; x ^= x >> 7; x ^= x << 17; f((x >> 32) as usize % BINS); }
}

fn time(name: &str, threads: usize, mut f: impl FnMut() -> i64) {
    let mut t: Vec<f64> = (0..9).map(|_| {
        let t0 = Instant::now();
        assert_eq!(black_box(f()), (OPS * threads) as i64);
        t0.elapsed().as_nanos() as f64 / (OPS * threads) as f64
    }).collect();
    t.sort_by(f64::total_cmp);
    println!("  {name:<30} {:>6.2} ns", t[4]);
}

fn main() {
    println!("== 1. One rule per object");
    let mut s = Shared::new();
    let (likes, best, name) = (s.add(Merge::Sum, vec![100]), s.add(Merge::Max, vec![50]), s.add(Merge::Exclusive, vec![0]));
    let task = |like: i64, score: i64, new_name: i64| move |b: &mut Branch| -> Result<(), Fault> {
        let n = b.load(likes, 0)?;
        b.store(likes, 0, n + like)?;
        b.store(best, 0, score)?;
        if new_name != 0 { b.store(name, 0, new_name)?; }
        Ok(())
    };
    println!("{:?}", s.rendezvous(&[task(1, 70, 0), task(1, 65, 7)]));
    println!("likes {:?}, best {:?}, name {:?}", s.get(likes), s.get(best), s.get(name));

    println!("\n== 2. A real conflict: two tasks rename, the second is refused as a whole");
    println!("{:?}", s.rendezvous(&[task(1, 0, 8), task(1, 0, 9)]));
    println!("likes {:?}, name {:?}", s.get(likes), s.get(name));

    let threads = thread::available_parallelism().map_or(2, |n| n.get()).clamp(2, 8);
    println!("\n== 3. {threads} threads counting into {BINS} shared bins (time per increment, all threads together)");
    time("one thread, no sharing", threads, || {
        let mut v = vec![0i64; BINS];
        for t in 0..threads { bins(t, OPS, |i| v[i] += 1); }
        v.iter().sum()
    });
    time("lock per increment", threads, || {
        let v = Mutex::new(vec![0i64; BINS]);
        thread::scope(|s| for t in 0..threads { let v = &v; s.spawn(move || bins(t, OPS, |i| v.lock().unwrap()[i] += 1)); });
        let total = v.lock().unwrap().iter().sum();
        total
    });
    time("atomic per increment", threads, || {
        let v: Vec<_> = (0..BINS).map(|_| AtomicI64::new(0)).collect();
        thread::scope(|s| for t in 0..threads { let v = &v; s.spawn(move || bins(t, OPS, |i| { v[i].fetch_add(1, Relaxed); })); });
        v.iter().map(|a| a.load(Relaxed)).sum()
    });
    for every in [OPS, 100_000, 10_000, 1_000] {
        time(&format!("branches, join every {every}"), threads, || {
            let mut s = Shared::new();
            let h = s.add(Merge::Sum, vec![0; BINS]);
            // Fresh threads at each rendezvous: their start-up is part of the cost.
            for round in 0..OPS / every {
                let tasks: Vec<_> = (0..threads).map(|t| move |b: &mut Branch| {
                    let mut v = b.edit(h)?;
                    bins(t + round * threads, every, |i| v[i] += 1);
                    Ok(())
                }).collect();
                s.rendezvous(&tasks);
            }
            s.get(h).iter().sum()
        });
    }
}
