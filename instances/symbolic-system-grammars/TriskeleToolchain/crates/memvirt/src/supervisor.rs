// memvirt/src/supervisor.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Runs tasks that share nothing. Each one owns its heap and talks by integer messages.
//! A fault wipes and restarts the faulty task only.
use crate::heap::{Fault, Heap};
use crate::vm::{Cpu, Event, Op, R};
use std::collections::VecDeque;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum State {
    Ready,
    Waiting(R),
    Done(i64),
    /// Too many faults, or an invalid program.
    Dead,
}

pub struct Task {
    pub name: String,
    pub state: State,
    pub restarts: u32,
    prog: Vec<Op>,
    quota: usize,
    heap: Heap,
    cpu: Cpu<Heap>,
    inbox: VecDeque<i64>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Incident {
    pub task: usize,
    pub fault: Fault,
    pub pc: usize,
    pub restarted: bool,
}

pub struct Supervisor {
    pub tasks: Vec<Task>,
    pub incidents: Vec<Incident>,
    pub max_restarts: u32,
}

impl Supervisor {
    pub fn new(max_restarts: u32) -> Self {
        Supervisor { tasks: Vec::new(), incidents: Vec::new(), max_restarts }
    }

    pub fn spawn(&mut self, name: &str, prog: Vec<Op>, quota: usize) -> usize {
        self.tasks.push(Task {
            name: name.into(),
            state: State::Ready,
            restarts: 0,
            prog,
            quota,
            heap: Heap::new(quota),
            cpu: Cpu::default(),
            inbox: VecDeque::new(),
        });
        self.tasks.len() - 1
    }

    pub fn post(&mut self, to: usize, msg: i64) {
        // Messages to unknown or finished tasks are dropped.
        if let Some(t) = self.tasks.get_mut(to) {
            if !matches!(t.state, State::Done(_) | State::Dead) {
                t.inbox.push_back(msg);
            }
        }
    }

    /// Round-robin until no task can progress, or `rounds` is spent.
    pub fn run(&mut self, quantum: u64, rounds: usize) {
        for _ in 0..rounds {
            let mut progressed = false;
            for id in 0..self.tasks.len() {
                progressed |= self.turn(id, quantum);
            }
            if !progressed {
                return;
            }
        }
    }

    fn turn(&mut self, id: usize, quantum: u64) -> bool {
        let t = &mut self.tasks[id];
        match t.state {
            State::Done(_) | State::Dead => return false,
            State::Waiting(reg) => match t.inbox.pop_front() {
                None => return false,
                Some(m) => {
                    t.cpu.r[(reg & 15) as usize] = m;
                    t.state = State::Ready;
                }
            },
            State::Ready => {}
        }
        match t.cpu.run(&mut t.heap, &t.prog, quantum) {
            Event::OutOfFuel => {}
            Event::Halt(v) => t.state = State::Done(v),
            Event::Recv(reg) => t.state = State::Waiting(reg),
            Event::BadProgram(_) => t.state = State::Dead,
            Event::Send(to, m) => self.post(to as usize, m),
            Event::Fault(fault, pc) => {
                let restarted = t.restarts < self.max_restarts;
                // The inbox survives; the message being handled is lost, so it can't loop.
                t.heap = Heap::new(t.quota);
                t.cpu = Cpu::default();
                if restarted {
                    t.restarts += 1;
                } else {
                    t.state = State::Dead;
                }
                self.incidents.push(Incident { task: id, fault, pc, restarted });
            }
        }
        true
    }
}
