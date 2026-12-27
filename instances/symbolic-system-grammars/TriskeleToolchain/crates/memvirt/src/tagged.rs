// memvirt/src/tagged.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Checked memory for languages where a pointer is a number, such as C.
//!
//! A pointer is 64 bits: address in the low half, tag in the high half. Memory is cut into
//! granules of 16 bytes, and a side table holds the tag of each one. An access is allowed if
//! both tags agree. Adding to a pointer keeps its tag, so arithmetic, inner pointers and byte
//! access work unchanged. Same principle as Arm MTE, with 28-bit tags instead of 4.
//!
//! Limits: a number can be made into a pointer, so this catches mistakes, not attackers; a
//! pointer cut to 32 bits loses its tag; memory handed out by an allocator written in C, inside
//! one big block, counts as one object.

const GRANULE: usize = 16;
/// Table entry: tag in the high 28 bits; in the low 4, bytes in use in the granule (0 = all 16).
const FREE: u32 = 0xFFFF_FFF0;
const HEADER: u32 = 0xFFFF_FFE0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TagFault {
    /// Freed, foreign, null or invented pointer, or an overflow into something else.
    Mismatch,
    /// Overflow into the unused end of the last granule.
    PastEnd,
    /// Not the start of a live allocation.
    BadFree,
}

/// With `EXACT`, sizes are checked to the byte; otherwise to the granule.
pub struct TaggedMemory<const EXACT: bool = true> {
    bytes: Vec<u8>,
    table: Vec<u32>,
    static_top: usize,
    heap: usize,
    top: usize,
    /// Free blocks by power-of-two number of granules, header included.
    free_blocks: [Vec<u32>; 32],
    count: u32,
}

impl<const EXACT: bool> TaggedMemory<EXACT> {
    /// Sizes in bytes. Static memory (globals, stack) has tag 0: plain addresses work there.
    pub fn new(statics: usize, heap: usize) -> Self {
        let start = GRANULE + statics.next_multiple_of(GRANULE);
        let size = start + heap.next_multiple_of(GRANULE);
        assert!(size <= u32::MAX as usize, "addresses are 32 bits");
        let mut table = vec![0; size / GRANULE];
        table[0] = FREE; // null pointer
        table[start / GRANULE..].fill(FREE);
        TaggedMemory { bytes: vec![0; size], table, static_top: GRANULE, heap: start, top: start, free_blocks: Default::default(), count: 0 }
    }

    /// Room for a global. Never freed, and not separated from its neighbours. 0 if full.
    pub fn global(&mut self, size: usize) -> u64 {
        let at = self.static_top;
        let end = at + size.next_multiple_of(GRANULE);
        if end > self.heap {
            return 0;
        }
        self.static_top = end;
        at as u64
    }

    /// Checks an access of `n` bytes and returns its real address.
    #[inline(always)]
    pub fn check(&self, p: u64, n: usize) -> Result<usize, TagFault> {
        let at = p as u32 as usize;
        let Some(&entry) = self.table.get(at / GRANULE) else { return Err(TagFault::Mismatch) };
        if entry >> 4 != (p >> 32) as u32 {
            return Err(TagFault::Mismatch);
        }
        let end = at % GRANULE + n;
        if end <= GRANULE && (!EXACT || entry & 15 == 0) {
            return Ok(at);
        }
        self.check_rest(at, n, entry)
    }

    /// Partly used granule, or access over several granules.
    fn check_rest(&self, at: usize, n: usize, first: u32) -> Result<usize, TagFault> {
        let used = |e: u32| if EXACT && e & 15 != 0 { (e & 15) as usize } else { GRANULE };
        let (mut g, mut end, mut entry) = (at / GRANULE, at % GRANULE + n, first);
        loop {
            if end <= used(entry) {
                return Ok(at);
            }
            if used(entry) < GRANULE {
                return Err(TagFault::PastEnd);
            }
            (g, end) = (g + 1, end - GRANULE);
            entry = *self.table.get(g).ok_or(TagFault::Mismatch)?;
            if entry >> 4 != first >> 4 {
                return Err(TagFault::Mismatch);
            }
        }
    }

    #[inline(always)]
    pub fn load<const N: usize>(&self, p: u64) -> Result<[u8; N], TagFault> {
        let at = self.check(p, N)?;
        Ok(self.bytes[at..at + N].try_into().expect("N bytes"))
    }
    #[inline(always)]
    pub fn store<const N: usize>(&mut self, p: u64, v: [u8; N]) -> Result<(), TagFault> {
        let at = self.check(p, N)?;
        self.bytes[at..at + N].copy_from_slice(&v);
        Ok(())
    }
    /// Check once, then use the bytes directly: for `memcpy`, `memset` and the like.
    pub fn slice(&mut self, p: u64, n: usize) -> Result<&mut [u8], TagFault> {
        if n == 0 {
            return Ok(&mut []);
        }
        let at = self.check(p, n)?;
        Ok(&mut self.bytes[at..at + n])
    }
    /// All the memory, unchecked: for a host that has called `check`.
    pub fn raw(&mut self) -> &mut [u8] {
        &mut self.bytes
    }

    fn next_tag(&mut self) -> u32 {
        loop {
            self.count = self.count.wrapping_add(1);
            // Odd multiplier: visits every 28-bit value before repeating, never two in a row.
            let tag = self.count.wrapping_mul(0x9E37_79B1) & 0x0FFF_FFFF;
            if tag != 0 && tag != FREE >> 4 && tag != HEADER >> 4 {
                return tag;
            }
        }
    }

    /// Like C: contents are arbitrary, 0 means no memory left. `malloc(0)` gives a pointer that
    /// can be freed but not used.
    pub fn malloc(&mut self, size: usize) -> u64 {
        if size > self.bytes.len() {
            return 0;
        }
        let blocks = (1 + size.div_ceil(GRANULE)).next_power_of_two();
        let base = match self.free_blocks[blocks.trailing_zeros() as usize].pop() {
            Some(b) => b as usize,
            None => {
                let b = self.top;
                if b + blocks * GRANULE > self.bytes.len() {
                    return 0;
                }
                self.top += blocks * GRANULE;
                b
            }
        };
        let (tag, g) = (self.next_tag(), base / GRANULE);
        // The header granule is out of reach of any pointer: it also stops underflows.
        self.bytes[base..base + 4].copy_from_slice(&(size as u32).to_le_bytes());
        self.bytes[base + 4..base + 8].copy_from_slice(&tag.to_le_bytes());
        self.table[g] = HEADER;
        let used = size.div_ceil(GRANULE);
        self.table[g + 1..g + 1 + used].fill(tag << 4);
        if used > 0 {
            self.table[g + used] |= (size % GRANULE) as u32;
        }
        (tag as u64) << 32 | (base + GRANULE) as u64
    }

    /// Size of a live allocation, given its exact start.
    pub fn size_of(&self, p: u64) -> Result<usize, TagFault> {
        let at = p as u32 as usize;
        if at % GRANULE != 0 || at <= self.heap || self.table.get(at / GRANULE - 1) != Some(&HEADER) {
            return Err(TagFault::BadFree);
        }
        let word = |i: usize| u32::from_le_bytes(self.bytes[i..i + 4].try_into().expect("4 bytes"));
        if word(at - GRANULE + 4) != (p >> 32) as u32 {
            return Err(TagFault::BadFree);
        }
        Ok(word(at - GRANULE) as usize)
    }

    /// Every copy of the pointer dies here. `free(0)` does nothing, as in C.
    pub fn free(&mut self, p: u64) -> Result<(), TagFault> {
        if p == 0 {
            return Ok(());
        }
        let used = 1 + self.size_of(p)?.div_ceil(GRANULE);
        let g = p as u32 as usize / GRANULE - 1;
        self.table[g..g + used].fill(FREE);
        self.free_blocks[used.next_power_of_two().trailing_zeros() as usize].push((g * GRANULE) as u32);
        Ok(())
    }

    /// The object always moves: old pointers die even if it could have grown in place.
    pub fn realloc(&mut self, p: u64, size: usize) -> Result<u64, TagFault> {
        if p == 0 {
            return Ok(self.malloc(size));
        }
        let old = self.size_of(p)?;
        let new = self.malloc(size);
        if new != 0 {
            let (from, to) = (p as u32 as usize, new as u32 as usize);
            self.bytes.copy_within(from..from + old.min(size), to);
            self.free(p)?;
        }
        Ok(new)
    }
}
