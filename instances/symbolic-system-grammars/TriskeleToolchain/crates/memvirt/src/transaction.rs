// memvirt/src/transaction.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.1

//! Transactions that commit whenever they are ready, without a rendezvous.
//!
//! Only shared objects are transactional, and they can be used only inside a transaction.
//! Private memory keeps its direct access; while a transaction is open, a journal records
//! its changes so that an undone attempt leaves nothing behind.
//!
//! The price of committing at any time: the order of commits depends on thread timing. With
//! `Strict` objects the result is always that of *some* one-at-a-time order, but not always the
//! same one. `Shared::rendezvous` remains the reproducible way.
use crate::branch::{Branch, Handle, Merge, Refusal, Shared, SharedRef, View};
use crate::heap::{Commit, Fault, Memory};
use crate::inline::{InlineHeap, InlineRef};
use std::sync::{Mutex, MutexGuard};

/// Shared objects open to concurrent transactions. The lock is held to fork and to commit,
/// never while a transaction runs.
pub struct Store(Mutex<Shared>);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Abort<E = Fault> {
    Fault(E),
    Broken(&'static str),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Done<T> {
    pub value: T,
    /// Version of the store right after the commit.
    pub version: u64,
    /// How many times the function ran.
    pub runs: u32,
}

impl Store {
    pub fn new(shared: Shared) -> Self {
        Store(Mutex::new(shared))
    }

    fn lock(&self) -> MutexGuard<'_, Shared> {
        // A panic under the lock can only come from an invariant, checked before any change.
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn into_inner(self) -> Shared {
        self.0.into_inner().unwrap_or_else(|e| e.into_inner())
    }

    /// Add an object while transactions may be running. Those already open don't see it.
    pub fn add(&self, rule: Merge, data: Vec<i64>) -> SharedRef {
        self.lock().add(rule, data)
    }

    /// See `Shared::invariant`.
    pub fn invariant(&self, name: &'static str, objects: &[SharedRef], check: impl Fn(&[View]) -> bool + Send + Sync + 'static) {
        self.lock().invariant(name, objects, check)
    }

    /// Run a function as a transaction, again and again until it commits, faults, or breaks an
    /// invariant on current data. Every retry means that another transaction has committed.
    pub fn atomic<T>(&self, f: impl Fn(&mut Branch) -> Result<T, Fault>) -> Result<Done<T>, Abort> {
        self.atomic_or(f)
    }

    /// Same, for functions with their own type of error.
    pub fn atomic_or<T, E>(&self, f: impl Fn(&mut Branch) -> Result<T, E>) -> Result<Done<T>, Abort<E>> {
        let mut runs = 0;
        loop {
            runs += 1;
            let mut b = self.lock().fork();
            let value = f(&mut b).map_err(Abort::Fault)?;
            match self.commit(b) {
                Ok(version) => return Ok(Done { value, version, runs }),
                Err(Some(name)) => return Err(Abort::Broken(name)),
                Err(None) => {}
            }
        }
    }

    /// `Err(None)`: run again.
    fn commit(&self, b: Branch) -> Result<u64, Option<&'static str>> {
        let mut s = self.lock();
        let current = b.version() == s.version();
        match s.join(b) {
            Ok(()) => Ok(s.version()),
            Err(Refusal::Broken(name)) if current => Err(Some(name)),
            Err(_) => Err(None),
        }
    }
}

enum Undo {
    Store(InlineRef, i64, (u64, bool)),
    Alloc(InlineRef),
    Free(InlineRef),
}

struct Transaction {
    branch: Branch,
    journal: Vec<Undo>,
}

/// Memory of a VM task: private heap, plus the shared objects inside atomic functions.
pub struct TaskMemory<'a> {
    store: &'a Store,
    local: InlineHeap,
    open: Option<Transaction>,
    pub commits: u64,
    pub retries: u64,
}

impl<'a> TaskMemory<'a> {
    pub fn new(store: &'a Store, limit: usize) -> Self {
        TaskMemory { store, local: InlineHeap::new(limit), open: None, commits: 0, retries: 0 }
    }

    fn undo(&mut self, journal: Vec<Undo>) {
        for u in journal.into_iter().rev() {
            match u {
                Undo::Store(r, i, old) => self.local.restore(r, i, old),
                Undo::Free(r) => self.local.revive(r),
                Undo::Alloc(r) => {
                    let _ = self.local.free(r);
                }
            }
        }
    }

    #[inline(always)]
    fn record(&mut self, r: InlineRef, i: i64) -> Result<(), Fault> {
        if let Some(t) = &mut self.open {
            t.journal.push(Undo::Store(r, i, self.local.peek(r, i)?));
        }
        Ok(())
    }
}

impl Memory for TaskMemory<'_> {
    type Handle = Handle;
    const NULL: Handle = Handle::Local(InlineRef::NULL);

    fn alloc(&mut self, len: i64) -> Result<Handle, Fault> {
        let r = self.local.alloc(len)?;
        if let Some(t) = &mut self.open {
            t.journal.push(Undo::Alloc(r));
        }
        Ok(Handle::Local(r))
    }
    fn free(&mut self, h: Handle) -> Result<(), Fault> {
        match (h, &mut self.open) {
            (Handle::Shared(_), _) => Err(Fault::ReadOnly),
            (Handle::Local(r), None) => self.local.free(r),
            // The block is reused only after the commit, so that the free can be undone.
            (Handle::Local(r), Some(t)) => {
                self.local.retire(r)?;
                t.journal.push(Undo::Free(r));
                Ok(())
            }
        }
    }
    #[inline(always)]
    fn load(&self, h: Handle, i: i64) -> Result<i64, Fault> {
        match h {
            Handle::Local(r) => self.local.load(r, i),
            Handle::Shared(r) => self.open.as_ref().ok_or(Fault::NoTransaction)?.branch.load(r, i),
        }
    }
    #[inline(always)]
    fn store(&mut self, h: Handle, i: i64, v: i64) -> Result<(), Fault> {
        match h {
            Handle::Local(r) => {
                self.record(r, i)?;
                self.local.store(r, i, v)
            }
            Handle::Shared(r) => self.open.as_mut().ok_or(Fault::NoTransaction)?.branch.store(r, i, v),
        }
    }
    fn load_ref(&self, h: Handle, i: i64) -> Result<Handle, Fault> {
        match h {
            Handle::Local(r) => self.local.load_ref(r, i).map(Handle::Local),
            Handle::Shared(_) => Err(Fault::NotARef),
        }
    }
    fn store_ref(&mut self, h: Handle, i: i64, v: Handle) -> Result<(), Fault> {
        match (h, v) {
            (Handle::Local(r), Handle::Local(v)) => {
                self.record(r, i)?;
                self.local.store_ref(r, i, v)
            }
            _ => Err(Fault::NotARef),
        }
    }

    fn begin(&mut self) -> Result<(), Fault> {
        self.open = Some(Transaction { branch: self.store.lock().fork(), journal: Vec::new() });
        Ok(())
    }
    fn commit(&mut self) -> Result<Commit, Fault> {
        let t = self.open.take().ok_or(Fault::NoTransaction)?;
        match self.store.commit(t.branch) {
            Ok(_) => {
                self.commits += 1;
                for u in t.journal {
                    if let Undo::Free(r) = u {
                        self.local.recycle(r);
                    }
                }
                Ok(Commit::Done)
            }
            Err(reason) => {
                self.undo(t.journal);
                self.retries += reason.is_none() as u64;
                Ok(if reason.is_none() { Commit::Retry } else { Commit::Broken })
            }
        }
    }
    fn rollback(&mut self) {
        if let Some(t) = self.open.take() {
            self.undo(t.journal);
        }
    }
}
