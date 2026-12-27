// memvirt/src/heap.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.1

//! Trusted core: every reference is (generation, index) into a slot table.
//! Real positions never leave this file.

/// Opaque reference: generation in the high 32 bits, slot index in the low 32.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Ref(u64);

impl Ref {
    /// Points at reserved slot 0 with a generation that is never issued.
    pub const NULL: Ref = Ref(0);
    #[inline(always)]
    fn new(index: u32, generation: u32) -> Self {
        Ref((generation as u64) << 32 | index as u64)
    }
    #[inline(always)]
    fn index(self) -> usize {
        self.0 as u32 as usize
    }
    #[inline(always)]
    fn generation(self) -> u32 {
        (self.0 >> 32) as u32
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fault {
    /// Null, freed or recycled object.
    StaleRef,
    OutOfBounds,
    /// Write to a frozen object.
    ReadOnly,
    /// The word is plain data, not a reference written by `store_ref`.
    NotARef,
    QuotaExceeded,
    BadSize,
    /// Shared object used outside an atomic function, or `Cancel` with nothing to cancel.
    NoTransaction,
    /// `Send`, `Recv` or `Halt` inside an atomic function: it could not be undone.
    EffectInTransaction,
    StackOverflow,
}

/// How an attempt to commit ended. Unless `Done`, every write of the attempt is already undone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Commit {
    Done,
    /// Another transaction got there first: run again on fresh data.
    Retry,
    /// The result breaks an invariant, on current data: running again would not help.
    Broken,
}

/// What the VM needs from a memory. Implemented by the checked heap and by baselines.
pub trait Memory {
    type Handle: Copy;
    const NULL: Self::Handle;
    fn alloc(&mut self, len: i64) -> Result<Self::Handle, Fault>;
    fn free(&mut self, h: Self::Handle) -> Result<(), Fault>;
    fn load(&self, h: Self::Handle, i: i64) -> Result<i64, Fault>;
    fn store(&mut self, h: Self::Handle, i: i64, v: i64) -> Result<(), Fault>;
    fn load_ref(&self, h: Self::Handle, i: i64) -> Result<Self::Handle, Fault>;
    fn store_ref(&mut self, h: Self::Handle, i: i64, v: Self::Handle) -> Result<(), Fault>;

    /// Transactions, for memories that have them (see `transaction.rs`).
    fn begin(&mut self) -> Result<(), Fault> {
        Err(Fault::NoTransaction)
    }
    fn commit(&mut self) -> Result<Commit, Fault> {
        Err(Fault::NoTransaction)
    }
    fn rollback(&mut self) {}
}

#[derive(Clone, Copy)]
struct Slot {
    base: u32,
    len: u32,
    generation: u32,
    writable: bool,
    live: bool,
}

pub struct Heap {
    words: Vec<u64>,
    /// One tag per word: 1 if the word holds a real `Ref`. Prevents forged references.
    tags: Vec<u8>,
    slots: Vec<Slot>,
    free_slots: Vec<u32>,
    /// Free blocks by power-of-two size class.
    free_blocks: [Vec<u32>; 32],
    used: usize,
    quota: usize,
}

impl Heap {
    /// `quota` is in 8-byte words, counted after rounding up to a size class.
    pub fn new(quota: usize) -> Self {
        let reserved = Slot { base: 0, len: 0, generation: 1, writable: false, live: false };
        Heap {
            words: Vec::new(),
            tags: Vec::new(),
            slots: vec![reserved],
            free_slots: Vec::new(),
            free_blocks: Default::default(),
            used: 0,
            quota: quota.min(u32::MAX as usize),
        }
    }

    pub fn used(&self) -> usize {
        self.used
    }
    /// Size of the backing store, including holes.
    pub fn footprint(&self) -> usize {
        self.words.len()
    }

    #[inline(always)]
    fn slot(&self, r: Ref) -> Result<&Slot, Fault> {
        match self.slots.get(r.index()) {
            Some(s) if s.generation == r.generation() => Ok(s),
            _ => Err(Fault::StaleRef),
        }
    }

    /// Generation, then bounds. A negative index becomes a huge u64 and fails the bounds test.
    #[inline(always)]
    fn locate(&self, r: Ref, i: i64) -> Result<(usize, bool), Fault> {
        let s = self.slot(r)?;
        if i as u64 >= s.len as u64 {
            return Err(Fault::OutOfBounds);
        }
        Ok((s.base as usize + i as usize, s.writable))
    }

    /// Make an object read-only, for good.
    pub fn freeze(&mut self, r: Ref) -> Result<(), Fault> {
        self.slot(r)?;
        self.slots[r.index()].writable = false;
        Ok(())
    }

    /// Check once, then read freely. The borrow stops anyone freeing or moving the object.
    pub fn view(&self, r: Ref) -> Result<&[u64], Fault> {
        let s = self.slot(r)?;
        Ok(&self.words[s.base as usize..(s.base + s.len) as usize])
    }

    /// Slide live objects together. References stay valid: only `base` changes.
    pub fn compact(&mut self) {
        let mut order: Vec<usize> = (0..self.slots.len()).filter(|&i| self.slots[i].live).collect();
        order.sort_unstable_by_key(|&i| self.slots[i].base);
        let mut top = 0usize;
        for i in order {
            let (base, len) = (self.slots[i].base as usize, self.slots[i].len as usize);
            self.words.copy_within(base..base + len, top);
            self.tags.copy_within(base..base + len, top);
            self.slots[i].base = top as u32;
            top += len.next_power_of_two();
        }
        self.words.truncate(top);
        self.tags.truncate(top);
        self.words.shrink_to_fit();
        self.tags.shrink_to_fit();
        self.free_blocks = Default::default();
    }

    #[cfg(test)]
    fn age_slot(&mut self, r: Ref, generation: u32) -> Ref {
        self.slots[r.index()].generation = generation;
        Ref::new(r.index() as u32, generation)
    }
}

impl Memory for Heap {
    type Handle = Ref;
    const NULL: Ref = Ref::NULL;

    fn alloc(&mut self, len: i64) -> Result<Ref, Fault> {
        if len <= 0 || len > 1 << 30 {
            return Err(Fault::BadSize);
        }
        let len = len as usize;
        let size = len.next_power_of_two();
        let class = size.trailing_zeros() as usize;
        if self.used + size > self.quota {
            return Err(Fault::QuotaExceeded);
        }
        let base = match self.free_blocks[class].pop() {
            Some(b) => {
                let b = b as usize;
                self.words[b..b + size].fill(0);
                self.tags[b..b + size].fill(0);
                b
            }
            None => {
                // Holes of other classes can push the store past the quota: reclaim them first.
                if self.words.len() + size > self.quota {
                    self.compact();
                }
                let b = self.words.len();
                self.words.resize(b + size, 0);
                self.tags.resize(b + size, 0);
                b
            }
        };
        self.used += size;
        let (base, len) = (base as u32, len as u32);
        let index = match self.free_slots.pop() {
            Some(i) => i,
            None => {
                self.slots.push(Slot { base, len, generation: 1, writable: true, live: true });
                return Ok(Ref::new(self.slots.len() as u32 - 1, 1));
            }
        };
        let s = &mut self.slots[index as usize];
        *s = Slot { base, len, generation: s.generation, writable: true, live: true };
        Ok(Ref::new(index, s.generation))
    }

    fn free(&mut self, r: Ref) -> Result<(), Fault> {
        self.slot(r)?;
        let s = &mut self.slots[r.index()];
        let size = (s.len as usize).next_power_of_two();
        let base = s.base;
        s.live = false;
        // Every copy of the reference dies here. On overflow, the slot is retired
        // (generation 0 is never issued) so an old reference can never match again.
        s.generation = s.generation.wrapping_add(1);
        if s.generation != 0 {
            self.free_slots.push(r.index() as u32);
        }
        self.free_blocks[size.trailing_zeros() as usize].push(base);
        self.used -= size;
        Ok(())
    }

    #[inline(always)]
    fn load(&self, r: Ref, i: i64) -> Result<i64, Fault> {
        let (at, _) = self.locate(r, i)?;
        Ok(self.words[at] as i64)
    }

    #[inline(always)]
    fn store(&mut self, r: Ref, i: i64, v: i64) -> Result<(), Fault> {
        let (at, writable) = self.locate(r, i)?;
        if !writable {
            return Err(Fault::ReadOnly);
        }
        self.words[at] = v as u64;
        self.tags[at] = 0; // overwriting a reference with data destroys it
        Ok(())
    }

    #[inline(always)]
    fn load_ref(&self, r: Ref, i: i64) -> Result<Ref, Fault> {
        let (at, _) = self.locate(r, i)?;
        if self.tags[at] == 0 {
            return Err(Fault::NotARef);
        }
        Ok(Ref(self.words[at]))
    }

    #[inline(always)]
    fn store_ref(&mut self, r: Ref, i: i64, v: Ref) -> Result<(), Fault> {
        let (at, writable) = self.locate(r, i)?;
        if !writable {
            return Err(Fault::ReadOnly);
        }
        self.words[at] = v.0;
        self.tags[at] = 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhausted_generation_retires_the_slot() {
        let mut h = Heap::new(64);
        let r = h.alloc(1).unwrap();
        let last = h.age_slot(r, u32::MAX);
        h.free(last).unwrap();
        let fresh = h.alloc(1).unwrap();
        assert_ne!(fresh.index(), r.index());
        assert_eq!(h.load(r, 0), Err(Fault::StaleRef));
        assert_eq!(h.load(last, 0), Err(Fault::StaleRef));
    }
}
