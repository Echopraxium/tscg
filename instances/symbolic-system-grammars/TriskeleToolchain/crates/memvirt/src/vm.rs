// memvirt/src/vm.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.1

//! Tiny register VM. Integers and references live in separate banks, and no
//! instruction converts one into the other: a program cannot forge a reference.
use crate::heap::{Commit, Fault, Memory};

pub type R = u8; // integer register, 0..16
pub type P = u8; // reference register, 0..16

#[derive(Clone, Copy, Debug)]
pub enum Op {
    Const(R, i64),
    Add(R, R, R),
    AddI(R, R, i64),
    /// Jump to the target if a < b.
    Jlt(R, R, u32),
    Jmp(u32),
    Alloc(P, R),
    Free(P),
    Load(R, P, R),
    Store(P, R, R),
    LoadRef(P, P, R),
    StoreRef(P, R, P),
    MovRef(P, P),
    Send(u32, R),
    Recv(R),
    Halt(R),
    Call(u32),
    /// Call a function as a transaction: opened here, committed by its `Ret`. If another
    /// transaction interferes, the function runs again from its start, transparently.
    /// The register receives COMMITTED, CANCELLED or BROKEN; unless COMMITTED, everything
    /// else, private memory and registers included, is as before the call.
    /// Inside another atomic function, it simply belongs to the outer transaction.
    CallAtomic(u32, R),
    Ret,
    /// Give up the whole transaction and return from its atomic function.
    Cancel,
}

pub const CANCELLED: i64 = 0;
pub const COMMITTED: i64 = 1;
pub const BROKEN: i64 = 2;

const MAX_DEPTH: usize = 1024;

struct Frame {
    back: usize,
    /// Status register of a `CallAtomic`.
    status: Option<R>,
}

/// State to return to when a transaction is undone.
struct Saved<H> {
    r: [i64; 16],
    p: [H; 16],
    entry: usize,
    /// Call depth inside the atomic function.
    depth: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    Halt(i64),
    Send(u32, i64),
    /// Waiting for a message, to be written to this register.
    Recv(R),
    OutOfFuel,
    /// Memory fault, with the address of the faulty instruction.
    Fault(Fault, usize),
    BadProgram(usize),
}

pub struct Cpu<M: Memory> {
    pub r: [i64; 16],
    /// Public to the host only: programs have no way to write a number here.
    pub p: [M::Handle; 16],
    pc: usize,
    calls: Vec<Frame>,
    atomic: Option<Box<Saved<M::Handle>>>,
}

impl<M: Memory> Default for Cpu<M> {
    fn default() -> Self {
        Cpu { r: [0; 16], p: [M::NULL; 16], pc: 0, calls: Vec::new(), atomic: None }
    }
}

impl<M: Memory> Cpu<M> {
    /// Leave the atomic function with everything undone, except the status.
    fn undo_call(&mut self, status: i64) {
        if let Some(s) = self.atomic.take() {
            (self.r, self.p) = (s.r, s.p);
            self.calls.truncate(s.depth);
            if let Some(Frame { back, status: Some(d) }) = self.calls.pop() {
                self.pc = back;
                self.r[(d & 15) as usize] = status;
            }
        }
    }

    fn ret(&mut self, mem: &mut M) -> Result<bool, Fault> {
        if let Some(s) = self.atomic.as_ref().filter(|s| s.depth == self.calls.len()) {
            match mem.commit()? {
                Commit::Done => self.atomic = None,
                Commit::Broken => {
                    self.undo_call(BROKEN);
                    return Ok(true);
                }
                Commit::Retry => {
                    (self.r, self.p, self.pc) = (s.r, s.p, s.entry);
                    mem.begin()?;
                    return Ok(true);
                }
            }
        }
        let Some(f) = self.calls.pop() else { return Ok(false) };
        self.pc = f.back;
        if let Some(d) = f.status {
            self.r[(d & 15) as usize] = COMMITTED;
        }
        Ok(true)
    }

    pub fn run(&mut self, mem: &mut M, prog: &[Op], mut fuel: u64) -> Event {
        macro_rules! r { ($x:expr) => { self.r[($x & 15) as usize] }; }
        macro_rules! p { ($x:expr) => { self.p[($x & 15) as usize] }; }
        macro_rules! check {
            ($e:expr) => { match $e { Ok(v) => v, Err(f) => return Event::Fault(f, self.pc - 1) } };
        }
        macro_rules! no_effect {
            () => { if self.atomic.is_some() { return Event::Fault(Fault::EffectInTransaction, self.pc - 1) } };
        }
        loop {
            if fuel == 0 {
                return Event::OutOfFuel;
            }
            fuel -= 1;
            let Some(&op) = prog.get(self.pc) else { return Event::BadProgram(self.pc) };
            self.pc += 1;
            match op {
                Op::Const(d, v) => r!(d) = v,
                Op::Add(d, a, b) => r!(d) = r!(a).wrapping_add(r!(b)),
                Op::AddI(d, a, v) => r!(d) = r!(a).wrapping_add(v),
                Op::Jlt(a, b, t) => if r!(a) < r!(b) { self.pc = t as usize },
                Op::Jmp(t) => self.pc = t as usize,
                Op::Alloc(d, n) => p!(d) = check!(mem.alloc(r!(n))),
                Op::Free(o) => check!(mem.free(p!(o))),
                Op::Load(d, o, i) => r!(d) = check!(mem.load(p!(o), r!(i))),
                Op::Store(o, i, s) => check!(mem.store(p!(o), r!(i), r!(s))),
                Op::LoadRef(d, o, i) => p!(d) = check!(mem.load_ref(p!(o), r!(i))),
                Op::StoreRef(o, i, s) => check!(mem.store_ref(p!(o), r!(i), p!(s))),
                Op::MovRef(d, s) => p!(d) = p!(s),
                Op::Send(t, s) => { no_effect!(); return Event::Send(t, r!(s)) }
                Op::Recv(d) => { no_effect!(); return Event::Recv(d) }
                Op::Halt(s) => { no_effect!(); return Event::Halt(r!(s)) }
                Op::Call(t) | Op::CallAtomic(t, _) => {
                    if self.calls.len() == MAX_DEPTH {
                        return Event::Fault(Fault::StackOverflow, self.pc - 1);
                    }
                    let status = if let Op::CallAtomic(_, d) = op { Some(d) } else { None };
                    if status.is_some() && self.atomic.is_none() {
                        check!(mem.begin());
                        let depth = self.calls.len() + 1;
                        self.atomic = Some(Box::new(Saved { r: self.r, p: self.p, entry: t as usize, depth }));
                    }
                    self.calls.push(Frame { back: self.pc, status });
                    self.pc = t as usize;
                }
                Op::Ret => if !check!(self.ret(mem)) { return Event::BadProgram(self.pc - 1) },
                Op::Cancel => {
                    if self.atomic.is_none() {
                        return Event::Fault(Fault::NoTransaction, self.pc - 1);
                    }
                    mem.rollback();
                    self.undo_call(CANCELLED);
                }
            }
        }
    }
}
