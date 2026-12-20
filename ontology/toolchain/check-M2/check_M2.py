#!/usr/bin/env python3
"""
check_M2.py — the M2 structural formulas, read by the parser (gate section M2_FORMULAS).

Author : Echopraxium with the collaboration of Claude AI
Version: 0.1.0 (2026-12-20)
Home   : ontology/toolchain/check-M2/check_M2.py
Owner  : WS-3 M3_Gs_Operators_upgrade, step « Parser » (WS-0 SC-11 « M2 grammar »);
         inventory claude/TSCG_M2_FormulaParser_Inventory_2026-12-17.md (Q1–Q5 settled)

WHAT IS COUNTED (codes frozen in golden_values.json, section M2_FORMULAS)
---------------
Every m2:hasStructuralGrammarFormula of M2_GenericConcepts.jsonld: a string, or a
polar pair [f1, f2] (each pole is one formula). Grammar, alphabet and marks table:
grammars/M2_formula_notation.ebnf + grammars/m2_formula.py (tokens read from M3).

  errors
    MF001  the formula does not parse (unknown token: a concept name, a free word,
           a symbol M3 does not declare) — one per formula string
    MF002  typing: an operand of the wrong grammar under × (Gt only) or + (Gm only)
           — one per formula string
    MF003  a mark outside the marks table (invalid pair, absent pair, stacking, **
           on a formula) — one per formula string
    MF005  collision: two formulas with the same normal form (different concepts, or
           the two poles of one pair) — one per colliding formula beyond the first
  warnings
    MF004  a canonical mark written marked (A**_< for A) — one per formula string
    MF007  m2:hasPolarity other than « neutral » without a polar form (no pair, no
           Choice element) — one per concept. Severity to confirm (parser Q4).

Expected at HEAD b009614 (parser inventory §2, HandOver 2026-12-18 §6.1): MF001 = 2
(Gradient « or », FeedbackLoop concept names), MF002 = 3 (Code, Language, Signature:
Ss under ×), MF003 = MF004 = MF005 = 0, MF007 = 8. Lower them ONLY by repairing
formulas (« Formulas » step, one concept per lot), never by loosening the parser.

    python check_M2.py            # findings + summary
    python check_M2.py --json     # machine-readable
"""

from __future__ import annotations

import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOLCHAIN = HERE.parent
sys.path.insert(0, str(TOOLCHAIN / "grammars"))
import m2_formula as mf  # noqa: E402

ONTOLOGY_DIR = TOOLCHAIN.parent
M2_FILE = "M2_GenericConcepts.jsonld"
FORMULA_KEY = "m2:hasStructuralGrammarFormula"
POLARITY_KEY = "m2:hasPolarity"
ERRORS = ("MF001", "MF002", "MF003", "MF005")
WARNINGS = ("MF004", "MF007")


def _value(v):
    return v.get("@value") if isinstance(v, dict) else v


def findings(ontology_dir: Path = ONTOLOGY_DIR) -> list:
    """[(code, concept, message)] for every formula of M2."""
    alpha = mf.load_alphabet(ontology_dir)
    graph = json.loads((ontology_dir / M2_FILE).read_text(encoding="utf-8")).get("@graph", [])
    out, by_nf = [], defaultdict(list)
    for node in graph:
        raw = node.get(FORMULA_KEY)
        if raw is None:
            continue
        cid = node.get("@id", "?")
        texts = [_value(x) for x in raw] if isinstance(raw, list) else [_value(raw)]
        polar = isinstance(raw, list) and len(raw) == 2
        choice = False
        for i, text in enumerate(texts):
            where = cid + (f" [pole {i + 1}]" if len(texts) > 1 else "")
            try:
                tree = mf.parse(str(text), alpha)
            except mf.FormulaError as e:
                out.append(("MF001", where, f"{text!r}: {e}"))
                continue
            typing = mf.typing_errors(tree, alpha)
            if typing:
                out.append(("MF002", where, f"{text!r}: " + "; ".join(typing)))
            errs, warns = mf.mark_findings(tree, alpha)
            if errs:
                out.append(("MF003", where, f"{text!r}: " + "; ".join(errs)))
            if warns:
                out.append(("MF004", where, f"{text!r}: " + "; ".join(warns)))
            choice = choice or mf.has_choice(tree, alpha)
            by_nf[mf.normal_form(tree, alpha)].append(where)
        polarity = _value(node.get(POLARITY_KEY))
        if polarity not in (None, "neutral") and not polar and not choice:
            out.append(("MF007", cid, f"m2:hasPolarity {polarity!r} but no polar form"))
    for nf, wheres in sorted(by_nf.items()):
        for w in wheres[1:]:
            out.append(("MF005", w, f"same normal form as {wheres[0]}: {nf}"))
    return out


def run(ontology_dir: Path = ONTOLOGY_DIR) -> dict:
    """Gate entry point. A crashed checker reports, never passes."""
    try:
        fs = findings(ontology_dir)
    except Exception as e:  # noqa: BLE001
        return {"_error": f"check_M2 crashed: {type(e).__name__}: {e}"}
    by_code = Counter(code for code, _, _ in fs)
    return {"errors": sum(by_code[c] for c in ERRORS),
            "warnings": sum(by_code[c] for c in WARNINGS),
            "by_code": dict(sorted(by_code.items())),
            "_findings": fs}


def main(argv=None) -> int:
    argv = sys.argv[1:] if argv is None else argv
    res = run()
    if "_error" in res:
        print("[XX]", res["_error"])
        return 2
    if "--json" in argv:
        print(json.dumps({k: v for k, v in res.items()}, ensure_ascii=False, indent=1))
        return 0
    for code, where, msg in res["_findings"]:
        print(f"  [{code}] {where}: {msg}")
    print(f"SUMMARY check_M2: errors={res['errors']} warnings={res['warnings']} {res['by_code']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
