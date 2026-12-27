# memvirt — design note

**Author**: Echopraxium with the collaboration of Claude AI
**Date**: 2026-12-27 (memvirt 0.1.3; TriskeleVM read at `faa9003`)
**Status**: experiment. Nothing here is used by TriskeleVM.

## 1. The question

What if memory were virtual at the level of the language, one object at a time, under a small
low-level supervisor? The MMU isolates processes by 4 KB pages. Most memory bugs happen between
objects of one process, where it sees nothing.

## 2. What was decided, and why

| Decision | Reason |
|---|---|
| A reference carries a **generation**, checked at each access | Freeing an object invalidates every copy of its references at once |
| References **can't be forged**: separate registers, one tag per memory word | Without it, any integer could become a valid reference and the generation would prove nothing |
| Two cores: **slot table** (`heap.rs`) and **inline header** (`inline.rs`) | The table can compact memory; the header is faster on scattered objects |
| A task **shares nothing**, or shares through **branches** | No lock and no data race in either case |
| Each shared object declares its **merge rule** | Only the meaning of the data says how to merge it |
| Joins follow a **fixed order** | The result never depends on thread timing |

## 3. What the tests establish

Tests, not proofs. All run with `cargo test --release`.

- Use after free, double free, out-of-bounds access and forged references are refused, and the VM
  names the faulty instruction.
- Both cores answer identically over 300,000 random operations.
- `Sum`, `Max` and `Union` give the same result whatever the join order (500 random cases).
- Tasks using only `Strict` objects give the result of running them one after the other
  (1,000 random cases).
- `Exclusive` lets write skew through. A test keeps that defect visible.

## 4. What was measured

Medians on a shared 2-core Linux machine. Orders of magnitude only: rerun the examples locally.

| Cost | Compared with | Slot table | Inline header |
|---|---|---|---|
| Large scattered list, in the VM | unchecked memory | x1.7 to 3.5 | x1.0 to 1.6 |
| Large scattered list, native | unchecked memory | x3.0 to 3.6 | x1.4 to 1.7 |
| Allocation cycle, in the VM | unchecked memory | x1.3 to 1.6 | x1.1 to 1.4 |

On a Windows PC, the slot table cost x1.15 (array), x1.25 (small list), x1.65 (allocation) and
x2.1 (large list) in the VM. The inline header has not been measured there.

- **Branches** on shared counters: 1.4 ns per increment when joined every 100,000 operations,
  against 6 to 8 ns for atomics and 23 to 49 ns for a lock. Joined every 1,000: 36 ns, a loss.
- **`Strict`** adds 1 to 4 % per read in the VM. Its real cost is contention: 8 tasks moving money
  between 4 accounts run 2.5 times each on average, against 1.02 with 1,024 accounts.

## 5. Are changes to variables transactional?

Mostly yes: a branch is a transaction, and a join is its commit.

| Property | Status |
|---|---|
| **Atomicity** | Yes. A conflict, a fault or a panic leaves no trace |
| **Consistency** | Not checked. Nothing lets an object declare an invariant |
| **Isolation** | Full with `Strict`. With `Exclusive`, write skew is possible |
| **Durability** | None. Memory only, no journal |

What separates this from a transactional language:

1. **The commit is collective.** Tasks commit at a rendezvous, not whenever they want.
2. **The transaction is the whole task.** Bytecode can't open, commit or cancel one. Three
   instructions would do: `Begin`, `Commit`, `Abort`.
3. **Private memory is outside.** After a refusal the task restarts from scratch, so its private
   heap is not rolled back but thrown away.
4. **External effects can't be undone.** A file write or a display must wait for the commit.

Declared **invariants** look like the most useful step: "at least one doctor on call", checked at
each commit whatever the merge rule. That would supply the missing C.

Known relatives: software transactional memory (Haskell `STM`, Clojure `ref`), database
multiversion concurrency control, Concurrent Revisions.

## 6. Grafting onto TriskeleVM

What the code shows today:

- **Pointers are plain integers.** One register bank, and `tsk-cc` compiles `ptrtoint` and
  `inttoptr` to a simple `D_MOV`. C also needs byte access and pointers inside objects. The
  unforgeable references of memvirt can't be used as they are.
- **One doorway.** Accesses go through `memory/mod.rs`, which checks segment limits only.
- **Two allocators start at the same address.** `malloc` (`libc/mod.rs`) and `A_ALLOC`
  (`memory/heap.rs`) both hand out memory from `HEAP_BASE`, without knowing each other. A program
  using both gets overlapping blocks. `tsk-cc` never emits `A_ALLOC`, so compiled C is safe;
  hand-written assembly is not.
- **`A_FREE` accepts a double free.** The next two allocations then return the same block
  (reproduced with a throwaway test).
- **C `free` does nothing.** A use after free is therefore harmless there, but freed memory is
  never reused, within 4 MB.

Suggested route, **untested**: memory tagging, in the manner of Arm MTE. VM addresses fit in 32
bits, so the high half of a pointer is free to carry a generation. A side table holds the current
generation of each 16-byte granule, and `memory/mod.rs` compares the two at each access.

- For: pointer arithmetic, inner pointers and byte access keep working; no new instruction.
- Against: an overflow inside the last granule goes unseen; a tag can be forged; code that cuts
  a pointer to 32 bits breaks; the table takes a quarter of the heap size.

This changes the architecture of the VM: to be agreed before any code, then validated with
`run_all_tests.py --clean`.

## 7. Open questions

1. Is one allocator enough for TriskeleVM, and which one stays?
2. Transactions: `Begin`/`Commit`/`Abort` in bytecode first, or declared invariants first?
3. Strings with a stored length (Pascal style): the object already knows its size. Byte access is
   missing, and `\0` stays necessary at the border with C.
4. FFI: native code bypasses every check. Copy, pin, or isolate it with hardware virtualization?
