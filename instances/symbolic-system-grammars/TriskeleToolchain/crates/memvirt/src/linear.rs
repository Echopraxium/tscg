// memvirt/src/linear.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Baseline: flat memory, addresses are plain integers, only the arena edge is checked
//! (the WebAssembly model). Bugs between objects go unnoticed.
use crate::heap::{Fault, Memory};

#[derive(Default)]
pub struct Linear {
    words: Vec<u64>,
    free_blocks: [Vec<u64>; 32],
}

impl Memory for Linear {
    type Handle = u64;
    const NULL: u64 = 0;
    // One header word per block holds its size class.
    fn alloc(&mut self, len: i64) -> Result<u64, Fault> {
        if len <= 0 || len > 1 << 30 {
            return Err(Fault::BadSize);
        }
        let size = (len as usize).next_power_of_two();
        let class = size.trailing_zeros() as usize;
        if let Some(a) = self.free_blocks[class].pop() {
            self.words[a as usize..a as usize + size].fill(0);
            return Ok(a);
        }
        self.words.push(class as u64);
        let a = self.words.len();
        self.words.resize(a + size, 0);
        Ok(a as u64)
    }
    fn free(&mut self, a: u64) -> Result<(), Fault> {
        let class = *self.words.get((a as usize).wrapping_sub(1)).ok_or(Fault::OutOfBounds)?;
        self.free_blocks.get_mut(class as usize).ok_or(Fault::BadSize)?.push(a);
        Ok(())
    }
    #[inline(always)]
    fn load(&self, a: u64, i: i64) -> Result<i64, Fault> {
        self.words.get(a.wrapping_add(i as u64) as usize).map(|&w| w as i64).ok_or(Fault::OutOfBounds)
    }
    #[inline(always)]
    fn store(&mut self, a: u64, i: i64, v: i64) -> Result<(), Fault> {
        *self.words.get_mut(a.wrapping_add(i as u64) as usize).ok_or(Fault::OutOfBounds)? = v as u64;
        Ok(())
    }
    #[inline(always)]
    fn load_ref(&self, a: u64, i: i64) -> Result<u64, Fault> {
        self.load(a, i).map(|v| v as u64)
    }
    #[inline(always)]
    fn store_ref(&mut self, a: u64, i: i64, v: u64) -> Result<(), Fault> {
        self.store(a, i, v as i64)
    }
}
