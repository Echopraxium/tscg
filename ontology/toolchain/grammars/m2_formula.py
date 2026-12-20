#!/usr/bin/env python3
"""
m2_formula.py — parser, typing and normal form of the M2 structural formulas.

Author : Echopraxium with the collaboration of Claude AI
Version: 0.1.0 (2026-12-20)
Home   : ontology/toolchain/grammars/m2_formula.py

The grammar is M2_formula_notation.ebnf, next to this file: it is the single
source. This module follows it production by production (formula, sum, product,
factor), with the same names.

NO TOKEN IS WRITTEN HERE. The alphabet (generators per grammar, constants, derived
elements) and the marks table of ** are read from the M3 files of the same tree
(load_alphabet), so the lot Gs-3 (new Choice notation) changes the input of this
parser, not its code.

    python m2_formula.py "A × St × It | R + O | _<"
    python m2_formula.py --alphabet
"""

from __future__ import annotations

import json
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

HERE = Path(__file__).resolve().parent
ONTOLOGY_DIR = HERE.parent.parent          # ontology/toolchain/grammars -> ontology

OPERATORS = ("**", "×", "+", "|", "(", ")")
GT, GM, GS = "Gt", "Gm", "Gs"


# ── the alphabet, read from M3 ───────────────────────────────────────────────────
@dataclass
class Symbol:
    text: str
    kind: str                 # generator | constant | derived
    grammar: str              # Gt | Gm | Gs
    role: str = ""            # neutral_element, pseudo_absorbent, choice_option, choice_both, ...
    derivation: tuple = ()    # derived: the |-operands it stands for


@dataclass
class Alphabet:
    symbols: dict                                  # text -> Symbol
    marks: dict = field(default_factory=dict)      # (atom, value) -> reading
    bare: dict = field(default_factory=dict)       # atom -> bare reading (row « X : … »)

    def neutral(self, grammar: str) -> str | None:
        for s in self.symbols.values():
            if s.role == "neutral_element" and s.grammar == grammar:
                return s.text
        return None

    def absorbent(self) -> str | None:
        for s in self.symbols.values():
            if s.role == "pseudo_absorbent":
                return s.text
        return None

    def is_choice(self, text: str) -> bool:
        s = self.symbols.get(text)
        return bool(s) and s.role.startswith("choice_")

    @property
    def mark_values(self) -> set:
        return {v for (_, v) in self.marks}

    def mark_status(self, atom: str, value: str) -> str:
        """'ok', 'canonical' (written bare), 'invalid' or 'absent'."""
        if (atom, value) not in self.marks:
            return "absent"
        reading = self.marks[(atom, value)].strip().lower()
        if reading.startswith("invalid"):
            return "invalid"
        if "canonical form" in reading or "written bare" in reading:
            return "canonical"
        return "ok"


def _graph(path: Path) -> list:
    return json.loads(path.read_text(encoding="utf-8")).get("@graph", [])


def _types(node: dict) -> list:
    t = node.get("@type", [])
    return t if isinstance(t, list) else [t]


_MARK_ROW = re.compile(r"^\s*(?P<atom>[^\s*:]+)(?:\*\*(?P<value>\S+))?\s*:\s*(?P<reading>.*)$")


def load_alphabet(ontology_dir: Path = ONTOLOGY_DIR) -> Alphabet:
    """Read generators, constants, derived elements and the marks table from M3."""
    symbols: dict = {}

    def add(sym: Symbol):
        if sym.text in symbols and symbols[sym.text].kind != sym.kind:
            # one symbol, two declarations of different kinds: an M3 defect, never guessed
            raise ValueError(f"M3 declares {sym.text!r} twice: {symbols[sym.text].kind} and {sym.kind}")
        symbols.setdefault(sym.text, sym)

    for fname, grammar in (("M3_EagleEye.jsonld", GT), ("M3_SphinxEye.jsonld", GM),
                           ("M3_OdinsWisdom.jsonld", None)):
        for n in _graph(ontology_dir / fname):
            ts = n.get("m3:typeSymbol")
            if not ts:
                continue
            g = grammar or n.get("m3:grammar")
            if g not in (GT, GM, GS):
                raise ValueError(f"{fname}: {n.get('@id')} has m3:typeSymbol {ts!r} but no grammar")
            add(Symbol(ts, "generator", g, n.get("m3:role", "")))

    gf = {n.get("@id"): n for n in _graph(ontology_dir / "M3_GrammarFoundation.jsonld")}
    special = gf.get("m3:grammar_foundation:SpecialElements") or {}
    for v in special.values():
        if isinstance(v, dict) and v.get("m3:symbol"):
            add(Symbol(v["m3:symbol"], "constant", v.get("m3:grammar_foundation:grammar", ""),
                       v.get("m3:grammar_foundation:role", "")))

    for n in _graph(ontology_dir / "M3_OdinsWisdom.jsonld"):
        if "m3:odins_wisdom.DerivedGsElement" in _types(n) and n.get("m3:symbol"):
            der = n.get("m3:derivation") or {}
            ops = tuple(str(o).split()[0] for o in der.get("operands", []))
            if not ops:
                raise ValueError(f"M3_OdinsWisdom: derived {n['m3:symbol']!r} without m3:derivation operands")
            add(Symbol(n["m3:symbol"], "derived", n.get("m3:grammar", GS), n.get("m3:role", ""), ops))

    alpha = Alphabet(symbols)
    law = gf.get("m3:grammar_foundation:ExternalCompositionLaw") or {}
    for row in law.get("m3:grammar_foundation:marksTable", []) or []:
        m = _MARK_ROW.match(str(row))
        if not m:
            raise ValueError(f"marks table: unreadable row {row!r}")
        if m["value"]:
            alpha.marks[(m["atom"], m["value"])] = m["reading"]
        else:
            alpha.bare[m["atom"]] = m["reading"]
    for (atom, value) in alpha.marks:
        for t in (atom, value):
            if t not in symbols:
                raise ValueError(f"marks table names {t!r}, which M3 does not declare")
    return alpha


# ── tokens ───────────────────────────────────────────────────────────────────────
class FormulaError(ValueError):
    """The text does not parse (MF001)."""

    def __init__(self, msg: str, pos: int, text: str):
        super().__init__(f"{msg} at column {pos + 1}: …{text[pos:pos + 25]}")


def tokenize(text: str, alpha: Alphabet) -> list:
    """Longest match over the operators and the M3 symbols; a symbol must end on a
    word boundary (« Alignment » is not « A » followed by garbage)."""
    syms = sorted(alpha.symbols, key=len, reverse=True)
    out, i = [], 0
    while i < len(text):
        if text[i].isspace():
            i += 1
            continue
        for op in OPERATORS:
            if text.startswith(op, i):
                out.append((op, i))
                i += len(op)
                break
        else:
            for s in syms:
                end = i + len(s)
                if text.startswith(s, i) and not (end < len(text) and (text[end].isalnum() or text[end] in "_:")):
                    out.append((s, i))
                    i = end
                    break
            else:
                raise FormulaError("unknown token", i, text)
    return out


# ── syntax tree ──────────────────────────────────────────────────────────────────
@dataclass
class Factor:
    symbol: str | None = None
    mark: str | None = None
    group: "Formula | None" = None
    extra_marks: list = field(default_factory=list)     # stacking: A**v**w
    group_marks: list = field(default_factory=list)     # (…)**v: ** on a formula


@dataclass
class Product:
    factors: list


@dataclass
class Sum:
    terms: list


@dataclass
class Formula:
    operands: list


class _Parser:
    def __init__(self, text: str, alpha: Alphabet):
        self.text, self.alpha = text, alpha
        self.toks = tokenize(text, alpha)
        self.k = 0

    def peek(self):
        return self.toks[self.k][0] if self.k < len(self.toks) else None

    def pos(self):
        return self.toks[self.k][1] if self.k < len(self.toks) else len(self.text)

    def take(self, expected=None):
        tok = self.peek()
        if tok is None or (expected and tok != expected):
            raise FormulaError(f"expected {expected or 'a token'}", self.pos(), self.text)
        self.k += 1
        return tok

    # formula = sum , { "|" , sum } ;
    def formula(self) -> Formula:
        ops = [self.sum()]
        while self.peek() == "|":
            self.take("|")
            ops.append(self.sum())
        return Formula(ops)

    # sum = product , { "+" , product } ;
    def sum(self) -> Sum:
        terms = [self.product()]
        while self.peek() == "+":
            self.take("+")
            terms.append(self.product())
        return Sum(terms)

    # product = factor , { "×" , factor } ;
    def product(self) -> Product:
        fs = [self.factor()]
        while self.peek() == "×":
            self.take("×")
            fs.append(self.factor())
        return Product(fs)

    # factor = symbol , [ "**" , mark_value ] | "(" , formula , ")" ;
    def factor(self) -> Factor:
        tok = self.peek()
        if tok == "(":
            self.take("(")
            inner = self.formula()
            self.take(")")
            f = Factor(group=inner)
        elif tok in self.alpha.symbols:
            self.take()
            f = Factor(symbol=tok)
        else:
            raise FormulaError("expected a symbol or « ( »", self.pos(), self.text)
        while self.peek() == "**":
            self.take("**")
            value = self.peek()
            if value not in self.alpha.symbols:
                raise FormulaError("expected a mark value after **", self.pos(), self.text)
            self.take()
            if f.group is not None:
                f.group_marks.append(value)
            elif f.mark is None:
                f.mark = value
            else:
                f.extra_marks.append(value)
        return f


def parse(text: str, alpha: Alphabet) -> Formula:
    """Parse one formula; FormulaError (MF001) if it does not follow the grammar."""
    p = _Parser(text, alpha)
    if not p.toks:
        raise FormulaError("empty formula", 0, text)
    tree = p.formula()
    if p.peek() is not None:
        raise FormulaError("unexpected token", p.pos(), text)
    return tree


# ── rules on the tree ────────────────────────────────────────────────────────────
def _ftext(f: Factor) -> str:
    if f.group is not None:
        return "(…)"
    return f.symbol + (f"**{f.mark}" if f.mark else "")


def grammar_of(node, alpha: Alphabet) -> str:
    """Gt, Gm or Gs. × yields Gt, + yields Gm, | yields Gs; one operand passes its own."""
    if isinstance(node, Factor):
        if node.group is not None:
            return grammar_of(node.group, alpha)
        return alpha.symbols[node.symbol].grammar
    if isinstance(node, Product):
        return grammar_of(node.factors[0], alpha) if len(node.factors) == 1 else GT
    if isinstance(node, Sum):
        return grammar_of(node.terms[0], alpha) if len(node.terms) == 1 else GM
    return grammar_of(node.operands[0], alpha) if len(node.operands) == 1 else GS


def _walk(node):
    yield node
    kids = (node.operands if isinstance(node, Formula) else node.terms if isinstance(node, Sum)
            else node.factors if isinstance(node, Product) else [node.group] if node.group else [])
    for k in kids:
        yield from _walk(k)


def typing_errors(tree: Formula, alpha: Alphabet) -> list:
    """MF002: operands of a product of 2+ factors must be Gt, of a sum of 2+ terms Gm."""
    errs = []
    for node in _walk(tree):
        if isinstance(node, Product) and len(node.factors) > 1:
            bad = [_ftext(f) for f in node.factors if grammar_of(f, alpha) != GT]
            if bad:
                errs.append(f"× takes Gt operands only: {', '.join(bad)}")
        if isinstance(node, Sum) and len(node.terms) > 1:
            bad = []
            for t in node.terms:
                g = grammar_of(t, alpha)
                if g != GM:
                    bad.append(" × ".join(_ftext(f) for f in t.factors) + f" ({g})")
            if bad:
                errs.append(f"+ takes Gm operands only: {', '.join(bad)}")
    return errs


def mark_findings(tree: Formula, alpha: Alphabet) -> tuple:
    """(MF003 errors, MF004 warnings)."""
    errs, warns = [], []
    for node in _walk(tree):
        if not isinstance(node, Factor):
            continue
        if node.group_marks:
            errs.append("** marks one symbol, not a formula: (…)**" + ", ".join(node.group_marks))
        if node.extra_marks:
            errs.append(f"stacked marks on {_ftext(node)}: " + ", ".join(node.extra_marks))
        if node.mark is None:
            continue
        status = alpha.mark_status(node.symbol, node.mark)
        if status in ("absent", "invalid"):
            errs.append(f"{node.symbol}**{node.mark}: {status} in the marks table")
        elif status == "canonical":
            warns.append(f"{node.symbol}**{node.mark}: write it bare, {node.symbol}")
    return errs, warns


def has_choice(tree: Formula, alpha: Alphabet) -> bool:
    """A Choice element (option, both, neither) used as a symbol, not as a mark value."""
    return any(isinstance(n, Factor) and n.symbol and alpha.is_choice(n.symbol) for n in _walk(tree))


# ── normal form ──────────────────────────────────────────────────────────────────
def _nf_factor(f: Factor, alpha: Alphabet) -> str:
    if f.group is not None:
        return "(" + normal_form(f.group, alpha) + ")"
    if f.mark and alpha.mark_status(f.symbol, f.mark) == "canonical":
        return f.symbol
    return f.symbol + (f"**{f.mark}" if f.mark else "")


def _nf_product(p: Product, alpha: Alphabet) -> str:
    one = alpha.neutral(GT)
    parts = [_nf_factor(f, alpha) for f in p.factors]
    if len(parts) > 1:
        parts = [x for x in parts if x != one] or [one]
    return " × ".join(sorted(parts))


def _nf_sum(s: Sum, alpha: Alphabet) -> str:
    zero = alpha.neutral(GM)
    parts = [_nf_product(t, alpha) for t in s.terms]
    if len(parts) > 1:
        parts = [x for x in parts if x != zero] or [zero]
    return " + ".join(sorted(parts))


def _flat_operands(tree: Formula, alpha: Alphabet) -> list:
    """[(text, grammar)]: nested | flattened, derived elements expanded."""
    out = []
    for s in tree.operands:
        lone = s.terms[0].factors[0] if len(s.terms) == 1 and len(s.terms[0].factors) == 1 else None
        if lone is not None and lone.group is not None and not lone.group_marks:
            out.extend(_flat_operands(lone.group, alpha))
            continue
        if lone is not None and lone.mark is None and lone.symbol in alpha.symbols \
                and alpha.symbols[lone.symbol].kind == "derived":
            out.extend((o, alpha.symbols[o].grammar) for o in alpha.symbols[lone.symbol].derivation)
            continue
        out.append((_nf_sum(s, alpha), grammar_of(s, alpha)))
    return out


def normal_form(tree: Formula, alpha: Alphabet) -> str:
    """Canonical text of a formula (parser Q3 + addendum QE4 of 2026-12-20)."""
    if len(tree.operands) == 1:
        s = tree.operands[0]
        lone = s.terms[0].factors[0] if len(s.terms) == 1 and len(s.terms[0].factors) == 1 else None
        if lone is None or (lone.group is None and alpha.symbols[lone.symbol].kind != "derived"):
            return _nf_sum(s, alpha)
    ops = _flat_operands(tree, alpha)
    absorbent, empty = alpha.absorbent(), alpha.neutral(GS)
    if absorbent and any(t == absorbent for t, _ in ops):
        return absorbent
    rest = [(t, g) for t, g in ops if t != empty]
    if len(rest) < len(ops):                       # _{} was present
        if not rest:
            return empty
        if len(rest) == 1 and rest[0][1] != GS:    # framing of a Gt / Gm expression: kept
            rest.append((empty, GS))
    return " | ".join(sorted(t for t, _ in rest))


def main(argv=None) -> int:
    argv = sys.argv[1:] if argv is None else argv
    alpha = load_alphabet()
    if argv and argv[0] == "--alphabet":
        for s in sorted(alpha.symbols.values(), key=lambda s: (s.grammar, s.kind, s.text)):
            print(f"{s.grammar}  {s.kind:<9} {s.text:<4} {s.role} {' | '.join(s.derivation)}")
        print(f"marks table: {len(alpha.marks)} pairs on {sorted(alpha.bare)}")
        return 0
    for text in argv:
        try:
            tree = parse(text, alpha)
        except FormulaError as e:
            print(f"MF001  {text!r}: {e}")
            continue
        print(f"{text!r}\n  grammar     {grammar_of(tree, alpha)}\n  normal form {normal_form(tree, alpha)}")
        for e in typing_errors(tree, alpha):
            print(f"  MF002  {e}")
        errs, warns = mark_findings(tree, alpha)
        for e in errs:
            print(f"  MF003  {e}")
        for w in warns:
            print(f"  MF004  {w}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
