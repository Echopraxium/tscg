# memvirt

**Author**: Echopraxium with the collaboration of Claude AI
**Status**: standalone experiment, not used by TriskeleVM and not a workspace member

Prototype of object-level virtual memory: programs only hold opaque references
(slot index + generation). A small trusted core, `src/heap.rs`, checks every access.

Run from this folder (`crates/memvirt`):

    cargo test --release
    cargo run --release --example demo
    cargo run --release --example bench

| File | Role |
|---|---|
| `src/heap.rs` | Trusted core, slot table: generations, bounds, read-only objects, reference tags, quota, compaction |
| `src/inline.rs` | Alternative core: header next to the object, faster on scattered objects, no compaction |
| `src/vm.rs` | Mini register VM, integers and references in separate banks |
| `src/supervisor.rs` | Isolated tasks, integer messages, restart after a fault |
| `src/linear.rs` | Baseline: flat memory, only the arena edge is checked |

The library has no `unsafe` and no dependency. The benchmark uses `unsafe` for its unchecked baseline.

## Limits

- Memory is made of 8-byte words, with no byte access or interior pointers.
- Leaks are not detected, only capped by the quota.
- Tasks take turns on one thread, and messages are integers.
- No FFI: native code would bypass every check.
- After a restart, the message being handled is lost and the task starts from scratch.
