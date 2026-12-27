// trs/tests/errors.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

use trs::{compile, Mode};

const TYPES: &str = "struct N { v: i64, next: Option<&N> }\n#[shared(strict)] #[invariant(v >= 0)] struct S { v: i64 }\n";

/// Line (after the two of TYPES) and message of the error in this program.
fn error(program: &str) -> (usize, String) {
    let e = compile(&format!("{TYPES}{program}"), Mode::Normal).expect_err(program);
    (e.0.saturating_sub(2), e.2)
}

#[test]
fn mistakes_are_refused() {
    for (program, line, expected) in [
        ("fn main() { let n = &N { v: 1, next: None };\n n.next.v = 2; }", 2, "may be None"),
        ("fn main() { let n = &N { v: true, next: None }; }", 1, "expected i64, found bool"),
        ("fn main() { let n = &N { v: 1 }; }", 1, "missing field `next`"),
        ("fn main() { let n = &N { v: 1, next: None }; n.next = n; }", 1, "write Some(..)"),
        ("fn main() { let x = 1; x = 2; }", 1, "not `mut`"),
        ("fn main() { let s = &S { v: 1 }; print(s.v); }", 1, "use it in an #[atomic] function"),
        ("fn f<'a>(n: &'a N) {}\nfn main() {}", 1, "no generics or lifetimes"),
        ("fn f(n: &mut N) {}\nfn main() {}", 1, "every reference can modify"),
        ("fn f(n: N) {}\nfn main() {}", 1, "write `&N`"),
        ("fn f() -> i64 { if true { return 1; } }\nfn main() {}", 1, "expected i64, found ()"),
        ("struct T { s: &S }\nfn main() {}", 1, "no such field type"),
        ("struct T { v: i64 }\n#[invariant(v > 0)] struct U { v: i64 }\nfn main() {}", 2, "only shared structs"),
        ("fn main() { print(nothing); }", 1, "unknown name"),
        ("fn f() {}", 0, "no main"),
        ("fn main() { let x = 1 +; }", 1, ""),
    ] {
        let (l, message) = error(program);
        assert!(message.contains(expected), "{program}\n{message}");
        if line > 0 { assert_eq!(l, line, "{program}"); }
    }
}

/// What a transaction could not undo is refused, however deep the call.
#[test]
fn effects_are_refused_in_transactions() {
    for (body, expected) in [
        ("print(s.v);", "print"),
        ("n.v = 1;", "change"),
        ("drop(n);", "drop"),
        ("let m = &N { v: 1, next: None };", "create"),
        ("let t = &S { v: 1 };", "create a shared object"),
        ("spawn!(deep());", "spawn"),
        ("deep();", "prints, spawns or shares"),
        ("deeper(n);", "changes"),
    ] {
        let program = format!("fn deep() {{ deep2(); }} fn deep2() {{ print(1); }} fn deeper(n: &N) {{ deeper2(n); }} fn deeper2(n: &N) {{ n.v = 2; }}
            #[atomic] fn f(s: &S, n: &N) {{ {body} }} fn main() {{}}");
        let (_, message) = error(&program);
        assert!(message.contains(expected), "{body}\n{message}");
    }
    // Reading private objects, calling pure functions and other atomic functions is fine.
    compile(&format!("{TYPES}fn twice(n: &N) -> i64 {{ n.v * 2 }} #[atomic] fn g(s: &S) {{ s.v += 1; }}
        #[atomic] fn f(s: &S, n: &N) -> i64 {{ g(s); s.v += twice(n); s.v }}
        fn main() {{ let s = &S {{ v: 0 }}; print(f(s, &N {{ v: 1, next: None }}), attempt!(g(s))); }}"), Mode::Normal).unwrap();
}

#[test]
fn private_references_stay_in_their_task() {
    let (_, m) = error("fn f(n: &N) {}\nfn main() { let n = &N { v: 1, next: None }; spawn!(f(n)); }");
    assert!(m.contains("can't go to another task"), "{m}");
}

/// Checks left in the source, for code where the answer is known.
#[test]
fn checks_that_must_go_and_checks_that_must_stay() {
    for (code, sites, checked) in [
        ("fn main() { let n = &N { v: 1, next: None }; n.v = n.v + n.v; }", 3, 0),
        ("fn f(n: &N) -> i64 { n.v } fn main() { let n = &N { v: 1, next: None }; print(f(n)); }", 1, 0),
        // one caller can't vouch for its argument
        ("fn f(n: &N) -> i64 { n.v } fn main() { let n = &N { v: 1, next: None }; print(f(n)); drop(n); print(f(n)); }", 1, 1),
        // dropping one N says nothing good about the others
        ("fn main() { let n = &N { v: 1, next: None }; let m = &N { v: 1, next: None }; drop(m); n.v = 1; n.v = 2; }", 2, 1),
        // the drop is hidden in a function
        ("fn g(n: &N) { drop(n); } fn main() { let n = &N { v: 1, next: None }; let m = n; g(m); n.v = 1; }", 1, 1),
        // the function hands back a dead reference
        ("fn g(n: &N) -> &N { drop(n); n } fn main() { g(&N { v: 1, next: None }).v = 1; }", 1, 1),
        // ... or a live one
        ("fn g(n: &N) -> &N { n } fn main() { g(&N { v: 1, next: None }).v = 1; }", 1, 0),
        // the variable now names an object read from a field
        ("struct H { n: &N } fn main() { let mut n = &N { v: 1, next: None }; let h = &H { n: n }; drop(n); n = &N { v: 1, next: None }; n = h.n; n.v = 1; }", 2, 1),
        // the drop comes later in the loop
        ("fn main() { let n = &N { v: 1, next: None }; let mut i = 0; while i < 2 { n.v = 1; if i == 5 { drop(n); } i += 1; } }", 1, 1),
        // another type is dropped
        ("struct M { v: i64 } fn main() { let n = &N { v: 1, next: None }; drop(&M { v: 1 }); n.v = 1; }", 1, 0),
        // a second argument drops the first
        ("fn f(n: &N, x: i64) -> i64 { n.v + x } fn k(n: &N) -> i64 { drop(n); 1 } fn main() { let n = &N { v: 1, next: None }; print(f(n, k(n))); }", 1, 1),
    ] {
        let c = compile(&format!("{TYPES}{code}"), Mode::Normal).unwrap_or_else(|e| panic!("{code}\n{e:?}"));
        assert_eq!((c.sites, c.checked), (sites, checked), "{code}");
    }
}

/// Used to hang the compiler.
#[test]
fn a_loop_in_dead_code_compiles() {
    let program = format!("{TYPES}fn f(n: &N) -> &N {{ return n; while true {{ n.v = 1; }} n }} fn main() {{}}");
    compile(&program, Mode::Normal).unwrap();
}
