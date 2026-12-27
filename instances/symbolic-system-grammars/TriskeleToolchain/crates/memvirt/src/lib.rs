// memvirt/src/lib.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Object-level virtual memory. The trusted core is `heap.rs`; no `unsafe` in this library.
#![forbid(unsafe_code)]
pub mod heap;
pub mod linear;
pub mod supervisor;
pub mod vm;
