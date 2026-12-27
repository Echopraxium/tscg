# memvirt

**Author**: Echopraxium with the collaboration of Claude AI
**Status**: standalone experiment, not used by TriskeleVM and not a workspace member

Prototype of object-level virtual memory: programs only hold opaque references
(slot index + generation). A small trusted core, `src/heap.rs`, checks every access.

Run from this folder (`crates/memvirt`):

    cargo test --release
    cargo run --release --example demo
    cargo run --release --example bench
    cargo run --release --example branches
    cargo run --release --example strict
    cargo run --release --example transactions
    cargo run --release --example tagged

Decisions, measurements, limits and the route to TriskeleVM: [DESIGN.md](DESIGN.md).

| File | Role |
|---|---|
| `src/heap.rs` | Trusted core, slot table: generations, bounds, read-only objects, reference tags, quota, compaction |
| `src/inline.rs` | Alternative core: header next to the object, faster on scattered objects, no compaction |
| `src/vm.rs` | Mini register VM, integers and references in separate banks |
| `src/supervisor.rs` | Isolated tasks, integer messages, restart after a fault |
| `src/branch.rs` | Shared objects without locks: one branch per task, merged at a rendezvous |
| `src/pages.rs` | Shared objects cut into pages of 64 words, copied only when written |
| `src/transaction.rs` | Atomic functions that commit at any time, with undo of private memory |
| `src/tagged.rs` | Checked memory for C-like pointers: a tag in the high half, one per 16 bytes |
| `c-trial/` | Runs real C on tagged pointers (needs clang and Python, tested on Linux only) |
| `src/linear.rs` | Baseline: flat memory, only the arena edge is checked |

The library has no `unsafe` and no dependency. The benchmark uses `unsafe` for its unchecked baseline.

## Limits

- Memory is made of 8-byte words, with no byte access or interior pointers.
- Leaks are not detected, only capped by the quota.
- Supervisor tasks take turns on one thread, and messages are integers. Branches use real threads.
- Only `Strict` objects track reads. With the other merge rules, a decision based on a stale read
  is not detected (write skew).
- No FFI: native code would bypass every check.
- After a restart, the message being handled is lost and the task starts from scratch.
