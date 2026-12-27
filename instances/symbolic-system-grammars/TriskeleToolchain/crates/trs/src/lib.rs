// trs/src/lib.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

//! Compiler of Transactional Rust: `.trs` source in, ordinary Rust source out.
//!
//! One pass per function does three things at once: it checks types and effects, follows which
//! objects are known to be alive, and writes the code. A field access on an object known to be
//! alive needs no generation check.
//!
//! An object is known alive once created or checked, until something of the same type may be
//! dropped. Facts about parameters, results and side effects of functions depend on one
//! another, so the program is compiled again until they no longer change. Facts about being
//! alive start at "yes" and can only be lost, effects start at "none" and can only grow: the
//! process ends, and what is left holds at every call.
use proc_macro2::Span;
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;
use syn::{spanned::Spanned, *};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Check only where needed.
    Normal,
    /// Same, and count accesses and checks while running.
    Count,
    /// Check every access.
    CheckAll,
    /// Check nothing. For measurements only: a stale reference reads garbage.
    CheckNone,
    /// Check everywhere, and panic where `Normal` would wrongly have skipped the check.
    Audit,
}

#[derive(Debug)]
pub struct Compiled {
    pub rust: String,
    /// Places in the source that access a field of a private object, and those that check.
    pub sites: usize,
    pub checked: usize,
}

/// Line, column, message.
#[derive(Debug, PartialEq)]
pub struct Diagnostic(pub usize, pub usize, pub String);

type Res<T> = std::result::Result<T, Diagnostic>;

fn err<T>(at: Span, msg: impl Into<String>) -> Res<T> {
    let s = at.start();
    Err(Diagnostic(s.line, s.column + 1, msg.into()))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ty {
    Int,
    Bool,
    Unit,
    /// Of an expression that never ends normally.
    Never,
    /// `&T`, T private.
    Ref(usize),
    /// `Option<&T>`; `None` alone has no T.
    Opt(Option<usize>),
    /// `&T`, T shared.
    Shared(usize),
}

struct Struct {
    name: String,
    fields: Vec<(String, Ty)>,
    /// Merge rule, for shared structs.
    rule: Option<&'static str>,
    invariants: Vec<Expr>,
}

struct Func<'a> {
    name: String,
    params: Vec<(String, Ty, bool)>,
    ret: Ty,
    atomic: bool,
    body: &'a Block,
}

/// What callers may assume about a function.
#[derive(Clone, PartialEq)]
struct Facts {
    /// Reference parameters alive at every call.
    alive: Vec<bool>,
    returns_alive: bool,
    drops: BTreeSet<usize>,
    /// Creates, changes or drops private objects.
    writes: bool,
    /// Prints, spawns, creates shared objects, or starts transactions.
    acts: bool,
}

/// Variables and temporary values known to refer to live objects, at some point of the code.
#[derive(Clone, PartialEq)]
struct State {
    alive: BTreeSet<usize>,
    unreachable: bool,
}

impl State {
    fn join(self, other: State) -> State {
        match (self.unreachable, other.unreachable) {
            (_, true) => self,
            (true, _) => other,
            _ => State { alive: self.alive.intersection(&other.alive).copied().collect(), unreachable: false },
        }
    }
}

#[derive(Clone)]
struct Var {
    id: usize,
    ty: Ty,
    mutable: bool,
}

/// A compiled expression. `id` names its value in `State::alive`.
struct Val {
    code: String,
    ty: Ty,
    id: usize,
}

struct Compiler<'a> {
    mode: Mode,
    structs: Vec<Struct>,
    funcs: Vec<Func<'a>>,
    facts: Vec<Facts>,
    next: Vec<Facts>,
    /// Type of each variable or temporary value of the current function.
    types: Vec<Ty>,
    scopes: Vec<HashMap<String, Var>>,
    state: State,
    current: usize,
    sites: usize,
    checked: usize,
}

pub fn compile(source: &str, mode: Mode) -> Res<Compiled> {
    let file = parse_file(source).or_else(|e| err(e.span(), e.to_string()))?;
    let (structs, funcs) = declarations(&file)?;
    let facts: Vec<_> = funcs
        .iter()
        .map(|f| Facts { alive: vec![true; f.params.len()], returns_alive: true, drops: BTreeSet::new(), writes: false, acts: false })
        .collect();
    let state = State { alive: BTreeSet::new(), unreachable: false };
    let mut c = Compiler { mode, structs, funcs, next: facts.clone(), facts, types: vec![], scopes: vec![], state, current: 0, sites: 0, checked: 0 };
    loop {
        (c.sites, c.checked) = (0, 0);
        let rust = c.program()?;
        if c.next == c.facts {
            return Ok(Compiled { rust, sites: c.sites, checked: c.checked });
        }
        c.facts = c.next.clone();
    }
}

fn declarations(file: &File) -> Res<(Vec<Struct>, Vec<Func<'_>>)> {
    let mut structs: Vec<Struct> = Vec::new();
    for item in &file.items {
        match item {
            Item::Struct(s) => {
                let name = s.ident.to_string();
                if structs.iter().any(|t| t.name == name) {
                    return err(s.ident.span(), format!("`{name}` is already defined"));
                }
                let (mut rule, mut invariants) = (None, Vec::new());
                for a in &s.attrs {
                    if a.path().is_ident("shared") {
                        let r: Ident = a.parse_args().or_else(|e| err(e.span(), "expected #[shared(strict)]"))?;
                        rule = Some(match r.to_string().as_str() {
                            "strict" => "Strict",
                            "exclusive" => "Exclusive",
                            "sum" => "Sum",
                            "max" => "Max",
                            "union" => "Union",
                            _ => return err(r.span(), "merge rules are strict, exclusive, sum, max, union"),
                        });
                    } else if a.path().is_ident("invariant") {
                        invariants.push(a.parse_args().or_else(|e| err(e.span(), e.to_string()))?);
                    } else if !a.path().is_ident("doc") {
                        return err(a.span(), "unknown attribute; structs have #[shared(..)] and #[invariant(..)]");
                    }
                }
                if rule.is_none() && !invariants.is_empty() {
                    return err(s.ident.span(), "only shared structs have invariants: they are checked when a transaction commits");
                }
                if !s.generics.params.is_empty() {
                    return err(s.generics.span(), "no generics or lifetimes in this version");
                }
                structs.push(Struct { name, fields: vec![], rule, invariants });
            }
            Item::Fn(_) => {}
            other => return err(other.span(), "only structs and functions in this version"),
        }
    }
    let (mut funcs, mut n) = (Vec::<Func>::new(), 0);
    for item in &file.items {
        match item {
            Item::Struct(s) => {
                let Fields::Named(fields) = &s.fields else { return err(s.span(), "fields must have names") };
                for f in &fields.named {
                    let ty = type_of(&f.ty, &structs)?;
                    if structs[n].rule.is_some() && !matches!(ty, Ty::Int | Ty::Bool) {
                        return err(f.ty.span(), "a shared struct holds only i64 and bool in this version");
                    }
                    if matches!(ty, Ty::Shared(_) | Ty::Unit) {
                        return err(f.ty.span(), "no such field type in this version");
                    }
                    structs[n].fields.push((f.ident.as_ref().expect("named").to_string(), ty));
                }
                n += 1;
            }
            Item::Fn(f) => {
                let name = f.sig.ident.to_string();
                if funcs.iter().any(|g| g.name == name) || ["print", "drop"].contains(&name.as_str()) {
                    return err(f.sig.ident.span(), format!("`{name}` is already defined"));
                }
                if !f.sig.generics.params.is_empty() {
                    return err(f.sig.generics.span(), "no generics or lifetimes in this version");
                }
                let mut atomic = false;
                for a in &f.attrs {
                    if a.path().is_ident("atomic") {
                        atomic = true;
                    } else if !a.path().is_ident("doc") {
                        return err(a.span(), "unknown attribute; functions have #[atomic]");
                    }
                }
                let mut params = Vec::new();
                for p in &f.sig.inputs {
                    let FnArg::Typed(p) = p else { return err(p.span(), "no methods in this version") };
                    let (name, mutable) = binding(&p.pat)?;
                    params.push((name, type_of(&p.ty, &structs)?, mutable));
                }
                let ret = match &f.sig.output {
                    ReturnType::Default => Ty::Unit,
                    ReturnType::Type(_, t) => type_of(t, &structs)?,
                };
                funcs.push(Func { name, params, ret, atomic, body: &f.block });
            }
            _ => {}
        }
    }
    match funcs.iter().find(|f| f.name == "main") {
        Some(m) if m.params.is_empty() && m.ret == Ty::Unit && !m.atomic => Ok((structs, funcs)),
        Some(_) => err(Span::call_site(), "main takes nothing, returns nothing and is not atomic"),
        None => err(Span::call_site(), "no main function"),
    }
}

fn binding(p: &Pat) -> Res<(String, bool)> {
    match p {
        Pat::Ident(i) if i.by_ref.is_none() && i.subpat.is_none() => Ok((i.ident.to_string(), i.mutability.is_some())),
        Pat::Wild(_) => Ok(("_".into(), false)),
        _ => err(p.span(), "expected a simple name"),
    }
}

fn type_of(t: &Type, structs: &[Struct]) -> Res<Ty> {
    let named = |t: &Type| match t {
        Type::Path(p) => p.path.get_ident().and_then(|i| structs.iter().position(|s| *i == s.name)),
        _ => None,
    };
    match t {
        Type::Path(p) if p.path.is_ident("i64") => return Ok(Ty::Int),
        Type::Path(p) if p.path.is_ident("bool") => return Ok(Ty::Bool),
        Type::Tuple(t) if t.elems.is_empty() => return Ok(Ty::Unit),
        Type::Reference(r) if r.lifetime.is_some() => return err(r.span(), "no lifetimes: `&T` may be kept anywhere"),
        Type::Reference(r) if r.mutability.is_some() => return err(r.span(), "write `&T`: every reference can modify its object"),
        Type::Reference(r) => {
            if let Some(s) = named(&r.elem) {
                return Ok(if structs[s].rule.is_some() { Ty::Shared(s) } else { Ty::Ref(s) });
            }
        }
        Type::Path(p) if p.path.segments.len() == 1 && p.path.segments[0].ident == "Option" => {
            if let PathArguments::AngleBracketed(a) = &p.path.segments[0].arguments {
                if let (1, Some(GenericArgument::Type(t))) = (a.args.len(), a.args.first()) {
                    if let Ty::Ref(s) = type_of(t, structs)? {
                        return Ok(Ty::Opt(Some(s)));
                    }
                }
            }
            return err(t.span(), "only `Option<&T>`, with T private, in this version");
        }
        _ => {}
    }
    match named(t) {
        Some(s) => err(t.span(), format!("objects are always behind a reference: write `&{}`", structs[s].name)),
        None => err(t.span(), "unknown type; there are i64, bool, &T and Option<&T>"),
    }
}

fn line(at: impl Spanned) -> usize {
    at.span().start().line
}

impl Compiler<'_> {
    fn show(&self, t: Ty) -> String {
        match t {
            Ty::Int => "i64".into(),
            Ty::Bool => "bool".into(),
            Ty::Unit => "()".into(),
            Ty::Never => "!".into(),
            Ty::Ref(s) | Ty::Shared(s) => format!("&{}", self.structs[s].name),
            Ty::Opt(Some(s)) => format!("Option<&{}>", self.structs[s].name),
            Ty::Opt(None) => "Option<_>".into(),
        }
    }
    fn rust_type(t: Ty) -> &'static str {
        match t {
            Ty::Int => "i64",
            Ty::Bool => "bool",
            Ty::Ref(_) | Ty::Opt(_) => "R",
            Ty::Shared(_) => "SharedRef",
            Ty::Unit | Ty::Never => "()",
        }
    }
    fn expect(&self, at: Span, want: Ty, got: Ty) -> Res<()> {
        let ok = want == got || got == Ty::Never || matches!((want, got), (Ty::Opt(_), Ty::Opt(None)) | (Ty::Opt(None), Ty::Opt(_)));
        if ok {
            return Ok(());
        }
        let hint = match (want, got) {
            (Ty::Opt(Some(a)), Ty::Ref(b)) if a == b => ": write Some(..)",
            _ => "",
        };
        err(at, format!("expected {}, found {}{hint}", self.show(want), self.show(got)))
    }

    fn new_id(&mut self, ty: Ty, alive: bool) -> usize {
        self.types.push(ty);
        let id = self.types.len() - 1;
        if alive {
            self.state.alive.insert(id);
        }
        id
    }
    fn is_alive(&self, id: usize) -> bool {
        self.state.unreachable || self.state.alive.contains(&id)
    }
    fn val(&mut self, code: impl Into<String>, ty: Ty) -> Val {
        Val { code: code.into(), ty, id: self.new_id(ty, false) }
    }
    fn alive_val(&mut self, code: impl Into<String>, ty: Ty, alive: bool) -> Val {
        Val { code: code.into(), ty, id: self.new_id(ty, alive) }
    }
    /// An object of these types may be gone: nothing is known any more about the others.
    fn forget(&mut self, drops: &BTreeSet<usize>) {
        let types = &self.types;
        self.state.alive.retain(|&id| !matches!(types[id], Ty::Ref(s) | Ty::Opt(Some(s)) if drops.contains(&s)));
    }
    fn lookup(&self, name: &str) -> Option<Var> {
        self.scopes.iter().rev().find_map(|s| s.get(name)).cloned()
    }
    fn declare(&mut self, name: String, ty: Ty, mutable: bool, alive: bool) -> usize {
        let id = self.new_id(ty, alive);
        self.scopes.last_mut().expect("scope").insert(name, Var { id, ty, mutable });
        id
    }
    fn atomic(&self) -> bool {
        self.funcs[self.current].atomic
    }
    fn writes(&mut self, at: Span, what: &str) -> Res<()> {
        self.next[self.current].writes = true;
        if self.atomic() {
            return err(at, format!("an atomic function can't {what} a private object: it could not be undone"));
        }
        Ok(())
    }
    fn acts(&mut self, at: Span, what: &str) -> Res<()> {
        self.next[self.current].acts = true;
        if self.atomic() {
            return err(at, format!("an atomic function can't {what}: it could not be undone"));
        }
        Ok(())
    }

    fn program(&mut self) -> Res<String> {
        let mut out = String::from("#![allow(warnings)]\nuse trs_rt::{self as rt_, Branch, Fault, Merge, NULL, R, Rt, SharedRef, Word};\n");
        for s in 0..self.structs.len() {
            for (n, inv) in std::mem::take(&mut self.structs[s].invariants).iter().enumerate() {
                self.scopes = vec![HashMap::new()];
                let mut body = String::new();
                for (k, (name, ty)) in self.structs[s].fields.clone().into_iter().enumerate() {
                    let id = self.declare(name, ty, false, false);
                    write!(body, "let v{id}: {} = Word::from(f[{k}] as u64); ", Self::rust_type(ty)).unwrap();
                }
                if !matches!(inv, Expr::Binary(_) | Expr::Unary(_) | Expr::Paren(_) | Expr::Path(_)) {
                    return err(inv.span(), "an invariant is a comparison of fields");
                }
                let v = self.pure(inv)?;
                self.expect(inv.span(), Ty::Bool, v.ty)?;
                writeln!(out, "fn inv_{s}_{n}(f: &[i64]) -> bool {{ {body}(|| -> Result<bool, Fault> {{ Ok({}) }})().unwrap_or(false) }}", v.code).unwrap();
                self.structs[s].invariants.push(inv.clone());
            }
        }
        for f in 0..self.funcs.len() {
            out += &self.function(f)?;
        }
        writeln!(out, "fn main() {{ rt_::main(|rt| f_main(rt), {}); }}", self.mode == Mode::Count).unwrap();
        Ok(out)
    }

    /// Expression made of names, literals and operators only.
    fn pure(&mut self, e: &Expr) -> Res<Val> {
        fn check(e: &Expr) -> Res<()> {
            match e {
                Expr::Binary(b) => check(&b.left).and(check(&b.right)),
                Expr::Unary(u) => check(&u.expr),
                Expr::Paren(p) => check(&p.expr),
                Expr::Path(_) | Expr::Lit(_) => Ok(()),
                _ => err(e.span(), "an invariant uses only fields, numbers and operators"),
            }
        }
        check(e)?;
        self.expr(e)
    }

    /// Private objects can only be read by this function.
    fn read_only(&self, f: usize) -> bool {
        self.funcs[f].atomic || !self.facts[f].writes && !self.facts[f].acts
    }

    fn function(&mut self, f: usize) -> Res<String> {
        self.current = f;
        self.types.clear();
        self.state = State { alive: BTreeSet::new(), unreachable: false };
        self.scopes = vec![HashMap::new()];
        let (body, ret, atomic) = (self.funcs[f].body, self.funcs[f].ret, self.funcs[f].atomic);
        let rt = if self.read_only(f) { "&Rt" } else { "&mut Rt" };
        let mut out = format!("pub fn f_{}(rt: {rt}", self.funcs[f].name);
        if atomic {
            out += ", b: &mut Branch";
        }
        for (k, (name, ty, mutable)) in self.funcs[f].params.clone().into_iter().enumerate() {
            let id = self.declare(name, ty, mutable, self.facts[f].alive[k]);
            write!(out, ", mut v{id}: {}", Self::rust_type(ty)).unwrap();
        }
        let v = self.block(body)?;
        let end = body.stmts.last().map_or(body.span(), |s| s.span());
        self.expect(end, ret, v.ty)?;
        self.returns(&v);
        writeln!(out, ") -> Result<{}, Fault> {{ Ok({}) }}", Self::rust_type(ret), v.code).unwrap();
        Ok(out)
    }

    fn returns(&mut self, v: &Val) {
        if !self.is_alive(v.id) {
            self.next[self.current].returns_alive = false;
        }
    }

    fn block(&mut self, b: &Block) -> Res<Val> {
        self.scopes.push(HashMap::new());
        let mut out = String::from("{ ");
        let (mut last, mut never) = (None, false);
        for (n, s) in b.stmts.iter().enumerate() {
            match s {
                Stmt::Local(l) => {
                    let (pat, want) = match &l.pat {
                        Pat::Type(t) => (&*t.pat, Some(type_of(&t.ty, &self.structs)?)),
                        p => (p, None),
                    };
                    let (name, mutable) = binding(pat)?;
                    let Some(init) = &l.init else { return err(l.span(), "give the variable a value") };
                    if let Some((_, e)) = &init.diverge {
                        return err(e.span(), "no `let .. else` in this version");
                    }
                    let v = self.expr(&init.expr)?;
                    if let Some(t) = want {
                        self.expect(init.expr.span(), t, v.ty)?;
                    }
                    let ty = want.unwrap_or(v.ty);
                    if ty == Ty::Opt(None) {
                        return err(l.span(), "give the type: `let x: Option<&T> = None`");
                    }
                    never |= v.ty == Ty::Never;
                    let alive = self.is_alive(v.id);
                    let id = self.declare(name, ty, mutable, alive);
                    write!(out, "let mut v{id}: {} = {}; ", Self::rust_type(ty), v.code).unwrap();
                }
                Stmt::Expr(e, semi) => {
                    let v = self.expr(e)?;
                    never |= v.ty == Ty::Never;
                    if semi.is_none() && n + 1 == b.stmts.len() {
                        out += &v.code;
                        last = Some(v);
                    } else {
                        if semi.is_none() {
                            self.expect(e.span(), Ty::Unit, v.ty)?;
                        }
                        write!(out, "{}; ", v.code).unwrap();
                    }
                }
                Stmt::Macro(m) => {
                    let v = self.macro_call(&m.mac)?;
                    if m.semi_token.is_none() && n + 1 == b.stmts.len() {
                        out += &v.code;
                        last = Some(v);
                    } else {
                        write!(out, "{}; ", v.code).unwrap();
                    }
                }
                Stmt::Item(i) => return err(i.span(), "no nested items in this version"),
            }
        }
        self.scopes.pop();
        out += " }";
        let (mut ty, alive) = last.map_or((Ty::Unit, false), |v| (v.ty, self.is_alive(v.id)));
        if never {
            ty = Ty::Never;
        }
        Ok(self.alive_val(out, ty, alive))
    }

    fn path(&self, e: &Expr) -> Option<(Var, String)> {
        match e {
            Expr::Path(p) => p.path.get_ident().and_then(|i| self.lookup(&i.to_string()).map(|v| (v, i.to_string()))),
            Expr::Paren(p) => self.path(&p.expr),
            _ => None,
        }
    }

    /// Object holding a field: a variable, so that checking it tells about the variable, or any
    /// other expression.
    fn place(&mut self, f: &ExprField) -> Res<(Val, usize, Ty)> {
        let base = match self.path(&f.base) {
            Some((v, _)) => Val { code: format!("v{}", v.id), ty: v.ty, id: v.id },
            None => self.expr(&f.base)?,
        };
        let Member::Named(name) = &f.member else { return err(f.member.span(), "fields have names") };
        let s = match base.ty {
            Ty::Ref(s) => s,
            Ty::Shared(s) if self.atomic() => s,
            Ty::Shared(s) => return err(f.span(), format!("`{}` is shared: use it in an #[atomic] function", self.structs[s].name)),
            Ty::Opt(_) => return err(f.base.span(), "may be None: use `if let Some(x) = ..`"),
            t => return err(f.base.span(), format!("{} has no fields", self.show(t))),
        };
        match self.structs[s].fields.iter().position(|(n, _)| name == n) {
            Some(k) => Ok((base, k, self.structs[s].fields[k].1)),
            None => err(name.span(), format!("`{}` has no field `{name}`", self.structs[s].name)),
        }
    }

    /// Records an access to a private object. Returns true if it must check, and the counter.
    fn access(&mut self, base: &Val) -> (bool, &'static str) {
        let alive = self.is_alive(base.id);
        let check = match self.mode {
            Mode::CheckAll => true,
            Mode::CheckNone => false,
            _ => !alive,
        };
        self.sites += 1;
        self.checked += check as usize;
        self.state.alive.insert(base.id);
        (check, match (self.mode, check) {
            (Mode::Count, true) => "rt.count(true); ",
            (Mode::Count, false) => "rt.count(false); ",
            _ => "",
        })
    }

    fn audit(&self) -> &'static str {
        if self.mode == Mode::Audit { "rt.audit(o); " } else { "" }
    }

    fn read(&mut self, base: &Val, k: usize, ty: Ty, line: usize) -> Val {
        let (t, o) = (Self::rust_type(ty), &base.code);
        if let Ty::Shared(_) = base.ty {
            return self.val(format!("rt_::load::<{t}>(b, {o}, {k})"), ty);
        }
        let (check, count) = self.access(base);
        let code = if check { format!("rt.get::<{t}>(o, {k}, {line})?") } else { format!("{}rt.get_live::<{t}>(o, {k})", self.audit()) };
        self.val(format!("{{ let o = {o}; {count}{code} }}"), ty)
    }

    /// `value` is Rust code that may use `o`, the object.
    fn write(&mut self, at: Span, base: &Val, k: usize, value: &str) -> Res<String> {
        let (line, o) = (at.start().line, &base.code);
        if let Ty::Shared(_) = base.ty {
            return Ok(format!("{{ let o = {o}; let w = {value}; rt_::store(b, o, {k}, w); }}"));
        }
        self.writes(at, "change")?;
        let (check, count) = self.access(base);
        let code = if check { format!("rt.set(o, {k}, w, {line})?") } else { format!("{}rt.set_live(o, {k}, w)", self.audit()) };
        Ok(format!("{{ let o = {o}; let w = {value}; {count}{code}; }}"))
    }

    fn expr(&mut self, e: &Expr) -> Res<Val> {
        match e {
            Expr::Paren(p) => self.expr(&p.expr),
            Expr::Block(b) if b.label.is_none() => self.block(&b.block),
            Expr::Lit(l) => match &l.lit {
                Lit::Int(i) => match i.base10_parse::<i64>() {
                    Ok(v) => Ok(self.val(format!("{v}i64"), Ty::Int)),
                    Err(e) => err(i.span(), e.to_string()),
                },
                Lit::Bool(b) => Ok(self.val(b.value.to_string(), Ty::Bool)),
                l => err(l.span(), "values are i64 and bool; text only in print(..)"),
            },
            Expr::Path(p) if p.path.is_ident("None") => Ok(self.alive_val("NULL", Ty::Opt(None), true)),
            Expr::Path(p) => match self.path(e) {
                Some((v, _)) => {
                    let alive = self.is_alive(v.id);
                    Ok(self.alive_val(format!("v{}", v.id), v.ty, alive))
                }
                None => err(p.span(), "unknown name"),
            },
            Expr::Field(f) => {
                let (base, k, ty) = self.place(f)?;
                Ok(self.read(&base, k, ty, line(&f.member)))
            }
            Expr::Reference(r) => match &*r.expr {
                Expr::Struct(s) if r.mutability.is_none() => self.create(s),
                _ => err(r.span(), "`&` is only used to create an object: `&T { .. }`"),
            },
            Expr::Struct(s) => err(s.span(), "objects are always behind a reference: write `&T { .. }`"),
            Expr::Unary(u) => {
                let v = self.expr(&u.expr)?;
                match u.op {
                    UnOp::Not(_) => {
                        self.expect(u.expr.span(), Ty::Bool, v.ty)?;
                        Ok(self.val(format!("(!{})", v.code), Ty::Bool))
                    }
                    UnOp::Neg(_) => {
                        self.expect(u.expr.span(), Ty::Int, v.ty)?;
                        Ok(self.val(format!("rt_::sub(0, {}, {})?", v.code, line(u)), Ty::Int))
                    }
                    _ => err(u.span(), "references are followed by themselves: write `x.field`"),
                }
            }
            Expr::Binary(b) => self.binary(b),
            Expr::Assign(a) => {
                let v = self.expr(&a.right)?;
                self.assign(&a.left, v, a.right.span())
            }
            Expr::If(i) => {
                let before = self.scopes.len();
                self.scopes.push(HashMap::new());
                let cond = self.condition(&i.cond)?;
                // What the condition reveals when true is lost in `else`, except its checks.
                let otherwise = self.state.clone();
                let then = self.block(&i.then_branch)?;
                let then_alive = self.is_alive(then.id);
                self.scopes.truncate(before);
                let after = std::mem::replace(&mut self.state, otherwise);
                let (els, at) = match &i.else_branch {
                    Some((_, e)) => (self.expr(e)?, e.span()),
                    None => (self.val("{}", Ty::Unit), i.span()),
                };
                let both = then_alive && self.is_alive(els.id);
                self.expect(at, then.ty, if then.ty == Ty::Never { Ty::Never } else { els.ty })?;
                let ty = match (then.ty, els.ty) {
                    (Ty::Never, t) | (Ty::Opt(None), t) => t,
                    (t, _) => t,
                };
                self.state = std::mem::replace(&mut self.state, after.clone()).join(after);
                Ok(self.alive_val(format!("{cond} {} else {{ {} }}", then.code, els.code), ty, both))
            }
            Expr::While(w) if w.label.is_none() => {
                // The state at the top must hold on entry and after each turn.
                let counters = (self.sites, self.checked);
                loop {
                    let top = self.state.clone();
                    (self.sites, self.checked) = counters;
                    let before = self.scopes.len();
                    self.scopes.push(HashMap::new());
                    let cond = self.condition(&w.cond)?;
                    let exit = self.state.clone();
                    let body = self.block(&w.body)?;
                    self.expect(w.body.span(), Ty::Unit, body.ty)?;
                    self.scopes.truncate(before);
                    let again = top.clone().join(self.state.clone());
                    // Ids created inside the loop mean nothing outside.
                    if again == top {
                        self.state = exit;
                        return Ok(self.val(format!("{}{{ {}; }}", cond.replacen("if", "while", 1), body.code), Ty::Unit));
                    }
                    self.state = again;
                }
            }
            Expr::Return(r) => {
                let v = match &r.expr {
                    Some(e) => self.expr(e)?,
                    None => self.val("()", Ty::Unit),
                };
                self.expect(r.span(), self.funcs[self.current].ret, v.ty)?;
                self.returns(&v);
                self.state.unreachable = true;
                Ok(self.val(format!("return Ok({})", v.code), Ty::Never))
            }
            Expr::Call(c) => self.call(c),
            Expr::Macro(m) => self.macro_call(&m.mac),
            e => err(e.span(), "not in this version of the language"),
        }
    }

    /// `if cond`, or `if let Some(x) = value`, whose variable goes to the current scope.
    fn condition(&mut self, e: &Expr) -> Res<String> {
        let Expr::Let(l) = e else {
            let v = self.expr(e)?;
            self.expect(e.span(), Ty::Bool, v.ty)?;
            return Ok(format!("if {{ {} }}", v.code));
        };
        let inner = match &*l.pat {
            Pat::TupleStruct(t) if t.path.is_ident("Some") && t.elems.len() == 1 => &t.elems[0],
            p => return err(p.span(), "only `Some(x)` here"),
        };
        let (name, mutable) = binding(inner)?;
        let v = self.expr(&l.expr)?;
        let Ty::Opt(s) = v.ty else { return err(l.expr.span(), format!("expected an Option, found {}", self.show(v.ty))) };
        let Some(s) = s else { return err(l.expr.span(), "always None") };
        let alive = self.is_alive(v.id);
        let id = self.declare(name, Ty::Ref(s), mutable, alive);
        Ok(format!("if let Some(mut v{id}) = Some({}).filter(|r| *r != NULL) ", v.code))
    }

    fn binary(&mut self, b: &ExprBinary) -> Res<Val> {
        use BinOp::*;
        let line = line(b);
        let (name, compound) = match b.op {
            Add(_) => ("add", false),
            Sub(_) => ("sub", false),
            Mul(_) => ("mul", false),
            Div(_) => ("div", false),
            Rem(_) => ("rem", false),
            AddAssign(_) => ("add", true),
            SubAssign(_) => ("sub", true),
            MulAssign(_) => ("mul", true),
            DivAssign(_) => ("div", true),
            RemAssign(_) => ("rem", true),
            _ => ("", false),
        };
        if compound {
            let v = self.expr(&b.right)?;
            self.expect(b.right.span(), Ty::Int, v.ty)?;
            if let Expr::Field(f) = &*b.left {
                let (base, k, ty) = self.place(f)?;
                self.expect(b.left.span(), Ty::Int, ty)?;
                let object = Val { code: "o".into(), ..base };
                let old = self.read(&object, k, ty, line);
                let new = format!("rt_::{name}({}, r, {line})?", old.code);
                let w = self.write(b.span(), &object, k, &new)?;
                return Ok(self.val(format!("{{ let r = {}; let o = {}; {w} }}", v.code, base.code), Ty::Unit));
            }
            let Some((var, n)) = self.path(&b.left) else { return err(b.left.span(), "expected a variable or a field") };
            self.expect(b.left.span(), Ty::Int, var.ty)?;
            if !var.mutable {
                return err(b.left.span(), format!("`{n}` is not `mut`"));
            }
            return Ok(self.val(format!("{{ let r = {}; v{id} = rt_::{name}(v{id}, r, {line})?; }}", v.code, id = var.id), Ty::Unit));
        }
        let l = self.expr(&b.left)?;
        if let And(_) | Or(_) = b.op {
            self.expect(b.left.span(), Ty::Bool, l.ty)?;
            let skipped = self.state.clone();
            let r = self.expr(&b.right)?;
            self.expect(b.right.span(), Ty::Bool, r.ty)?;
            self.state = self.state.clone().join(skipped);
            let op = if let And(_) = b.op { "&&" } else { "||" };
            return Ok(self.val(format!("({{ {} }} {op} {{ {} }})", l.code, r.code), Ty::Bool));
        }
        let r = self.expr(&b.right)?;
        if !name.is_empty() {
            self.expect(b.left.span(), Ty::Int, l.ty)?;
            self.expect(b.right.span(), Ty::Int, r.ty)?;
            return Ok(self.val(format!("rt_::{name}({}, {}, {line})?", l.code, r.code), Ty::Int));
        }
        let op = match b.op {
            Eq(_) | Ne(_) => {
                if l.ty == Ty::Unit {
                    return err(b.left.span(), "nothing to compare");
                }
                self.expect(b.right.span(), l.ty, r.ty)?;
                if let Eq(_) = b.op { "==" } else { "!=" }
            }
            Lt(_) | Le(_) | Gt(_) | Ge(_) => {
                self.expect(b.left.span(), Ty::Int, l.ty)?;
                self.expect(b.right.span(), Ty::Int, r.ty)?;
                match b.op { Lt(_) => "<", Le(_) => "<=", Gt(_) => ">", _ => ">=" }
            }
            _ => return err(b.span(), "no such operator in this version"),
        };
        Ok(self.val(format!("({{ {} }} {op} {{ {} }})", l.code, r.code), Ty::Bool))
    }

    fn assign(&mut self, left: &Expr, v: Val, at: Span) -> Res<Val> {
        if let Expr::Field(f) = left {
            let (base, k, ty) = self.place(f)?;
            self.expect(at, ty, v.ty)?;
            // The value is computed first, as in Rust.
            let object = Val { code: "p".into(), ..base };
            let w = self.write(f.span(), &object, k, "r")?;
            return Ok(self.val(format!("{{ let r: {} = {}; let p = {}; {w} }}", Self::rust_type(ty), v.code, base.code), Ty::Unit));
        }
        let Some((var, name)) = self.path(left) else { return err(left.span(), "expected a variable or a field") };
        if !var.mutable {
            return err(left.span(), format!("`{name}` is not `mut`"));
        }
        self.expect(at, var.ty, v.ty)?;
        if self.is_alive(v.id) {
            self.state.alive.insert(var.id);
        } else {
            self.state.alive.remove(&var.id);
        }
        Ok(self.val(format!("{{ v{} = {}; }}", var.id, v.code), Ty::Unit))
    }

    fn create(&mut self, e: &ExprStruct) -> Res<Val> {
        let Some(s) = e.path.get_ident().and_then(|i| self.structs.iter().position(|s| *i == s.name)) else {
            return err(e.path.span(), "unknown struct");
        };
        let shared = self.structs[s].rule;
        match shared {
            Some(_) => self.acts(e.span(), "create a shared object")?,
            None => self.writes(e.span(), "create")?,
        }
        let mut code = String::from("{ ");
        let mut names = vec![String::new(); self.structs[s].fields.len()];
        if let Some(r) = &e.rest {
            return err(r.span(), "give every field");
        }
        for f in &e.fields {
            let Member::Named(name) = &f.member else { return err(f.span(), "fields have names") };
            let Some(k) = self.structs[s].fields.iter().position(|(n, _)| name == n) else {
                return err(name.span(), format!("`{}` has no field `{name}`", self.structs[s].name));
            };
            if !names[k].is_empty() {
                return err(name.span(), format!("`{name}` given twice"));
            }
            let (v, ty) = (self.expr(&f.expr)?, self.structs[s].fields[k].1);
            self.expect(f.expr.span(), ty, v.ty)?;
            write!(code, "let a{k}: {} = {}; ", Self::rust_type(ty), v.code).unwrap();
            names[k] = format!("a{k}.to(){}", if shared.is_some() { " as i64" } else { "" });
        }
        if let Some(k) = names.iter().position(String::is_empty) {
            return err(e.span(), format!("missing field `{}`", self.structs[s].fields[k].0));
        }
        let (fields, line) = (names.join(", "), line(e));
        Ok(match shared {
            Some(rule) => {
                let checks: Vec<_> = (0..self.structs[s].invariants.len())
                    .map(|n| format!("({:?}, inv_{s}_{n} as fn(&[i64]) -> bool)", format!("{} #{}", self.structs[s].name, n + 1)))
                    .collect();
                self.val(format!("{code}rt.share(Merge::{rule}, [{fields}], &[{}], {line})? }}", checks.join(", ")), Ty::Shared(s))
            }
            None => self.alive_val(format!("{code}rt.alloc([{fields}], {line})? }}"), Ty::Ref(s), true),
        })
    }

    fn call(&mut self, c: &ExprCall) -> Res<Val> {
        let name = match &*c.func {
            Expr::Path(p) if p.path.get_ident().is_some() => p.path.get_ident().expect("one name").to_string(),
            f => return err(f.span(), "expected the name of a function"),
        };
        match (name.as_str(), c.args.len()) {
            ("Some", 1) => {
                let v = self.expr(&c.args[0])?;
                let Ty::Ref(s) = v.ty else { return err(c.args[0].span(), format!("expected a private reference, found {}", self.show(v.ty))) };
                let alive = self.is_alive(v.id);
                return Ok(self.alive_val(v.code, Ty::Opt(Some(s)), alive));
            }
            ("drop", 1) => {
                let v = self.expr(&c.args[0])?;
                let Ty::Ref(s) = v.ty else { return err(c.args[0].span(), format!("expected a private reference, found {}", self.show(v.ty))) };
                self.writes(c.span(), "drop")?;
                self.next[self.current].drops.insert(s);
                self.forget(&BTreeSet::from([s]));
                return Ok(self.val(format!("{{ let o = {}; rt.drop(o, {})?; }}", v.code, line(c)), Ty::Unit));
            }
            ("print", _) => {
                self.acts(c.span(), "print")?;
                let (mut code, mut format) = (String::from("{ "), Vec::new());
                let mut names = Vec::new();
                for (n, a) in c.args.iter().enumerate() {
                    if let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = a {
                        write!(code, "let a{n} = {:?}; ", s.value()).unwrap();
                    } else {
                        let v = self.expr(a)?;
                        if !matches!(v.ty, Ty::Int | Ty::Bool) {
                            return err(a.span(), format!("can't print {}", self.show(v.ty)));
                        }
                        write!(code, "let a{n} = {}; ", v.code).unwrap();
                    }
                    format.push("{}");
                    names.push(format!(", a{n}"));
                }
                return Ok(self.val(format!("{code}println!(\"{}\"{}); }}", format.join(" "), names.concat()), Ty::Unit));
            }
            _ => {}
        }
        let Some(f) = self.funcs.iter().position(|f| f.name == name) else { return err(c.func.span(), format!("unknown function `{name}`")) };
        let (code, names) = self.arguments(f, c)?;
        let facts = self.facts[f].clone();
        let line = line(c);
        let call = if self.funcs[f].atomic {
            if self.atomic() {
                format!("f_{name}(rt, b{names})?")
            } else {
                self.next[self.current].acts = true;
                format!("rt.atomic({line}, |rt, b| f_{name}(rt, b{names}))?")
            }
        } else {
            if facts.writes {
                self.writes(c.span(), "call a function that changes")?;
            }
            if facts.acts {
                self.acts(c.span(), "call a function that prints, spawns or shares")?;
            }
            format!("f_{name}(rt{names})?")
        };
        self.next[self.current].drops.extend(&facts.drops);
        self.forget(&facts.drops);
        Ok(self.alive_val(format!("{{ {code}{call} }}"), self.funcs[f].ret, facts.returns_alive))
    }

    /// Computes arguments into `a0`, `a1`.., and tells the function what is known about them.
    fn arguments(&mut self, f: usize, c: &ExprCall) -> Res<(String, String)> {
        let params: Vec<Ty> = self.funcs[f].params.iter().map(|p| p.1).collect();
        if params.len() != c.args.len() {
            return err(c.span(), format!("`{}` takes {} arguments, not {}", self.funcs[f].name, params.len(), c.args.len()));
        }
        let (mut code, mut names, mut ids) = (String::new(), String::new(), Vec::new());
        for (n, (a, ty)) in c.args.iter().zip(params).enumerate() {
            let v = self.expr(a)?;
            self.expect(a.span(), ty, v.ty)?;
            write!(code, "let a{n}: {} = {}; ", Self::rust_type(ty), v.code).unwrap();
            write!(names, ", a{n}").unwrap();
            ids.push(v.id);
        }
        // Only now: computing one argument may have dropped the object of another.
        for (n, id) in ids.into_iter().enumerate() {
            if !self.is_alive(id) {
                self.next[f].alive[n] = false;
            }
        }
        Ok((code, names))
    }

    fn macro_call(&mut self, m: &Macro) -> Res<Val> {
        let calls = |m: &Macro| {
            m.parse_body_with(punctuated::Punctuated::<ExprCall, Token![,]>::parse_terminated)
                .or_else(|e| err(e.span(), "expected function calls"))
        };
        if m.path.is_ident("attempt") {
            let calls = calls(m)?;
            let target = calls.first().and_then(|c| self.path_name(&c.func)).and_then(|n| self.funcs.iter().position(|f| f.name == n));
            match (calls.len(), target) {
                (1, Some(f)) if self.funcs[f].atomic && !self.atomic() => {
                    let v = self.call(&calls[0])?;
                    let inner = &v.code[..v.code.len() - " }".len()];
                    let inner = inner.strip_suffix('?').expect("a call ends with ?");
                    Ok(self.val(format!("rt_::attempt({inner} }})?"), Ty::Bool))
                }
                _ => err(m.span(), "attempt!(f(..)) takes one call to an atomic function, outside a transaction"),
            }
        } else if m.path.is_ident("spawn") {
            self.acts(m.span(), "spawn")?;
            let (mut lets, mut tasks) = (String::new(), Vec::new());
            for (n, c) in calls(m)?.iter().enumerate() {
                let Some(f) = self.path_name(&c.func).and_then(|n| self.funcs.iter().position(|f| f.name == n)) else {
                    return err(c.func.span(), "unknown function");
                };
                if let Some(p) = self.funcs[f].params.iter().position(|p| matches!(p.1, Ty::Ref(_) | Ty::Opt(_))) {
                    return err(c.args.get(p).map_or(c.span(), |a| a.span()), "a private reference can't go to another task: make the struct #[shared(..)]");
                }
                let (code, names) = self.arguments(f, c)?;
                let args = names.trim_start_matches(", ");
                write!(lets, "let t{n} = {{ {code}({args}{}) }}; ", if args.is_empty() { "" } else { "," }).unwrap();
                let list: String = (0..c.args.len()).map(|k| format!(", t{n}.{k}")).collect();
                let name = &self.funcs[f].name;
                tasks.push(if self.funcs[f].atomic {
                    format!("&|rt: &mut Rt| rt.atomic({}, |rt, b| f_{name}(rt, b{list})).map(|_| ())", line(c))
                } else {
                    format!("&|rt: &mut Rt| f_{name}(rt{list}).map(|_| ())")
                });
            }
            Ok(self.val(format!("{{ {lets}rt.spawn(&[{}]) }}", tasks.join(", ")), Ty::Int))
        } else {
            err(m.span(), "unknown macro; there are attempt! and spawn!")
        }
    }

    fn path_name(&self, e: &Expr) -> Option<String> {
        match e {
            Expr::Path(p) => p.path.get_ident().map(|i| i.to_string()),
            _ => None,
        }
    }
}
