// memvirt/src/vm.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Tiny register VM. Integers and references live in separate banks, and no
//! instruction converts one into the other: a program cannot forge a reference.
use crate::heap::{Fault, Memory};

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
}

impl<M: Memory> Default for Cpu<M> {
    fn default() -> Self {
        Cpu { r: [0; 16], p: [M::NULL; 16], pc: 0 }
    }
}

impl<M: Memory> Cpu<M> {
    pub fn run(&mut self, mem: &mut M, prog: &[Op], mut fuel: u64) -> Event {
        macro_rules! r { ($x:expr) => { self.r[($x & 15) as usize] }; }
        macro_rules! p { ($x:expr) => { self.p[($x & 15) as usize] }; }
        macro_rules! check {
            ($e:expr) => { match $e { Ok(v) => v, Err(f) => return Event::Fault(f, self.pc - 1) } };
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
                Op::Send(t, s) => return Event::Send(t, r!(s)),
                Op::Recv(d) => return Event::Recv(d),
                Op::Halt(s) => return Event::Halt(r!(s)),
            }
        }
    }
}
