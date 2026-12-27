// memvirt/src/inline.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.1

//! Second trusted core: the header sits next to the object instead of in a table.
//! A reference is (generation, position), so a check and the access it guards are neighbours.
//!
//! Block layout, in words: [generation | length] [writable bit + reference bitmap] [payload...]
//!
//! Safety rests on one rule: a position that once held a header holds one forever. Blocks are
//! therefore never moved, split or merged, which rules out compaction.
use crate::heap::{Fault, Memory};

const HEADER: usize = 2;
const WRITABLE: u64 = 1 << 63;
/// Payload words whose reference tag fits in the header; the others use `far_tags`.
const NEAR: usize = 63;

/// Opaque reference: generation in the high 32 bits, header position in the low 32.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct InlineRef(u64);

impl InlineRef {
    pub const NULL: InlineRef = InlineRef(0);
    #[inline(always)]
    fn at(self) -> usize {
        self.0 as u32 as usize
    }
}

pub struct InlineHeap {
    words: Vec<u64>,
    /// Same indices as `words`, used only by objects longer than `NEAR`. Grown on demand.
    far_tags: Vec<u8>,
    free_blocks: [Vec<u32>; 32],
    limit: usize,
}

impl InlineHeap {
    /// `limit` caps the whole store in 8-byte words, headers and holes included.
    pub fn new(limit: usize) -> Self {
        InlineHeap {
            // Position 0: a permanent empty object of generation 1, so NULL (generation 0) is stale.
            words: vec![1 << 32, 0],
            far_tags: Vec::new(),
            free_blocks: Default::default(),
            limit: limit.min(u32::MAX as usize),
        }
    }

    pub fn footprint(&self) -> usize {
        self.words.len()
    }

    /// Returns the object's length if the reference is current.
    #[inline(always)]
    fn len(&self, r: InlineRef) -> Result<usize, Fault> {
        match self.words.get(r.at()) {
            Some(&h) if h >> 32 == r.0 >> 32 => Ok(h as u32 as usize),
            _ => Err(Fault::StaleRef),
        }
    }

    #[inline(always)]
    fn locate(&self, r: InlineRef, i: i64) -> Result<usize, Fault> {
        if i as u64 >= self.len(r)? as u64 {
            return Err(Fault::OutOfBounds);
        }
        Ok(r.at() + HEADER + i as usize)
    }

    #[inline(always)]
    fn locate_mut(&self, r: InlineRef, i: i64) -> Result<usize, Fault> {
        let at = self.locate(r, i)?;
        if self.words[r.at() + 1] & WRITABLE == 0 {
            return Err(Fault::ReadOnly);
        }
        Ok(at)
    }

    pub fn freeze(&mut self, r: InlineRef) -> Result<(), Fault> {
        self.len(r)?;
        self.words[r.at() + 1] &= !WRITABLE;
        Ok(())
    }

    pub fn view(&self, r: InlineRef) -> Result<&[u64], Fault> {
        let (len, base) = (self.len(r)?, r.at() + HEADER);
        Ok(&self.words[base..base + len])
    }

    // Undo support for transactions.

    /// Raw word and tag, to be given back to `restore`.
    pub(crate) fn peek(&self, r: InlineRef, i: i64) -> Result<(u64, bool), Fault> {
        let at = self.locate(r, i)?;
        Ok((self.words[at], self.load_ref(r, i).is_ok()))
    }
    pub(crate) fn restore(&mut self, r: InlineRef, i: i64, (word, tagged): (u64, bool)) {
        // Can't fail: the word was written under this same reference.
        let _ = if tagged { self.store_ref(r, i, InlineRef(word)) } else { self.store(r, i, word as i64) };
    }
    /// First half of `free`: references die, but the block is not reused yet.
    pub(crate) fn retire(&mut self, r: InlineRef) -> Result<(), Fault> {
        let len = self.len(r)?;
        let next = ((r.0 >> 32) as u32).wrapping_add(1);
        self.words[r.at()] = (next as u64) << 32 | len as u64;
        Ok(())
    }
    /// Undo `retire`.
    pub(crate) fn revive(&mut self, r: InlineRef) {
        let len = self.words[r.at()] as u32 as u64;
        self.words[r.at()] = r.0 >> 32 << 32 | len;
    }
    /// Second half of `free`.
    pub(crate) fn recycle(&mut self, r: InlineRef) {
        let h = self.words[r.at()];
        // On overflow the block is abandoned: generation 0 is never issued.
        if h >> 32 != 0 {
            let class = (h as u32 as usize).next_power_of_two().trailing_zeros() as usize;
            self.free_blocks[class].push(r.at() as u32);
        }
    }
}

impl Memory for InlineHeap {
    type Handle = InlineRef;
    const NULL: InlineRef = InlineRef::NULL;

    fn alloc(&mut self, len: i64) -> Result<InlineRef, Fault> {
        if len <= 0 || len > 1 << 30 {
            return Err(Fault::BadSize);
        }
        let len = len as usize;
        let size = len.next_power_of_two();
        let class = size.trailing_zeros() as usize;
        let (at, generation) = match self.free_blocks[class].pop() {
            Some(at) => {
                let at = at as usize;
                self.words[at + HEADER..at + HEADER + size].fill(0);
                (at, self.words[at] >> 32)
            }
            None => {
                let at = self.words.len();
                if at + HEADER + size > self.limit {
                    return Err(Fault::QuotaExceeded);
                }
                self.words.resize(at + HEADER + size, 0);
                (at, 1)
            }
        };
        self.words[at] = generation << 32 | len as u64;
        self.words[at + 1] = WRITABLE;
        if len > NEAR {
            let end = at + HEADER + size;
            if self.far_tags.len() < end {
                self.far_tags.resize(end, 0);
            }
            self.far_tags[at + HEADER..end].fill(0);
        }
        Ok(InlineRef(generation << 32 | at as u64))
    }

    fn free(&mut self, r: InlineRef) -> Result<(), Fault> {
        self.retire(r)?;
        self.recycle(r);
        Ok(())
    }

    #[inline(always)]
    fn load(&self, r: InlineRef, i: i64) -> Result<i64, Fault> {
        Ok(self.words[self.locate(r, i)?] as i64)
    }

    #[inline(always)]
    fn store(&mut self, r: InlineRef, i: i64, v: i64) -> Result<(), Fault> {
        let at = self.locate_mut(r, i)?;
        self.words[at] = v as u64;
        if (i as usize) < NEAR {
            self.words[r.at() + 1] &= !(1 << i);
        } else {
            self.far_tags[at] = 0;
        }
        Ok(())
    }

    #[inline(always)]
    fn load_ref(&self, r: InlineRef, i: i64) -> Result<InlineRef, Fault> {
        let at = self.locate(r, i)?;
        let tagged = if (i as usize) < NEAR {
            self.words[r.at() + 1] >> i & 1 == 1
        } else {
            self.far_tags[at] == 1
        };
        if !tagged {
            return Err(Fault::NotARef);
        }
        Ok(InlineRef(self.words[at]))
    }

    #[inline(always)]
    fn store_ref(&mut self, r: InlineRef, i: i64, v: InlineRef) -> Result<(), Fault> {
        let at = self.locate_mut(r, i)?;
        self.words[at] = v.0;
        if (i as usize) < NEAR {
            self.words[r.at() + 1] |= 1 << i;
        } else {
            self.far_tags[at] = 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhausted_generation_abandons_the_block() {
        let mut h = InlineHeap::new(64);
        let r = h.alloc(1).unwrap();
        h.words[r.at()] = (u32::MAX as u64) << 32 | 1;
        let last = InlineRef((u32::MAX as u64) << 32 | r.at() as u64);
        h.free(last).unwrap();
        assert_ne!(h.alloc(1).unwrap().at(), r.at());
        assert_eq!(h.load(r, 0), Err(Fault::StaleRef));
        assert_eq!(h.load(last, 0), Err(Fault::StaleRef));
    }
}
