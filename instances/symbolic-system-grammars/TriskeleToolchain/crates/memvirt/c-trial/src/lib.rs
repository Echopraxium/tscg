// memvirt/c-trial/src/lib.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Runtime called by instrumented C code (see `run.py`). Single-threaded.
//! Heap pointers get bit 63 on top of their tag, to tell them from the native addresses of
//! globals and stack, which are not checked here.
use memvirt::tagged::TaggedMemory;
use std::ffi::c_void;

type Ptr = *mut c_void;
const HEAP: u64 = 1 << 63;

struct Runtime {
    mem: TaggedMemory,
    base: *mut u8,
}
static mut RUNTIME: Option<Runtime> = None;

fn rt() -> &'static mut Runtime {
    // SAFETY: the C programs of the trial have one thread, and no reference outlives a call.
    let slot = unsafe { &mut *std::ptr::addr_of_mut!(RUNTIME) };
    slot.get_or_insert_with(|| {
        let mut mem = TaggedMemory::new(0, 64 << 20);
        let base = mem.raw().as_mut_ptr();
        Runtime { mem, base }
    })
}
fn stop(what: &str, p: u64) -> ! {
    println!("FAULT {what} (address {:#x}, tag {:#x})", p as u32, p << 1 >> 33);
    std::process::exit(42)
}
fn tagged(p: u64) -> Ptr {
    (if p == 0 { 0 } else { p | HEAP }) as Ptr
}

/// Real address behind a pointer about to be used for `n` bytes.
#[no_mangle]
pub extern "C" fn mv_check(p: Ptr, n: u64) -> Ptr {
    let v = p as u64;
    if v & HEAP == 0 || n == 0 {
        return p;
    }
    let r = rt();
    match r.mem.check(v & !HEAP, n as usize) {
        Ok(at) => r.base.wrapping_add(at) as Ptr,
        Err(f) => stop(&format!("{f:?}"), v),
    }
}
#[no_mangle]
pub extern "C" fn mv_malloc(n: u64) -> Ptr {
    tagged(rt().mem.malloc(n as usize))
}
#[no_mangle]
pub extern "C" fn mv_calloc(n: u64, size: u64) -> Ptr {
    let Some(total) = n.checked_mul(size) else { return std::ptr::null_mut() };
    let p = rt().mem.malloc(total as usize);
    if p != 0 {
        rt().mem.slice(p, total as usize).expect("fresh block").fill(0);
    }
    tagged(p)
}
#[no_mangle]
pub extern "C" fn mv_realloc(p: Ptr, n: u64) -> Ptr {
    match rt().mem.realloc(p as u64 & !HEAP, n as usize) {
        Ok(q) => tagged(q),
        Err(f) => stop(&format!("{f:?}"), p as u64),
    }
}
#[no_mangle]
pub extern "C" fn mv_free(p: Ptr) {
    if let Err(f) = rt().mem.free(p as u64 & !HEAP) {
        stop(&format!("{f:?}"), p as u64);
    }
}
// Struct copies and the like: ranges are checked once.
#[no_mangle]
pub extern "C" fn mv_memmove(to: Ptr, from: Ptr, n: u64, _volatile: bool) {
    // SAFETY: both ranges have been checked, or are native addresses vouched for by the compiler.
    unsafe { std::ptr::copy(mv_check(from, n) as *const u8, mv_check(to, n) as *mut u8, n as usize) }
}
#[no_mangle]
pub extern "C" fn mv_memset(to: Ptr, v: u8, n: u64, _volatile: bool) {
    // SAFETY: as above.
    unsafe { std::ptr::write_bytes(mv_check(to, n) as *mut u8, v, n as usize) }
}
