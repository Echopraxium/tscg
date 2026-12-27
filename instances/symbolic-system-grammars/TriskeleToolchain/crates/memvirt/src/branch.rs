// memvirt/src/branch.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.3

//! Concurrent access without locks: each task works on its own branch of the shared objects,
//! and branches are merged at a rendezvous. Same family as Concurrent Revisions.
//!
//! - A branch sees the shared state as it was at the fork, plus its own writes.
//! - Objects are cut into pages of 64 words. A branch copies only the pages it writes to.
//! - Every object declares how concurrent writes are merged, one word at a time.
//! - A join is all or nothing: on conflict, the shared state is untouched.
//! - An invariant is checked on the merged state, whatever the merge rules.
//!
//! `Strict` objects also track reads: a branch that relied on a value changed meanwhile is
//! refused. With the other rules only writes are compared, so a decision taken on a stale
//! read goes unnoticed (write skew).
use crate::heap::{Fault, Memory};
use crate::inline::{InlineHeap, InlineRef};
use crate::pages::Pages;
pub use crate::pages::{Edit, View};
use std::{cell::Cell, sync::Arc};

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
    /// Refuse a branch if any word it read or wrote has changed since its fork. Tasks that
    /// use only `Strict` objects behave as if they had run one after the other.
    Strict,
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
    /// Value in the branch being joined. Equal to `base` if a `Strict` word was only read.
    pub theirs: i64,
}

/// Why a branch was refused.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Refusal {
    Conflicts(Vec<Conflict>),
    /// Name of the invariant that the merged state would break.
    Broken(&'static str),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Outcome {
    Merged,
    /// The task faulted: its branch is dropped, as if it had never run.
    Faulted(Fault),
    Panicked,
    Conflicts(Vec<Conflict>),
    Broken(&'static str),
}

struct Object {
    rule: Merge,
    data: Pages,
}

type Check = Box<dyn Fn(&[View]) -> bool + Send + Sync>;

struct Invariant {
    name: &'static str,
    objects: Vec<SharedRef>,
    check: Check,
}

#[derive(Default)]
pub struct Shared {
    objects: Vec<Object>,
    invariants: Vec<Invariant>,
    /// Number of joins that changed something.
    version: u64,
    /// Identity of this store, so that a branch can't be joined to another one.
    id: Arc<()>,
}

/// An object as seen by a branch.
struct Copy {
    data: Pages,
    /// `Strict` objects only (empty otherwise): one bit per word read or written, one u64 per page.
    touched: Vec<Cell<u64>>,
}

impl Copy {
    #[inline(always)]
    fn touch(&self, i: usize) {
        if let Some(w) = self.touched.get(i / 64) {
            w.set(w.get() | 1 << (i % 64));
        }
    }
    fn touch_all(&self) {
        self.touched.iter().for_each(|w| w.set(u64::MAX));
    }
}

/// What became of a task run by `settle`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Settled {
    /// Never `Conflicts`.
    pub outcome: Outcome,
    /// Round in which the task ended, from 1. Tasks took effect by round, then in list order.
    pub round: usize,
}

pub struct Branch {
    base: Vec<Pages>,
    now: Vec<Copy>,
    version: u64,
    origin: Arc<()>,
}

impl Shared {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, rule: Merge, data: Vec<i64>) -> SharedRef {
        self.objects.push(Object { rule, data: Pages::new(&data) });
        SharedRef(self.objects.len() as u32 - 1)
    }

    pub fn get(&self, r: SharedRef) -> View<'_> {
        self.objects[r.0 as usize].data.view()
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    /// Declare a rule on some objects. It is checked by every join that changes one of them.
    /// Panics if it is false already.
    pub fn invariant(&mut self, name: &'static str, objects: &[SharedRef], check: impl Fn(&[View]) -> bool + Send + Sync + 'static) {
        let now: Vec<_> = objects.iter().map(|&r| self.get(r)).collect();
        assert!(check(&now), "invariant already broken: {name}");
        self.invariants.push(Invariant { name, objects: objects.to_vec(), check: Box::new(check) });
    }

    /// Copies one pointer per object, never the data. `Strict` objects add one bit per word.
    pub fn fork(&self) -> Branch {
        let base: Vec<_> = self.objects.iter().map(|o| o.data.clone()).collect();
        let now = self.objects.iter().map(|o| Copy {
            data: o.data.clone(),
            touched: vec![Cell::new(0); if o.rule == Merge::Strict { o.data.count() } else { 0 }],
        });
        Branch { now: now.collect(), base, version: self.version, origin: self.id.clone() }
    }

    /// Merge a branch, or list every conflict and change nothing.
    pub fn join(&mut self, branch: Branch) -> Result<(), Refusal> {
        let mut conflicts = Vec::new();
        let (merged, mut stale) = self.merge(&branch, |c| {
            let ours = c.ours;
            conflicts.push(c);
            ours
        });
        conflicts.append(&mut stale);
        if !conflicts.is_empty() {
            return Err(Refusal::Conflicts(conflicts));
        }
        self.commit(merged)
    }

    /// Merge a branch, asking `resolve` for the value of each conflicting `Exclusive` word.
    /// A stale `Strict` word is still refused: the task decided on it, so no value repairs that.
    pub fn join_with(&mut self, branch: Branch, resolve: impl FnMut(Conflict) -> i64) -> Result<(), Refusal> {
        let (merged, stale) = self.merge(&branch, resolve);
        if !stale.is_empty() {
            return Err(Refusal::Conflicts(stale));
        }
        self.commit(merged)
    }

    fn commit(&mut self, merged: Vec<(usize, Pages)>) -> Result<(), Refusal> {
        if merged.is_empty() {
            return Ok(());
        }
        let change = |r: &SharedRef| merged.iter().find(|(k, _)| *k == r.0 as usize).map(|(_, d)| d.view());
        for inv in &self.invariants {
            if inv.objects.iter().any(|r| change(r).is_some()) {
                let next: Vec<_> = inv.objects.iter().map(|r| change(r).unwrap_or(self.get(*r))).collect();
                if !(inv.check)(&next) {
                    return Err(Refusal::Broken(inv.name));
                }
            }
        }
        self.version += 1;
        for (k, data) in merged {
            self.objects[k].data = data;
        }
        Ok(())
    }

    /// Returns the new contents, and the stale words of `Strict` objects. Pages that nobody
    /// else changed are never compared word by word.
    fn merge(&self, b: &Branch, mut resolve: impl FnMut(Conflict) -> i64) -> (Vec<(usize, Pages)>, Vec<Conflict>) {
        assert!(Arc::ptr_eq(&self.id, &b.origin), "branch joined to a foreign store");
        let (mut out, mut stale) = (Vec::new(), Vec::new());
        for (k, (base, copy)) in b.base.iter().zip(&b.now).enumerate() {
            let (object, rule) = (SharedRef(k as u32), self.objects[k].rule);
            let (ours, theirs) = (&self.objects[k].data, &copy.data);
            let written = !base.same(theirs);
            let grow_only = matches!(rule, Merge::Max | Merge::Union);
            if base.same(ours) && !grow_only {
                // Nobody else wrote to this object since the fork: take the branch's as is.
                if written {
                    out.push((k, theirs.clone()));
                }
                continue;
            }
            if rule == Merge::Strict {
                for (p, bits) in copy.touched.iter().enumerate() {
                    if bits.get() == 0 || base.same_page(ours, p) {
                        continue;
                    }
                    let (base, ours, theirs) = (base.page(p), ours.page(p), theirs.page(p));
                    for i in (0..64).filter(|i| bits.get() >> i & 1 == 1 && base[*i] != ours[*i]) {
                        stale.push(Conflict { object, index: p * 64 + i, base: base[i], ours: ours[i], theirs: theirs[i] });
                    }
                }
            }
            if !written {
                continue;
            }
            let mut merged = ours.clone();
            for p in (0..base.count()).filter(|&p| !base.same_page(theirs, p)) {
                if base.same_page(ours, p) && !grow_only {
                    merged.take_page(theirs, p);
                    continue;
                }
                let (base, ours, theirs) = (base.page(p), ours.page(p), theirs.page(p));
                let touched = copy.touched.get(p).map_or(0, Cell::get);
                merged.set_page(p, std::array::from_fn(|i| {
                    let (base, ours, theirs) = (base[i], ours[i], theirs[i]);
                    match rule {
                        Merge::Sum => ours.wrapping_add(theirs.wrapping_sub(base)),
                        Merge::Max => ours.max(theirs),
                        Merge::Union => ours | theirs,
                        Merge::Strict if touched >> i & 1 == 1 => theirs,
                        Merge::Strict => ours,
                        Merge::Exclusive if theirs == base || theirs == ours => ours,
                        Merge::Exclusive if ours == base => theirs,
                        Merge::Exclusive => resolve(Conflict { object, index: p * 64 + i, base, ours, theirs }),
                    }
                }));
            }
            out.push((k, merged));
        }
        (out, stale)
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
                    Err(Refusal::Conflicts(c)) => Outcome::Conflicts(c),
                    Err(Refusal::Broken(name)) => Outcome::Broken(name),
                },
            })
            .collect()
    }

    /// Like `rendezvous`, but refused tasks run again on a fresh branch until none is left.
    /// Always ends: the first task of a round works on current data, so it can't conflict, and
    /// if it breaks an invariant, that is final. Each round settles at least one. Tasks may run several times and must only act on their branch.
    pub fn settle<F>(&mut self, tasks: &[F]) -> Vec<Settled>
    where
        F: Fn(&mut Branch) -> Result<(), Fault> + Sync,
    {
        let mut settled = vec![None; tasks.len()];
        let mut left: Vec<usize> = (0..tasks.len()).collect();
        let mut round = 0;
        while !left.is_empty() {
            round += 1;
            let again: Vec<_> = left.iter().map(|&k| &tasks[k]).collect();
            let outcomes = self.rendezvous(&again);
            left = left
                .into_iter()
                .zip(outcomes)
                .enumerate()
                .filter_map(|(n, (k, outcome))| {
                    if matches!(outcome, Outcome::Conflicts(_)) || n > 0 && matches!(outcome, Outcome::Broken(_)) {
                        return Some(k);
                    }
                    settled[k] = Some(Settled { outcome, round });
                    None
                })
                .collect();
        }
        settled.into_iter().flatten().collect()
    }
}

impl Branch {
    /// Version of the store at the fork.
    pub fn version(&self) -> u64 {
        self.version
    }

    #[inline(always)]
    pub fn load(&self, r: SharedRef, i: i64) -> Result<i64, Fault> {
        let o = self.now.get(r.0 as usize).ok_or(Fault::StaleRef)?;
        let v = o.data.get(i as usize).ok_or(Fault::OutOfBounds)?;
        o.touch(i as usize);
        Ok(v)
    }

    #[inline(always)]
    pub fn store(&mut self, r: SharedRef, i: i64, v: i64) -> Result<(), Fault> {
        let o = self.now.get_mut(r.0 as usize).ok_or(Fault::StaleRef)?;
        if i as usize >= o.data.len() {
            return Err(Fault::OutOfBounds); // checked first, so a bad write copies nothing
        }
        o.touch(i as usize);
        o.data.set(i as usize, v); // copies a page on its first write only
        Ok(())
    }

    /// Read the whole object, for tight loops. Counts as reading every word.
    pub fn view(&self, r: SharedRef) -> Result<View<'_>, Fault> {
        let o = self.now.get(r.0 as usize).ok_or(Fault::StaleRef)?;
        o.touch_all();
        Ok(o.data.view())
    }

    /// Edit the whole object, for tight loops. Copies every page, and counts as
    /// touching every word.
    pub fn edit(&mut self, r: SharedRef) -> Result<Edit<'_>, Fault> {
        let o = self.now.get_mut(r.0 as usize).ok_or(Fault::StaleRef)?;
        o.touch_all();
        Ok(o.data.edit())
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
