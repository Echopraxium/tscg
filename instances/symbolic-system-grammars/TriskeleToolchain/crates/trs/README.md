# trs — Transactional Rust

**Author**: Echopraxium with the collaboration of Claude AI
**Status**: experiment, version 0.1.0

A dialect of Rust. The syntax is Rust's; some rules are not. Files end in `.trs`, because code
that looks like Rust without giving all its guarantees should not be mistaken for it.

    cargo run --release -- run programs/tree.trs
    cargo run --release -- check programs/tree.trs     # how many checks are left
    cargo run --release -- emit programs/tree.trs      # the Rust it becomes
    cargo run --release -- bench programs/tree.trs
    cargo test --release

`trs` checks a program, then translates it to ordinary Rust, compiled by cargo.

## What differs from Rust

| | Rust | trs |
|---|---|---|
| `&T` | has a lifetime, reads only | no lifetime, can be kept anywhere, reads and writes |
| Two references that can write to one object | refused | allowed |
| Cycles | `Rc`, `Weak`, `RefCell` | plain references |
| Use of a dropped object | refused by the compiler | stops the task, with the line number |
| Freeing | automatic | `drop(x)`; what is forgotten is freed when the task ends |
| Integer overflow | ignored in release builds by default | stops the task |
| Shared data | `Arc<Mutex<T>>` | `#[shared(strict)] struct` |
| Transactions | none | `#[atomic] fn` |

    #[shared(strict)]              // or exclusive, sum, max, union
    #[invariant(balance >= 0)]     // checked at each commit
    struct Account { balance: i64 }

    #[atomic]                      // opens at the call, commits at the return, retries by itself
    fn transfer(from: &Account, to: &Account, amount: i64) {
        from.balance -= amount;
        to.balance += amount;
    }

- `attempt!(transfer(a, b, 10))` is `false` if an invariant refused it, with nothing changed.
- `spawn!(f(x), g(y))` runs calls side by side, waits, and gives the number of tasks stopped.

Refused by the compiler: shared data outside an atomic function; printing, spawning, or changing
private objects inside one, however deep the call; a private reference given to another task.

This version has `i64`, `bool`, structs, `&T`, `Option<&T>`, functions, `if`, `while`, `if let` and
`while let`. No generics, traits, closures, methods, strings or arrays.

## The question: can the compiler remove the checks?

Each access to an object must check that it still exists. The compiler skips the check when it can
prove the answer. Medians on a 2-core Linux machine, start-up included:

| Program | Checks removed while running | No check | Every access | Where needed | Ordinary Rust |
|---|---|---|---|---|---|
| `bodies`: few objects, long loop | 100 % | 319 ms | 342 ms | 319 ms | |
| `tree`: search tree with parent links | 58 % | 39 ms | 42 ms | 45 ms | 50 ms (`Rc`, `Weak`, `RefCell`) |
| `list`: linked list | 50 % | 68 ms | 61 ms | 61 ms | 62 ms (`Box`) |

1. **Yes, it can remove half of them or more**, without a single annotation.
2. **It hardly matters.** Checking *every* access costs 0 to 7 % here, because the generation sits
   next to the data. Differences of 10 %, in both directions, come from how the generated code
   happens to be laid out: `tree` is even slower with fewer checks.
3. **It stands next to ordinary Rust** on these programs. They are small, and all their data are
   integers: this says nothing yet about arrays or larger programs.

"No check" still has array bounds and overflow checks; it is not the speed of C.

## How far to trust it

- 1,200 runs of random programs that copy and drop references everywhere: no check was wrongly
  removed. Six deliberate bugs put in the compiler were all caught.
- Those tests found a real bug: the compiler hung on a loop in unreachable code.
- Not proved. A wrongly removed check would read the wrong object, never outside the heap.

## Limits

- Mistakes that Rust finds while compiling are found while running. That is the price of the simplicity.
- Forgotten objects stay until the end of the task.
- Shared objects can't be dropped, nor hold references.
- The commit order of transactions depends on timing.
