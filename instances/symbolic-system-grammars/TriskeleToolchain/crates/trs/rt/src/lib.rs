// trs/rt/src/lib.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! What a compiled `.trs` program calls. The compiler has checked the types, so a reference
//! can't be forged and a field number is always right: only the generation is left to check.
#![forbid(unsafe_code)]
pub use memvirt::branch::{Branch, Merge, Shared, SharedRef};
use memvirt::transaction::{Abort, Store};
use std::cell::Cell;

/// Private reference: generation, position. `NULL` stands for `None`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct R(u64);
pub const NULL: R = R(0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Stale,
    Overflow,
    DivisionByZero,
    OutOfMemory,
    Broken(&'static str),
}
/// A fault, with the line of the `.trs` file.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fault(pub Kind, pub u32);

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self.0 {
            Kind::Stale => write!(f, "line {}: reference to a dropped object", self.1),
            Kind::Overflow => write!(f, "line {}: integer overflow", self.1),
            Kind::DivisionByZero => write!(f, "line {}: division by zero", self.1),
            Kind::OutOfMemory => write!(f, "line {}: out of memory", self.1),
            Kind::Broken(name) => write!(f, "line {}: invariant refused: {name}", self.1),
        }
    }
}

/// How a type is kept in a memory word.
pub trait Word: Copy {
    fn to(self) -> u64;
    fn from(w: u64) -> Self;
}
impl Word for i64 {
    #[inline(always)]
    fn to(self) -> u64 { self as u64 }
    #[inline(always)]
    fn from(w: u64) -> Self { w as i64 }
}
impl Word for bool {
    #[inline(always)]
    fn to(self) -> u64 { self as u64 }
    #[inline(always)]
    fn from(w: u64) -> Self { w != 0 }
}
impl Word for R {
    #[inline(always)]
    fn to(self) -> u64 { self.0 }
    #[inline(always)]
    fn from(w: u64) -> Self { R(w) }
}

const LIMIT: usize = 1 << 28; // words

/// Runtime of one task: its private heap, and the store shared by all.
pub struct Rt<'s> {
    /// Each object: one header [generation | size class], then its fields.
    words: Vec<u64>,
    free: [Vec<u32>; 32],
    store: &'s Store,
    /// Field accesses made, and those that checked the generation (counting mode only).
    pub accesses: Cell<u64>,
    pub checks: Cell<u64>,
}

impl<'s> Rt<'s> {
    pub fn new(store: &'s Store) -> Self {
        // Position 0 is reserved, with a generation that NULL doesn't have.
        Rt { words: vec![1 << 32], free: Default::default(), store, accesses: Cell::new(0), checks: Cell::new(0) }
    }

    #[inline(always)]
    fn live(&self, r: R, line: u32) -> Result<usize, Fault> {
        let at = r.0 as u32 as usize;
        match self.words.get(at) {
            Some(&h) if h >> 32 == r.0 >> 32 => Ok(at),
            _ => Err(Fault(Kind::Stale, line)),
        }
    }
    #[inline(always)]
    pub fn get<T: Word>(&self, r: R, field: usize, line: u32) -> Result<T, Fault> {
        Ok(T::from(self.words[self.live(r, line)? + 1 + field]))
    }
    #[inline(always)]
    pub fn set<T: Word>(&mut self, r: R, field: usize, v: T, line: u32) -> Result<(), Fault> {
        let at = self.live(r, line)? + 1 + field;
        self.words[at] = v.to();
        Ok(())
    }
    /// For objects that the compiler has proved alive.
    #[inline(always)]
    pub fn get_live<T: Word>(&self, r: R, field: usize) -> T {
        T::from(self.words[r.0 as u32 as usize + 1 + field])
    }
    #[inline(always)]
    pub fn set_live<T: Word>(&mut self, r: R, field: usize, v: T) {
        self.words[r.0 as u32 as usize + 1 + field] = v.to();
    }
    /// The compiler claims that this object is alive.
    pub fn audit(&self, r: R) {
        assert!(self.live(r, 0).is_ok(), "check wrongly removed");
        self.count(false);
    }
    #[inline(always)]
    pub fn count(&self, checked: bool) {
        self.accesses.set(self.accesses.get() + 1);
        self.checks.set(self.checks.get() + checked as u64);
    }

    pub fn alloc<const N: usize>(&mut self, fields: [u64; N], line: u32) -> Result<R, Fault> {
        let size = N.next_power_of_two();
        let class = size.trailing_zeros() as usize;
        let at = match self.free[class].pop() {
            Some(at) => at as usize,
            None => {
                let at = self.words.len();
                if at + 1 + size > LIMIT {
                    return Err(Fault(Kind::OutOfMemory, line));
                }
                self.words.resize(at + 1 + size, 0);
                self.words[at] = 1 << 32 | class as u64;
                at
            }
        };
        self.words[at + 1..at + 1 + N].copy_from_slice(&fields);
        Ok(R(self.words[at] >> 32 << 32 | at as u64))
    }

    pub fn drop(&mut self, r: R, line: u32) -> Result<(), Fault> {
        let at = self.live(r, line)?;
        let h = self.words[at];
        let next = ((h >> 32) as u32).wrapping_add(1);
        self.words[at] = (next as u64) << 32 | h as u32 as u64;
        // On overflow the block is abandoned: generation 0 is never issued.
        if next != 0 {
            self.free[h as u32 as usize].push(at as u32);
        }
        Ok(())
    }

    pub fn share<const N: usize>(&self, rule: Merge, data: [i64; N], invariants: &[(&'static str, fn(&[i64]) -> bool)], line: u32) -> Result<SharedRef, Fault> {
        if let Some((name, _)) = invariants.iter().find(|(_, check)| !check(&data)) {
            return Err(Fault(Kind::Broken(name), line));
        }
        let r = self.store.add(rule, data.to_vec());
        for &(name, check) in invariants {
            self.store.invariant(name, &[r], move |o| check(&o[0].to_vec()));
        }
        Ok(r)
    }

    /// Outermost call of an atomic function.
    pub fn atomic<T>(&self, line: u32, f: impl Fn(&Self, &mut Branch) -> Result<T, Fault>) -> Result<T, Fault> {
        match self.store.atomic_or(|b| f(self, b)) {
            Ok(done) => Ok(done.value),
            Err(Abort::Fault(f)) => Err(f),
            Err(Abort::Broken(name)) => Err(Fault(Kind::Broken(name), line)),
        }
    }

    /// Run tasks side by side, each with its own heap. Returns how many were stopped by a fault.
    pub fn spawn(&self, tasks: &[&(dyn Fn(&mut Rt) -> Result<(), Fault> + Sync)]) -> i64 {
        let store = self.store;
        let ends: Vec<_> = std::thread::scope(|s| {
            let t: Vec<_> = tasks
                .iter()
                .map(|task| s.spawn(move || {
                    let mut rt = Rt::new(store);
                    (task(&mut rt), rt.accesses.get(), rt.checks.get())
                }))
                .collect();
            t.into_iter().map(|t| t.join().expect("the runtime does not panic")).collect()
        });
        let mut stopped = 0;
        for (n, (end, accesses, checks)) in ends.into_iter().enumerate() {
            self.accesses.set(self.accesses.get() + accesses);
            self.checks.set(self.checks.get() + checks);
            if let Err(f) = end {
                eprintln!("task {} stopped, {f}", n + 1);
                stopped += 1;
            }
        }
        stopped
    }
}

/// `attempt!`: false if an invariant refused the transaction. Other faults go on.
pub fn attempt<T>(r: Result<T, Fault>) -> Result<bool, Fault> {
    match r {
        Ok(_) => Ok(true),
        Err(Fault(Kind::Broken(_), _)) => Ok(false),
        Err(f) => Err(f),
    }
}

#[inline(always)]
pub fn load<T: Word>(b: &Branch, r: SharedRef, field: i64) -> T {
    T::from(b.load(r, field).expect("typed access") as u64)
}
#[inline(always)]
pub fn store<T: Word>(b: &mut Branch, r: SharedRef, field: i64, v: T) {
    b.store(r, field, v.to() as i64).expect("typed access")
}

macro_rules! arithmetic {
    ($($name:ident $checked:ident),*) => {$(
        #[inline(always)]
        pub fn $name(a: i64, b: i64, line: u32) -> Result<i64, Fault> {
            a.$checked(b).ok_or(Fault(if stringify!($name) != "mul" && b == 0 { Kind::DivisionByZero } else { Kind::Overflow }, line))
        }
    )*};
}
arithmetic!(add checked_add, sub checked_sub, mul checked_mul, div checked_div, rem checked_rem);

pub fn main(program: impl FnOnce(&mut Rt) -> Result<(), Fault>, count: bool) {
    let store = Store::new(Shared::new());
    let mut rt = Rt::new(&store);
    let end = program(&mut rt);
    if count {
        println!("#count {} {}", rt.accesses.get(), rt.checks.get());
    }
    if let Err(f) = end {
        eprintln!("fault, {f}");
        std::process::exit(1);
    }
}
