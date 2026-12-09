#!/usr/bin/env python3
"""
test_check_m0_c12.py — negative tests for check_m0 C12 (tensor remnants) and for
tensor_check.py (gate section TENSOR_CHECK).

Author : Echopraxium with the collaboration of Claude AI
Version: 0.1.0 (2026-12-09 — WS-0 / SC-9a, check_m0 1.10.0, tensor_check 0.1.0)
Home   : ontology/toolchain/check-M0/test_check_m0_c12.py

Every check must be able to FAIL, and history must not count. These tests assert that
(1) an instance with no ⊗ passes C12, (2) a ⊗ in a live formula fails C12, (3) a ⊗ in
an m3:changelog entry does NOT fail C12 (1.10.0), and that tensor_check counts
occurrences (not files), skips m3:changelog, classifies paths into TR1-TR4, and leaves
history, out-of-scope files and named exemptions out.

Run:  python ontology/toolchain/check-M0/test_check_m0_c12.py   (exit 0 iff all pass)
"""

from __future__ import annotations

import copy
import json
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent))
from check_m0_instances import InstanceChecker, discover_instances  # noqa: E402
import tensor_check  # noqa: E402

FAILURES = []


def check(name, cond, detail=""):
    print(f"  [{'OK' if cond else 'XX'}] {name}" + (f" — {detail}" if detail and not cond else ""))
    if not cond:
        FAILURES.append(name)


def c12(doc: dict) -> str:
    with tempfile.TemporaryDirectory() as tmp:
        p = Path(tmp) / "M0_Thermostat.jsonld"
        p.write_text(json.dumps(doc, ensure_ascii=False), encoding="utf-8")
        rep = InstanceChecker(p, "Thermostat", "poclets").run(run_shacl=False)
    return next(c.status for c in rep.checks if c.code == "C12")


def main() -> int:
    path, _, _ = next(iter(discover_instances(only_name="Thermostat")))
    base = json.loads(Path(path).read_text(encoding="utf-8"))
    check("Thermostat at HEAD has no ⊗", "⊗" not in json.dumps(base, ensure_ascii=False))
    pass_status = c12(base)
    check("C12 passes on Thermostat", pass_status == "PASS", pass_status)

    live = copy.deepcopy(base)
    live["@graph"][0]["m0:hasStructuralGrammarFormula"] = "S ⊗ F"
    check("C12 fails on a live ⊗ formula", c12(live) == "FAIL")

    hist = copy.deepcopy(base)
    log = hist["@graph"][0].setdefault("m3:changelog", [])
    log.insert(0, {"owl:versionInfo": "9.9.9", "dcterms:date": "2026-12-09",
                   "adms:versionNotes": "formula S ⊗ F migrated to S × F"})
    check("C12 ignores a ⊗ in m3:changelog (1.10.0)", c12(hist) == "PASS", c12(hist))

    # tensor_check: occurrences, history, classification
    doc = {"@graph": [{"m3:changelog": [{"adms:versionNotes": "⊗⊗"}],
                       "formula": "A ⊗ S ⊗ F", "x": ["I ⊗ D"]}]}
    n = tensor_check.count_jsonld(json.dumps(doc, ensure_ascii=False))
    check("tensor_check counts occurrences, changelog excepted", n == 3, str(n))
    check("tensor_check counts an unparsable JSON-LD as raw text",
          tensor_check.count_jsonld("{ ⊗ ⊗") == 2)
    cls = tensor_check.classify
    check("TR1 instance JSON-LD", cls("instances/poclets/X/M0_X.jsonld") == "TR1")
    check("TR2 instance page", cls("instances/poclets/X/static/M0_X.html") == "TR2")
    check("TR2 instance script", cls("instances/poclets/X/sim/renderer.js") == "TR2")
    check("TR3 instance document", cls("instances/poclets/X/M0_X_README.md") == "TR3")
    check("TR4 M2", cls("ontology/M2_GenericConcepts.jsonld") == "TR4")
    check("TR4 M1 extension", cls("ontology/M1_extensions/a/M1_A.jsonld") == "TR4")
    check("M3 out of scope (defines the notation)", cls("ontology/M3_GrammarFoundation.jsonld") is None)
    check("toolchain out of scope (detects the notation)",
          cls("ontology/toolchain/check-M1/M1_Schema_shacl.ttl") is None)
    check("dated worksite note is history", cls("instances/_01_Worksite/2026_09_12/n.md") is None)
    check("backup is history", cls("instances/poclets/X/backups/M0_X.jsonld") is None)
    check(".bak is history", cls("instances/poclets/X/M0_X.jsonld.bak") is None)
    check("named exemption", cls(next(iter(tensor_check.EXEMPT))) is None)
    res = tensor_check.run()
    check("tensor_check.run() returns errors = sum(by_code)",
          "_error" not in res and res["errors"] == sum(res["by_code"].values()), str(res.get("_error")))

    print(f"\n{'ALL PASS' if not FAILURES else str(len(FAILURES)) + ' FAILED'}")
    return 0 if not FAILURES else 1


if __name__ == "__main__":
    sys.exit(main())
