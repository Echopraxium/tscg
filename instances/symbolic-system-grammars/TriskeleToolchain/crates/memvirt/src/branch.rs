// memvirt/src/branch.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Concurrent access without locks: each task works on its own branch of the shared objects,
//! and branches are merged at a rendezvous. Same family as Concurrent Revisions.
//!
//! - A branch sees the shared state as it was at the fork, plus its own writes.
//! - An object is copied only when a branch first writes to it.
//! - Every object declares how concurrent writes are merged, one word at a time.
//! - A join is all or nothing: on conflict, the shared state is untouched.
//!
//! Limit (write skew): only writes are compared. A branch that *read* a value changed
//! meanwhile by another one is not detected.
use crate::heap::{Fault, Memory};
use crate::inline::{InlineHeap, InlineRef};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Merge {
    /// Add up the changes made by each branch.
    Sum,
    /// Keep the largest value. A branch can't lower the shared one.
    Max,
    /// Union of bits. A branch can't clear a shared one.
    Union,
    /// Two different concurrent writes to the same word are a conflict.
    Exclusive,
}

/// Names a shared object. Only `Shared::add` creates one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SharedRef(u32);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Conflict {
    pub object: SharedRef,
    pub index: usize,
    /// Value at the fork.
    pub base: i64,
    /// Current shared value, written by a branch already joined.
    pub ours: i64,
    /// Value in the branch being joined.
    pub theirs: i64,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Outcome {
    Merged,
    /// The task faulted: its branch is dropped, as if it had never run.
    Faulted(Fault),
    Panicked,
    Conflicts(Vec<Conflict>),
}

struct Object {
    rule: Merge,
    data: Arc<Vec<i64>>,
}

#[derive(Default)]
pub struct Shared {
    objects: Vec<Object>,
    /// Identity of this store, so that a branch can't be joined to another one.
    id: Arc<()>,
}

pub struct Branch {
    base: Vec<Arc<Vec<i64>>>,
    now: Vec<Arc<Vec<i64>>>,
    origin: Arc<()>,
}

impl Shared {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, rule: Merge, data: Vec<i64>) -> SharedRef {
        self.objects.push(Object { rule, data: Arc::new(data) });
        SharedRef(self.objects.len() as u32 - 1)
    }

    pub fn get(&self, r: SharedRef) -> &[i64] {
        &self.objects[r.0 as usize].data
    }

    /// Copies one pointer per object, never the data.
    pub fn fork(&self) -> Branch {
        let base: Vec<_> = self.objects.iter().map(|o| o.data.clone()).collect();
        Branch { now: base.clone(), base, origin: self.id.clone() }
    }

    /// Merge a branch, or list every conflict and change nothing.
    pub fn join(&mut self, branch: Branch) -> Result<(), Vec<Conflict>> {
        let mut conflicts = Vec::new();
        let merged = self.merge(&branch, |c| {
            let ours = c.ours;
            conflicts.push(c);
            ours
        });
        if !conflicts.is_empty() {
            return Err(conflicts);
        }
        self.commit(merged);
        Ok(())
    }

    /// Merge a branch, asking `resolve` for the value of each conflicting word.
    pub fn join_with(&mut self, branch: Branch, resolve: impl FnMut(Conflict) -> i64) {
        let merged = self.merge(&branch, resolve);
        self.commit(merged);
    }

    fn commit(&mut self, merged: Vec<(usize, Arc<Vec<i64>>)>) {
        for (k, data) in merged {
            self.objects[k].data = data;
        }
    }

    fn merge(&self, b: &Branch, mut resolve: impl FnMut(Conflict) -> i64) -> Vec<(usize, Arc<Vec<i64>>)> {
        assert!(Arc::ptr_eq(&self.id, &b.origin), "branch joined to a foreign store");
        let mut out = Vec::new();
        for (k, (base, theirs)) in b.base.iter().zip(&b.now).enumerate() {
            if Arc::ptr_eq(base, theirs) {
                continue; // never written by this branch
            }
            let o = &self.objects[k];
            // Nobody else wrote here since the fork: take the branch's copy as is.
            if Arc::ptr_eq(base, &o.data) && matches!(o.rule, Merge::Sum | Merge::Exclusive) {
                out.push((k, theirs.clone()));
                continue;
            }
            let data = (0..base.len())
                .map(|i| {
                    let (base, ours, theirs) = (base[i], o.data[i], theirs[i]);
                    match o.rule {
                        Merge::Sum => ours.wrapping_add(theirs.wrapping_sub(base)),
                        Merge::Max => ours.max(theirs),
                        Merge::Union => ours | theirs,
                        Merge::Exclusive if theirs == base || theirs == ours => ours,
                        Merge::Exclusive if ours == base => theirs,
                        Merge::Exclusive => {
                            resolve(Conflict { object: SharedRef(k as u32), index: i, base, ours, theirs })
                        }
                    }
                })
                .collect();
            out.push((k, Arc::new(data)));
        }
        out
    }

    /// Run each task on its own thread and branch, then join them in list order. The result
    /// depends on that order only, never on thread timing.
    pub fn rendezvous<F>(&mut self, tasks: &[F]) -> Vec<Outcome>
    where
        F: Fn(&mut Branch) -> Result<(), Fault> + Sync,
    {
        let done: Vec<_> = std::thread::scope(|s| {
            let running: Vec<_> = tasks
                .iter()
                .map(|task| {
                    let mut b = self.fork();
                    s.spawn(move || task(&mut b).map(|()| b))
                })
                .collect();
            running.into_iter().map(|t| t.join()).collect()
        });
        done.into_iter()
            .map(|r| match r {
                Err(_) => Outcome::Panicked,
                Ok(Err(f)) => Outcome::Faulted(f),
                Ok(Ok(b)) => match self.join(b) {
                    Ok(()) => Outcome::Merged,
                    Err(c) => Outcome::Conflicts(c),
                },
            })
            .collect()
    }
}

impl Branch {
    #[inline(always)]
    pub fn load(&self, r: SharedRef, i: i64) -> Result<i64, Fault> {
        let o = self.now.get(r.0 as usize).ok_or(Fault::StaleRef)?;
        o.get(i as usize).copied().ok_or(Fault::OutOfBounds)
    }

    #[inline(always)]
    pub fn store(&mut self, r: SharedRef, i: i64, v: i64) -> Result<(), Fault> {
        let o = self.now.get_mut(r.0 as usize).ok_or(Fault::StaleRef)?;
        if i as usize >= o.len() {
            return Err(Fault::OutOfBounds); // checked first, so a bad write copies nothing
        }
        Arc::make_mut(o)[i as usize] = v; // copies on the first write only
        Ok(())
    }

    /// The whole object, for tight loops: the copy and the lookup are paid once.
    pub fn edit(&mut self, r: SharedRef) -> Result<&mut [i64], Fault> {
        let o = self.now.get_mut(r.0 as usize).ok_or(Fault::StaleRef)?;
        Ok(Arc::make_mut(o).as_mut_slice())
    }
}

/// Memory of a VM task: a private heap plus a branch of the shared objects.
pub struct BranchMemory<'a> {
    pub local: InlineHeap,
    pub branch: &'a mut Branch,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Handle {
    Local(InlineRef),
    Shared(SharedRef),
}

impl Memory for BranchMemory<'_> {
    type Handle = Handle;
    const NULL: Handle = Handle::Local(InlineRef::NULL);

    fn alloc(&mut self, len: i64) -> Result<Handle, Fault> {
        self.local.alloc(len).map(Handle::Local)
    }
    /// Shared objects belong to the store: a task can't free them.
    fn free(&mut self, h: Handle) -> Result<(), Fault> {
        match h {
            Handle::Local(r) => self.local.free(r),
            Handle::Shared(_) => Err(Fault::ReadOnly),
        }
    }
    #[inline(always)]
    fn load(&self, h: Handle, i: i64) -> Result<i64, Fault> {
        match h {
            Handle::Local(r) => self.local.load(r, i),
            Handle::Shared(r) => self.branch.load(r, i),
        }
    }
    #[inline(always)]
    fn store(&mut self, h: Handle, i: i64, v: i64) -> Result<(), Fault> {
        match h {
            Handle::Local(r) => self.local.store(r, i, v),
            Handle::Shared(r) => self.branch.store(r, i, v),
        }
    }
    fn load_ref(&self, h: Handle, i: i64) -> Result<Handle, Fault> {
        match h {
            Handle::Local(r) => self.local.load_ref(r, i).map(Handle::Local),
            Handle::Shared(_) => Err(Fault::NotARef),
        }
    }
    /// Only private references into private objects: nothing private can leak out of a task.
    fn store_ref(&mut self, h: Handle, i: i64, v: Handle) -> Result<(), Fault> {
        match (h, v) {
            (Handle::Local(r), Handle::Local(v)) => self.local.store_ref(r, i, v),
            _ => Err(Fault::NotARef),
        }
    }
}
