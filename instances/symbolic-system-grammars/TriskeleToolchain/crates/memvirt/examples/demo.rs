// memvirt/examples/demo.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

use memvirt::{heap::{Heap, Memory}, linear::Linear, supervisor::Supervisor, vm::{Cpu, Op::*}};

fn main() {
    println!("== 1. Use-after-free: same program, two memories");
    // Free an object, allocate another one of the same size, read through the old reference.
    let prog = [
        Const(0, 4), Const(1, 0), Const(2, 1234),
        Alloc(0, 0), MovRef(1, 0), Free(0),
        Alloc(2, 0), Store(2, 1, 2),
        Load(3, 1, 1), Halt(3),
    ];
    println!("flat memory : {:?}  <- silently reads the other object",
        Cpu::<Linear>::default().run(&mut Linear::default(), &prog, 100));
    println!("supervised  : {:?}", Cpu::<Heap>::default().run(&mut Heap::new(64), &prog, 100));

    println!("\n== 2. Compaction: references survive the move");
    let mut h = Heap::new(1 << 16);
    let refs: Vec<_> = (0..1000).map(|i| { let r = h.alloc(8).unwrap(); h.store(r, 0, i).unwrap(); r }).collect();
    for r in refs.iter().enumerate().filter(|(i, _)| i % 10 != 0) { h.free(*r.1).unwrap(); }
    let before = h.footprint();
    h.compact();
    let ok = refs.iter().step_by(10).enumerate().all(|(i, &r)| h.load(r, 0) == Ok(i as i64 * 10));
    println!("{} words -> {} words, survivors intact: {ok}", before, h.footprint());

    println!("\n== 3. Supervision: a poisoned message crashes one task only");
    let mut s = Supervisor::new(3);
    // Worker: table[i] = i*10, answers table[msg]. -1 means stop. No bounds check on purpose.
    let worker = s.spawn("worker", vec![
        Const(0, 8), Const(1, 0), Const(2, 0), Alloc(0, 0),
        Store(0, 1, 2), AddI(1, 1, 1), AddI(2, 2, 10), Jlt(1, 0, 4),
        Const(5, 0),
        Recv(3), Jlt(3, 5, 14), Load(4, 0, 3), Send(1, 4), Jmp(9),
        Send(1, 3), Halt(5),
    ], 64);
    // Collector: sums answers until -1.
    s.spawn("collector", vec![Const(5, 0), Recv(1), Jlt(1, 5, 5), Add(0, 0, 1), Jmp(1), Halt(0)], 64);
    for m in [1, 3, 99, 5, -1] { s.post(worker, m); }
    s.run(1000, 1000);
    for i in &s.incidents { println!("incident: {} {:?} at op {}, restarted: {}", s.tasks[i.task].name, i.fault, i.pc, i.restarted); }
    for t in &s.tasks { println!("{:<10} {:?}, restarts: {}", t.name, t.state, t.restarts); }
}
