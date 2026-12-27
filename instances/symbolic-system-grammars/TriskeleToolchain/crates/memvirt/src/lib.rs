// memvirt/src/lib.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Object-level virtual memory. Two trusted cores to compare: `heap.rs` (slot table) and
//! `inline.rs` (header next to the object). No `unsafe` in this library.
#![forbid(unsafe_code)]
pub mod branch;
pub mod heap;
pub mod inline;
pub mod linear;
pub mod pages;
pub mod supervisor;
pub mod tagged;
pub mod transaction;
pub mod vm;
