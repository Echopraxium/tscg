// memvirt/tests/tagged.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

use memvirt::tagged::{TagFault::{self, *}, TaggedMemory};

fn ok1(m: &TaggedMemory, p: u64) -> Result<(), TagFault> { m.load::<1>(p).map(|_| ()) }

#[test]
fn what_c_does_with_pointers_keeps_working() {
    let mut m = TaggedMemory::<true>::new(64, 4096);
    let p = m.malloc(40);
    // p[i], *(p + 5), &s->field and back, one past the end
    for i in 0..5 { m.store(p + i * 8, (i * 10).to_le_bytes()).unwrap(); }
    let field = p + 24;
    assert_eq!(m.load(field).map(u64::from_le_bytes), Ok(30));
    assert_eq!(m.load(field - 24 + 8).map(u64::from_le_bytes), Ok(10));
    let end = p + 40;
    assert!(p < end && end - p == 40);
    assert_eq!(m.load(end.wrapping_add(-8i64 as u64)).map(u64::from_le_bytes), Ok(40));
    // bytes, unaligned access across granules
    m.store(p + 13, 0x1122334455667788u64.to_le_bytes()).unwrap();
    assert_eq!((m.load::<1>(p + 13), m.load::<1>(p + 20)), (Ok([0x88]), Ok([0x11])));
    // pointer stored in memory, then moved by a byte copy
    let q = m.malloc(8);
    m.store(q, p.to_le_bytes()).unwrap();
    let r = m.malloc(8);
    let copy = m.slice(q, 8).unwrap().to_vec();
    m.slice(r, 8).unwrap().copy_from_slice(&copy);
    assert_eq!(m.load(r).map(u64::from_le_bytes), Ok(p));
    // flag in the low bit; two pointers folded by XOR
    assert_eq!((p | 1) & !1, p);
    assert_eq!((p ^ q) ^ q, p);
    // globals have plain addresses
    let g = m.global(16);
    assert_eq!(g >> 32, 0);
    m.store(g, [7u8]).unwrap();
}

#[test]
fn mistakes_are_caught() {
    let mut m = TaggedMemory::<true>::new(0, 4096);
    let (a, b) = (m.malloc(5), m.malloc(32));
    assert_eq!(ok1(&m, a + 4), Ok(()));
    assert_eq!(ok1(&m, a + 5), Err(PastEnd));
    assert_eq!(m.load::<4>(a + 2).map(|_| ()), Err(PastEnd));
    assert_eq!(ok1(&m, a + 16), Err(Mismatch));
    assert_eq!(ok1(&m, a.wrapping_sub(1)), Err(Mismatch));
    assert_eq!(m.load::<8>(b + 28).map(|_| ()), Err(Mismatch));
    assert_eq!(ok1(&m, a + ((b as u32 - a as u32) as u64)), Err(Mismatch)); // lands in b with a's tag
    for bad in [0, 1, u64::MAX, b as u32 as u64, 0xFFFF_FFFF] { assert_eq!(ok1(&m, bad), Err(Mismatch)); }
    assert_eq!((m.free(b + 16), m.free(b + 1), m.free(b as u32 as u64)), (Err(BadFree), Err(BadFree), Err(BadFree)));
    assert_eq!((m.free(b), m.free(0)), (Ok(()), Ok(())));
    assert_eq!((ok1(&m, b), m.free(b)), (Err(Mismatch), Err(BadFree)));
    let c = m.malloc(32);
    assert_eq!(c as u32, b as u32); // same place, new tag
    assert_eq!((ok1(&m, b), ok1(&m, c)), (Err(Mismatch), Ok(())));
    let z = m.malloc(0);
    assert!(z != 0 && ok1(&m, z).is_err() && m.free(z).is_ok());
    assert_eq!(m.malloc(1 << 20), 0);
}

#[test]
fn realloc_moves_the_data_and_kills_the_old_pointer() {
    let mut m = TaggedMemory::<true>::new(0, 4096);
    let p = m.malloc(20);
    m.store(p + 12, 77u64.to_le_bytes()).unwrap();
    let q = m.realloc(p, 100).unwrap();
    assert_eq!((m.load(q + 12).map(u64::from_le_bytes), ok1(&m, p)), (Ok(77), Err(Mismatch)));
}

/// Known limits, kept visible.
#[test]
fn what_is_not_caught() {
    let mut m = TaggedMemory::<true>::new(64, 4096);
    // An allocator written in C: two objects inside one block are one object for the table.
    let pool = m.malloc(64);
    let (first, second) = (pool, pool + 32);
    m.store(second, [1u8]).unwrap();
    assert_eq!(m.store(first + 32, [9u8]), Ok(()));
    // Neighbouring globals.
    let (g, h) = (m.global(16), m.global(16));
    assert_eq!(m.store(g + 16, [9u8]), Ok(()));
    assert_eq!(m.load::<1>(h), Ok([9]));
    // Granule precision misses small overflows.
    let mut coarse = TaggedMemory::<false>::new(0, 256);
    let a = coarse.malloc(5);
    assert_eq!((coarse.load::<1>(a + 5).is_ok(), coarse.load::<1>(a + 16).is_ok()), (true, false));
}

/// Every wrong access is refused and every right one allowed, over a random life of the heap.
#[test]
fn random_against_model() {
    let mut m = TaggedMemory::<true>::new(0, 1 << 16);
    let mut x = 0x9E3779B97F4A7C15u64;
    let mut rnd = move |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) as usize % n };
    let mut live: Vec<(u64, Vec<u8>)> = Vec::new();
    let mut dead: Vec<u64> = Vec::new();
    let mut wrong = 0;
    for step in 0..300_000 {
        match rnd(8) {
            0 => { let n = 1 + rnd(100); let p = m.malloc(n); if p != 0 { m.slice(p, n).unwrap().fill(0); live.push((p, vec![0; n])); } }
            1 if !live.is_empty() => { let (p, _) = live.swap_remove(rnd(live.len())); m.free(p).unwrap(); dead.push(p); }
            2 if !dead.is_empty() => { let p = dead[rnd(dead.len())]; assert!(ok1(&m, p + rnd(200) as u64).is_err()); assert!(m.free(p).is_err()); wrong += 2; }
            _ if !live.is_empty() => {
                let k = rnd(live.len());
                let (p, model) = &mut live[k];
                let i = rnd(400) as i64 - 150;
                let at = p.wrapping_add(i as u64);
                let inside = i >= 0 && i as usize + 4 <= model.len();
                if rnd(2) == 0 {
                    let r = m.store(at, [step as u8; 4]);
                    assert_eq!(r.is_ok(), inside);
                    if inside { model[i as usize..i as usize + 4].fill(step as u8); }
                } else {
                    match m.load::<4>(at) { Ok(v) => assert_eq!(v, model[i as usize..i as usize + 4]), Err(_) => assert!(!inside) }
                }
                wrong += !inside as u32;
            }
            _ => {}
        }
    }
    assert!(wrong > 50_000);
}
