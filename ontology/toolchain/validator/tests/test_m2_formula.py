#!/usr/bin/env python3
"""
test_m2_formula.py — the M2 formula notation: parser, typing, marks, normal form, checker.

Author : Echopraxium with the collaboration of Claude AI
Version: 0.1.0 (2026-12-20)
Home   : ontology/toolchain/validator/tests/test_m2_formula.py

  T1  every example of grammars/M2_formula_notation.ebnf parses and is well typed;
  T2  every code bites on a crafted formula (MF001, MF002, MF003, MF004) and stays
      silent on a good one;
  T3  normal form: laws of M3, Ambivalence expanded, neutrals, absorbent, framing
      of a lone Gt / Gm expression by _{} kept (QE4 = (b));
  T4  the alphabet comes from M3: a copy of M3 whose Choice symbols are renamed
      (as lot Gs-3 will do) is followed by the parser without any code change;
  T5  check_M2 on a mutated copy of M2: MF003, MF004, MF005 (two concepts, and the
      two poles of one pair) and MF007 bite;
  T6  check_M2 on HEAD gives the counts of the parser inventory.

Run:  python ontology/toolchain/validator/tests/test_m2_formula.py
      (also collected by pytest). Exit code 0 iff all tests pass.
"""

from __future__ import annotations

import json
import re
import shutil
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOLCHAIN = HERE.parent.parent
ONTOLOGY = TOOLCHAIN.parent
sys.path.insert(0, str(TOOLCHAIN / "grammars"))
sys.path.insert(0, str(TOOLCHAIN / "check-M2"))
import m2_formula as mf  # noqa: E402
import check_M2  # noqa: E402

EBNF = TOOLCHAIN / "grammars" / "M2_formula_notation.ebnf"
A = mf.load_alphabet(ONTOLOGY)

# Gs symbols by ROLE, never by spelling: lot Gs-3 renamed them (_^ _$ _= _<> -> _< _> _<> _><, new _(.))
_ROLE = {s.role: s.text for s in A.symbols.values() if s.role}
OPT_A, OPT_B = sorted(s.text for s in A.symbols.values() if s.role == "choice_option")  # the two options, no order implied
BOTH, NEITHER = _ROLE["choice_both"], _ROLE["choice_neither"]
EMPTY, ALL = A.neutral(mf.GS), A.absorbent()


def _canonical_value(atom: str) -> str:
    return next(v for (a, v) in A.marks if a == atom and A.mark_status(a, v) == "canonical")


def _value_with(atom: str, status: str) -> str:
    return next(v for (a, v) in A.marks if a == atom and A.mark_status(a, v) == status)


def _codes(text: str, alpha=A) -> set:
    try:
        tree = mf.parse(text, alpha)
    except mf.FormulaError:
        return {"MF001"}
    out = set()
    if mf.typing_errors(tree, alpha):
        out.add("MF002")
    errs, warns = mf.mark_findings(tree, alpha)
    if errs:
        out.add("MF003")
    if warns:
        out.add("MF004")
    return out


def _examples() -> list:
    text = EBNF.read_text(encoding="utf-8")
    block = text.split("Examples (the test suite parses every one of them", 1)[1]
    return [ln.strip() for ln in block.splitlines()[1:] if ln.startswith("     ") and ln.strip()]


def test_t1_ebnf_examples():
    ex = _examples()
    assert len(ex) >= 5, ex
    for e in ex:
        assert _codes(e) == set(), (e, _codes(e))


def test_t2_codes_bite():
    cases = {
        "m2:Process × D": {"MF001"},          # a concept name
        "F × T  or  It × T": {"MF001"},       # a free word
        "A × S × F": {"MF001"},               # bare S (retired, SC-2)
        "D × F |": {"MF001"},                 # dangling operator
        "It × Ss": {"MF002"},                 # Gs under ×
        "R + St × It": {"MF002"},             # Gt product under +
        "A × R": {"MF002"},                   # Gm under ×
        "_1 + R": {"MF002"},                  # a neutral outside its monoid
        f"D × F | T**{_value_with('T', 'invalid')}": {"MF003"},     # invalid pair
        f"St**{_value_with('St', 'invalid')} × D": {"MF003"},       # invalid pair
        f"R**{OPT_A} + O": {"MF003"},                               # R has no row
        f"A**{_value_with('A', 'ok')}**{_value_with('A', 'ok')} × D": {"MF003"},   # stacking
        f"(D × F)**{OPT_A} | T": {"MF003"},                          # ** on a formula
        f"A**{_canonical_value('A')} × D": {"MF004"},               # canonical, written bare
        "D × F | T": set(),
    }
    for text, want in cases.items():
        assert _codes(text) == want, (text, _codes(text), want)


def test_t3_normal_form():
    nf = lambda t: mf.normal_form(mf.parse(t, A), A)  # noqa: E731
    assert nf("F × D | T") == nf("D × F | T")
    assert nf("O + R | A × St") == nf("A × St | R + O")
    assert nf(f"(D × F | T) | {OPT_B}") == nf(f"D × F | T | {OPT_B}")
    first, last = A.symbols[BOTH].derivation
    assert nf(f"D × F | {BOTH}") == nf(f"D × F | {first} | {last}")
    assert nf(f"D × F | {NEITHER}") != nf(f"D × F | {first} | {last}")   # a constant, not expanded
    assert nf("A × _1 × D") == nf("A × D")
    assert nf("R + _0") == nf("R")
    assert nf(f"A × St | R | {ALL}") == ALL
    assert nf(f"A × St | R | {EMPTY}") == nf("A × St | R")      # already in Gs: dropped
    assert nf(f"T | {EMPTY}") == "T"                              # Gs operand: dropped
    assert nf(f"A × St | {EMPTY}") != nf("A × St")                # framing of Gt: kept
    assert nf(f"A**{_canonical_value('A')} × D") == nf("A × D")   # canonical mark
    assert nf(f"F**{_value_with('F', 'ok')} × D") != nf("F × D")  # a mark is a distinct factor


def _copy_ontology(tmp: Path) -> Path:
    dst = tmp / "ontology"
    dst.mkdir()
    for f in ONTOLOGY.glob("M3_*.jsonld"):
        shutil.copy(f, dst / f.name)
    shutil.copy(ONTOLOGY / check_M2.M2_FILE, dst / check_M2.M2_FILE)
    return dst


def test_t4_alphabet_follows_m3():
    first, last = sorted(s.text for s in A.symbols.values() if s.role == "choice_option")
    with tempfile.TemporaryDirectory() as t:
        onto = _copy_ontology(Path(t))
        swap = {first: "_<", last: "_>"}          # what lot Gs-3 does, in spirit
        for f in onto.glob("M3_*.jsonld"):
            s = f.read_text(encoding="utf-8")
            for old, new in swap.items():
                s = s.replace(f'"{old}', f'"{new}').replace(f"{old} ", f"{new} ").replace(f"**{old} ", f"**{new} ")
            f.write_text(s, encoding="utf-8")
        alpha = mf.load_alphabet(onto)
        opts = {s.text for s in alpha.symbols.values() if s.role == "choice_option"}
        assert opts == {"_<", "_>"}, opts
        assert _codes("A × St × It | R + O | _<", alpha) == set()
        if first not in ("_<", "_>"):
            assert _codes(f"A × St × It | R + O | {first}", alpha) == {"MF001"}


def _mutated(mutate) -> dict:
    with tempfile.TemporaryDirectory() as t:
        onto = _copy_ontology(Path(t))
        p = onto / check_M2.M2_FILE
        doc = json.loads(p.read_text(encoding="utf-8"))
        mutate({n.get("@id"): n for n in doc["@graph"]})
        p.write_text(json.dumps(doc, ensure_ascii=False), encoding="utf-8")
        return check_M2.run(onto)


def test_t5_checker_bites():
    base = check_M2.run()["by_code"]

    def delta(res):
        return {c: res["by_code"].get(c, 0) - base.get(c, 0) for c in set(res["by_code"]) | set(base)
                if res["by_code"].get(c, 0) != base.get(c, 0)}

    def m3(g): g["m2:Process"][check_M2.FORMULA_KEY] = f"D**{_value_with('D', 'invalid')} × F | T"
    def m4(g): g["m2:Process"][check_M2.FORMULA_KEY] = f"D × F | A**{_canonical_value('A')} × St"
    def m5a(g): g["m2:Process"][check_M2.FORMULA_KEY] = g["m2:State"][check_M2.FORMULA_KEY]
    def m5b(g):
        f = g["m2:Coding"][check_M2.FORMULA_KEY]
        g["m2:Coding"][check_M2.FORMULA_KEY] = [f[0], f[0]]
    def m7(g): g["m2:Process"][check_M2.POLARITY_KEY] = "dual"

    assert delta(_mutated(m3)) == {"MF003": 1}, delta(_mutated(m3))
    assert delta(_mutated(m4)) == {"MF004": 1}, delta(_mutated(m4))
    assert delta(_mutated(m5a)) == {"MF005": 1}, delta(_mutated(m5a))
    assert delta(_mutated(m5b)) == {"MF005": 1}, delta(_mutated(m5b))
    assert delta(_mutated(m7)) == {"MF007": 1}, delta(_mutated(m7))


def test_t6_head_counts():
    res = check_M2.run()
    assert "_error" not in res, res
    by = res["by_code"]
    names = lambda code: sorted(w.split()[0] for c, w, _ in res["_findings"] if c == code)  # noqa: E731
    assert by.get("MF001") == 2 and names("MF001") == ["m2:FeedbackLoop", "m2:Gradient"], names("MF001")
    assert by.get("MF002") == 3 and names("MF002") == ["m2:Code", "m2:Language", "m2:Signature"]
    assert by.get("MF007") == 8, by
    assert not any(by.get(c) for c in ("MF003", "MF004", "MF005")), by


def main() -> int:
    tests = [(n, f) for n, f in sorted(globals().items()) if n.startswith("test_") and callable(f)]
    bad = 0
    for name, f in tests:
        try:
            f()
            print(f"  [OK] {name}")
        except AssertionError as e:
            bad += 1
            print(f"  [XX] {name}: {e}")
    print(f"{len(tests) - bad}/{len(tests)} passed")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
