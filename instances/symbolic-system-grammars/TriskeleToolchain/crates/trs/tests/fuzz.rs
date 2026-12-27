// trs/tests/fuzz.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Random programs that keep, copy and drop references everywhere. They are compiled in audit
//! mode, which panics if the compiler removed a check on an object that is in fact gone.
use std::{fmt::Write, fs, path::Path, process::Command};
use trs::{compile, Mode};

const PROGRAMS: usize = 400;

struct Gen {
    x: u64,
    names: Vec<(String, char)>, // variables in scope: a: &A, b: &B, o: Option<&A>
    count: usize,
    depth: usize,
}

impl Gen {
    fn rnd(&mut self, n: usize) -> usize {
        self.x ^= self.x << 13; self.x ^= self.x >> 7; self.x ^= self.x << 17;
        (self.x >> 20) as usize % n
    }
    fn var(&mut self, kind: char) -> String {
        let all: Vec<_> = self.names.iter().filter(|v| v.1 == kind).map(|v| v.0.clone()).collect();
        all[self.rnd(all.len())].clone()
    }
    fn value(&mut self, kind: char) -> String {
        match (kind, self.rnd(9)) {
            ('a', 0) => format!("&A {{ v: {}, next: {}, b: {} }}", self.rnd(9), self.value('o'), self.var('b')),
            ('a', 1 | 4) => format!("f{}(d - 1, {}, {}, {})", self.rnd(3), self.value('a'), self.value('b'), self.value('o')),
            ('a', 2) => { let (c, x, y) = (self.number(), self.var('a'), self.var('a')); format!("if {c} % 2 == 0 {{ {x} }} else {{ {y} }}") }
            ('b', 0) => format!("&B {{ v: 1, a: {} }}", self.var('a')),
            ('b', 1..=3) => format!("{}.b", self.var('a')),
            ('a', 3) => format!("{}.a", self.var('b')),
            ('o', 0) => "None".into(),
            ('o', 1..=3) => format!("{}.next", self.var('a')),
            ('o', 4..=5) => format!("Some({})", self.var('a')),
            _ => self.var(kind),
        }
    }
    fn number(&mut self) -> String {
        match self.rnd(4) { 0 => format!("{}", self.rnd(9)), 1 => format!("{}.v", self.var('b')), 2 => "d".into(), _ => format!("{}.v", self.var('a')) }
    }
    fn block(&mut self) -> String {
        let (scope, mut s) = (self.names.len(), String::new());
        self.depth += 1;
        for _ in 0..1 + self.rnd(5) {
            self.count += 1;
            let n = self.count;
            match self.rnd(if self.depth > 3 { 9 } else { 14 }) {
                0..=1 => { let k = ['a', 'b', 'o'][self.rnd(3)]; let v = self.value(k); let t = match k { 'a' => "&A", 'b' => "&B", _ => "Option<&A>" };
                    write!(s, "let mut x{n}: {t} = {v}; ").unwrap(); self.names.push((format!("x{n}"), k));
                    if k == 'a' && self.rnd(2) == 0 { write!(s, "x{n}.v = 1; ").unwrap(); } }
                2 => { let k = ['a', 'b', 'o'][self.rnd(3)]; let (l, r) = (self.var(k), self.value(k)); write!(s, "{l} = {r}; ").unwrap();
                    if k != 'o' && self.rnd(2) == 0 { write!(s, "{l}.v = 1; ").unwrap(); } }
                3 => { let (r, l) = (self.value('o'), self.var('a')); write!(s, "{l}.next = {r}; ").unwrap(); }
                4 => { let (l, r) = (self.var('a'), self.number()); write!(s, "{l}.v = {r} % 100; ").unwrap(); }
                5 => { let (l, r) = (self.var('b'), self.value('a')); write!(s, "{l}.a = {r}; ").unwrap(); }
                6 => { let l = self.var('b'); write!(s, "{l}.v += 1; ").unwrap(); }
                7 if self.rnd(3) == 0 => { let k = ['a', 'a', 'b'][self.rnd(3)]; write!(s, "drop({}); ", self.var(k)).unwrap(); }
                7..=8 => { let (l, r) = (self.var('a'), self.value('b')); write!(s, "{l}.b = {r}; ").unwrap(); }
                9..=10 => { let (c, t, e) = (self.number(), self.block(), self.block()); write!(s, "if {c} > 3 {{ {t}}} else {{ {e}}} ").unwrap(); }
                11..=12 => { let v = match self.value('o') { v if v == "None" => "o".into(), v => v }; self.names.push((format!("x{n}"), 'a')); let b = self.block(); self.names.pop();
                    write!(s, "if let Some(mut x{n}) = {v} {{ {b}}} ").unwrap(); }
                _ => { let b = self.block(); write!(s, "let mut i{n} = 0; while i{n} < 3 {{ i{n} += 1; {b}}} ").unwrap(); }
            }
        }
        if self.depth > 1 && self.rnd(12) == 0 { write!(s, "return {}; ", self.var('a')).unwrap(); }
        self.depth -= 1;
        self.names.truncate(scope);
        s
    }
    fn program(&mut self) -> String {
        let mut p = String::from("struct A { v: i64, next: Option<&A>, b: &B } struct B { v: i64, a: &A }\n");
        for f in 0..3 {
            self.names = vec![("a".into(), 'a'), ("b".into(), 'b'), ("o".into(), 'o')];
            self.depth = 0;
            let (body, mut end) = (self.block(), self.var('a'));
            if self.rnd(4) == 0 { end = format!("drop({end}); {end}"); } // hand back a dead reference
            writeln!(p, "fn f{f}(d: i64, mut a: &A, mut b: &B, mut o: Option<&A>) -> &A {{ if d <= 0 {{ return a; }} {body} {end} }}").unwrap();
        }
        p
    }
}

#[test]
fn no_check_is_wrongly_removed() {
    let mut g = Gen { x: 0x9E3779B97F4A7C15, names: vec![], count: 0, depth: 0 };
    let (mut rust, mut calls) = (String::new(), String::new());
    for n in 0..PROGRAMS {
        // A and B refer to each other, so the harness builds the first pair itself.
        let source = g.program() + "fn main() {}";
        let c = compile(&source, Mode::Audit).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
        write!(rust, "mod p{n} {{ {} }}\n", c.rust).unwrap();
        for f in 0..3 { write!(calls, "run({n}, |rt, a, b| p{n}::f_f{f}(rt, 3, a, b, a)); ").unwrap(); }
    }
    write!(rust, "use trs_rt::*;
        fn run(n: usize, f: fn(&mut Rt, R, R) -> Result<R, Fault>) {{
            let store = memvirt::transaction::Store::new(Shared::new());
            let mut rt = Rt::new(&store);
            let a = rt.alloc([5, 0, 0], 0).unwrap();
            let b = rt.alloc([1, a.to()], 0).unwrap();
            rt.set(a, 2, b, 0).unwrap();
            let end = f(&mut rt, a, b);
            println!(\"{{n}} {{}} {{}}\", rt.accesses.get(), matches!(end, Err(Fault(Kind::Stale, _))));
        }}
        fn main() {{ {calls} }}").unwrap();

    let home = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = home.join("target").join("trs").join("fuzz");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("src").join("main.rs"), rust).unwrap();
    fs::write(dir.join("Cargo.toml"), format!("[package]\nname = \"fuzz\"\nversion = \"0.0.0\"\nedition = \"2021\"\n[dependencies]\ntrs-rt = {{ path = '{}' }}\nmemvirt = {{ path = '{}' }}\n[workspace]\n",
        home.join("rt").display(), home.join("..").join("memvirt").display())).unwrap();
    let out = Command::new(env!("CARGO")).args(["run", "-q", "--offline", "--manifest-path"]).arg(dir.join("Cargo.toml")).env_remove("CARGO_TARGET_DIR").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "program {}\n{}", text.lines().last().unwrap_or("0"), String::from_utf8_lossy(&out.stderr).chars().take(3000).collect::<String>());
    let (mut proved, mut stale, mut runs) = (0u64, 0, 0);
    for l in text.lines() {
        let w: Vec<_> = l.split(' ').collect();
        proved += w[1].parse::<u64>().unwrap();
        stale += (w[2] == "true") as u32;
        runs += 1;
    }
    println!("{runs} runs, {proved} accesses without a check, {stale} runs stopped on a stale reference");
    assert_eq!(runs, PROGRAMS * 3);
    assert!(proved > 10_000 && stale > 200, "weak test: {proved} {stale}");
}
