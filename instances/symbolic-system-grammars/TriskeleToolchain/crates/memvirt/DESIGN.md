# memvirt — design note

**Author**: Echopraxium with the collaboration of Claude AI
**Date**: 2026-12-28 (memvirt 0.1.7; TriskeleVM read at `faa9003`)
**Status**: experiment. Its purpose is to try ideas for an extension, an evolution or a successor of
Rust. Grafting onto TriskeleVM is not a goal. The language itself is in `../trs`.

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
| Joins at a rendezvous follow a **fixed order** | The result never depends on thread timing |
| Only **shared** objects are transactional, and only inside an **atomic function** | Private data pays nothing outside; the call gives the transaction a clear start and end |

## 3. What the tests establish

Tests, not proofs. All run with `cargo test --release`.

- Use after free, double free, out-of-bounds access and forged references are refused, and the VM
  names the faulty instruction.
- Both cores answer identically over 300,000 random operations.
- `Sum`, `Max` and `Union` give the same result whatever the join order (500 random cases).
- Tasks using only `Strict` objects give the result of running them one after the other
  (1,000 random cases).
- Merging by pages gives the same result as merging word by word (5,000 random cases).
- `Exclusive` lets write skew through. A test keeps that defect visible; another shows an
  invariant stopping it.
- Free-running transactions on `Strict` objects, on real threads, give the result of a
  one-at-a-time run in commit order (200 random cases of 60 transactions).
- An undone transaction restores private memory and registers (2,000 random cases).

## 4. What was measured

Medians on a shared 2-core Linux machine. Orders of magnitude only: rerun the examples locally.

| Cost | Compared with | Slot table | Inline header |
|---|---|---|---|
| Large scattered list, in the VM | unchecked memory | x1.7 to 3.5 | x1.0 to 1.6 |
| Large scattered list, native | unchecked memory | x3.0 to 3.6 | x1.4 to 1.7 |
| Allocation cycle, in the VM | unchecked memory | x1.3 to 1.6 | x1.1 to 1.4 |

On a Windows PC (8 threads used), in the VM, against unchecked memory:

| Cost | Slot table | Inline header |
|---|---|---|
| Array | x1.21 | x1.05 |
| Allocation cycle | x1.52 | x1.27 |
| Small list | x1.36 | x1.17 |
| Large scattered list | x2.15 | x1.26 |

The inline header wins everywhere there. On the same PC: branches break even with atomics when
joined about every 10,000 operations; `Strict` adds 8 % per read in the VM; the journal makes a
private write and read x2.7 inside a transaction.

- **Branches** on shared counters: 1.4 ns per increment when joined every 100,000 operations,
  against 6 to 8 ns for atomics and 23 to 49 ns for a lock. Joined every 1,000: 36 ns, a loss.
- **`Strict`** adds 1 to 4 % per read in the VM. Its real cost is contention: 8 tasks moving money
  between 4 accounts run 2.5 times each on average, against 1.02 with 1,024 accounts.

- **Transactions** are far from free. A transfer between two accounts of one object, 2 threads:

  | Accounts | Lock | Whole-object copies (0.1.4) | Pages of 64 words (0.1.5) |
  |---|---|---|---|
  | 16 | 20 to 140 ns | 0.9 us | 1.0 us |
  | 1,024 | 0.1 us | 1.7 us | 2.2 us |
  | 4,096 | 0.1 us | 11 us | 3.8 us |
  | 65,536 | 0.1 us | 100 us | 37 us |

  Pages make large objects about 3 times faster, and objects of one page or a few slightly slower.
  The rest still grows with size: the first write copies the *list* of pages.

## 5. Transactions

`CallAtomic` calls a function as a transaction: it opens at the call and commits at `Ret`. If
another transaction interfered, the function runs again, transparently. `Cancel` gives up. From
Rust, `Store::atomic` does the same with a closure.

| Property | Status |
|---|---|
| **Atomicity** | Yes. A conflict, a fault, a panic or `Cancel` leaves no trace, private memory included |
| **Consistency** | Yes, for declared invariants, checked on the merged state at each commit |
| **Isolation** | Full with `Strict`. With `Exclusive`, write skew is possible unless an invariant forbids it |
| **Durability** | None. Memory only, no journal on disk |

Rules:

- A shared object used outside an atomic function is a fault, not a silent race.
- Ordinary functions called inside belong to the transaction. So do inner atomic functions:
  `Cancel` in one of them cancels the outermost.
- `Send`, `Recv` and `Halt` are refused inside, since they can't be undone.
- An invariant broken on stale data causes a retry; on current data, the refusal is final and the
  caller receives `BROKEN`.

Limits:

- **Commit order depends on timing.** The result is always that of some one-at-a-time order, not
  always the same one. `rendezvous` stays the reproducible way.
- **No fairness.** One transaction always succeeds, but a long one can be beaten repeatedly by
  short ones.
- **Size still matters.** A write copies one page and the list of pages. Opening a transaction also costs one
  pointer per shared object.
- The supervisor does not run atomic functions yet.

Use a lock or `Sum` for a hot, simple value. Transactions earn their cost when an operation spans
several values that must stay consistent.

Known relatives: software transactional memory (Haskell `STM`, Clojure `ref`), database
multiversion concurrency control, Concurrent Revisions.

## 6. C code, seen from TriskeleVM

Kept for what it says about C, which a successor of Rust would meet behind `unsafe` and FFI.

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

What works for C: **memory tagging**, in the manner of Arm MTE, tried in `tagged.rs`. VM addresses fit
in 32 bits, so the high half of a pointer is free to carry a 28-bit tag. A side table holds the tag
of each 16-byte granule, and each access compares the two. TriskeleVM itself has not been changed.

What the trial shows:

- **C habits keep working**: arithmetic, inner pointers, unaligned bytes, pointers stored or copied
  as bytes, casts to a 64-bit integer and back, flags in the low bit, XOR.
- **Real C runs unchanged.** `c-trial/` compiles C with clang and sends every heap access through the
  core. A program of usual C habits and Doom's own allocator print the same results as without it.
- **Mistakes are stopped**: use after free or `realloc`, double free, underflow, overflow by one byte,
  free of an inner pointer. Over 300,000 random operations, no wrong access was missed.
- **Cost against a limit check only** (2-core Linux machine): 2 to 4 % in an interpreter, 16 to 41 %
  on a large scattered list. Native code would pay more: x1.3 to 1.7 on lists, x3.7 on a byte loop.
  Checking to the byte costs no more than checking to the granule.

What it does not solve:

- **Allocators written in C hide their objects.** Doom takes one 6 MB block and cuts it itself: an
  overflow from one of its objects into the next goes unseen. With one `malloc` per object, it is
  caught. Doom would need that change to be protected.
- **Globals and stack** are not separated from each other.
- **A pointer cut to 32 bits loses its tag.** gcc finds one such place in the Doom sources that
  compile here (`p_maputl.c`, line 849). It imitates an old bug and never uses the result as a pointer.
- Tags can be forged: this catches mistakes, not attackers.
- Memory: the table takes a quarter of the heap, plus 16 bytes per allocation.

## 7. Open questions

1. Arrays in `trs`: can the compiler remove bounds checks as it removes the others?
2. Large shared objects: turn the list of pages into a tree, to stop copying it whole?
3. Strings with a stored length (Pascal style): the object already knows its size. Byte access is
   missing, and `\0` stays necessary at the border with C.
4. FFI: native code bypasses every check. Copy, pin, or isolate it with hardware virtualization?
