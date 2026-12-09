#!/usr/bin/env python3
"""
tensor_check.py — TENSOR_CHECK: live remnants of the retired tensor notation (⊗, U+2297).

Author : Echopraxium with the collaboration of Claude AI
Version: 0.1.0 (2026-12-09)
Home   : ontology/toolchain/tensor_check.py
Owner  : WS-0 / SC-9a (tensor purge, instrument lot; Michel, 2026-12-09: SC-9 rank 1)

WHY
---
The structural grammar reform replaced ⊗ by the three monoidal operators × / + / |.
Until now only check_m0 C12 measured what is left, and only as a PASS/FAIL per M0
instance: repairing 60 of the 66 ⊗ of one instance moved no counter, and the pages,
scripts and narrative documents of the instances — what the public gallery shows —
were measured nowhere (Debt Overview §5, "no owner yet, no instrument counts it").
Found on 2026-12-09 on the gallery (ColorSynthesis RGB, Concepts tab).

WHAT IS COUNTED (codes frozen in golden_values.json, section TENSOR_CHECK)
----------------
errors = the total number of ⊗ OCCURRENCES (not of files), so that every repair shows.
  TR1  instance JSON-LD (instances/**/*.jsonld): ⊗ in every string of the document,
       the m3:changelog history excepted.
  TR2  instance pages and scripts (instances/**: .html .js .mjs .json .css .py): what the
       simulations display or compute.
  TR3  instance narrative documents (instances/**/*.md and .txt).
  TR4  M1 / M2 ontology files (ontology/M1_*.jsonld, ontology/M2_*.jsonld,
       ontology/M1_extensions/**/*.jsonld): ⊗ in every string, m3:changelog excepted.

WHAT IS NOT COUNTED, AND WHY
----------------------------
- History is not a defect: m3:changelog entries; backups, ontology/Ref, docs/papers, old
  Smart Prompts, housekeeping notes, test reports, files pinning a commit
  (path_check.HISTORY_RE); dated worksite notes (/_01_Worksite/); *.bak files and
  /previous/ folders.
- Named exemptions (EXEMPT below, one file and one reason each).
- Files that define, detect or explain the retired notation: M3 (the grammar foundation
  states what replaced ⊗), the toolchain (its checks search for ⊗), the skills (the
  migration skill describes ⊗), docs/ (the reform's rationale). A ⊗ quoted to say "this
  is retired" is not a remnant. If one of them must be measured later, add a code with
  a reason — never widen a code silently.

Lower the counts ONLY by migrating the formulas (SC-9b simulations: formulas injected
from M2 at HEAD at generation, no copy left in the page; SC-9c M0 JSON-LD; SC-9d
markdown), never by adding an exclusion without a written reason.
"""

import json
import re
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import path_check  # noqa: E402  (git_files, HISTORY_RE, REPO_ROOT)

REPO_ROOT = path_check.REPO_ROOT
TENSOR = "⊗"
CHANGELOG_KEY = "m3:changelog"

EXTRA_HISTORY_RE = re.compile(r"/_01_Worksite/|\.bak$|(^|/)previous/")

# Named exemptions: one file, one reason. A ⊗ that says "never ⊗" or that a tool must
# recognise is not a remnant. Add an entry only with its reason; never a folder.
EXEMPT = {
    "instances/poclets/_00_template/M0_Template.html":
        "the template's formula placeholder says '(never \u2297)': a prohibition, not a formula",
    "instances/tscg-tools/TscgPocletMiner/src/rag/TfIdfRetriever.js":
        "tokenizer character class keeps \u2297 so that older texts stay searchable",
}

PAGE_EXT = (".html", ".js", ".mjs", ".json", ".css", ".py")
DOC_EXT = (".md", ".txt")
M1M2_RE = re.compile(r"^ontology/(M1_[^/]*\.jsonld|M2_[^/]*\.jsonld|M1_extensions/.+\.jsonld)$")


def is_history(rel: str) -> bool:
    return bool(path_check.HISTORY_RE.search(rel) or EXTRA_HISTORY_RE.search(rel))


def classify(rel: str):
    """Return the TR code of a tracked file, or None when it is out of scope."""
    if is_history(rel) or rel in EXEMPT:
        return None
    low = rel.lower()
    if rel.startswith("instances/"):
        if low.endswith(".jsonld"):
            return "TR1"
        if low.endswith(PAGE_EXT):
            return "TR2"
        if low.endswith(DOC_EXT):
            return "TR3"
        return None
    if M1M2_RE.match(rel):
        return "TR4"
    return None


def count_jsonld(text: str) -> int:
    """⊗ in every string of the document, the m3:changelog history excepted.
    A file that does not parse is counted as raw text (never skipped)."""
    try:
        doc = json.loads(text)
    except ValueError:
        return text.count(TENSOR)
    n = 0

    def walk(o):
        nonlocal n
        if isinstance(o, dict):
            for k, v in o.items():
                if k == CHANGELOG_KEY:
                    continue
                if TENSOR in k:
                    n += k.count(TENSOR)
                walk(v)
        elif isinstance(o, list):
            for x in o:
                walk(x)
        elif isinstance(o, str):
            n += o.count(TENSOR)
    walk(doc)
    return n


def findings(root: Path = REPO_ROOT) -> list:
    out = []
    for rel in path_check.git_files(root):
        code = classify(rel)
        if code is None:
            continue
        p = root / rel
        try:
            text = p.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError):
            continue
        if TENSOR not in text:
            continue
        n = count_jsonld(text) if code in ("TR1", "TR4") else text.count(TENSOR)
        if n:
            out.append((code, rel, n))
    return sorted(out)


def run(root: Path = REPO_ROOT) -> dict:
    """Gate entry point: errors = total ⊗ occurrences, by_code = occurrences per code."""
    try:
        fs = findings(root)
    except Exception as e:      # a crashed checker reports, never passes
        return {"_error": f"tensor_check crashed: {e}"}
    by_code = Counter()
    for code, _, n in fs:
        by_code[code] += n
    return {"errors": sum(by_code.values()), "by_code": dict(sorted(by_code.items())),
            "_findings": [(c, f, f"{n} ⊗") for c, f, n in fs]}


def main() -> int:
    res = run()
    if "_error" in res:
        print("[XX]", res["_error"])
        return 2
    print(f"TENSOR_CHECK: {res['errors']} ⊗ occurrence(s) {res['by_code']}")
    for code, where, what in res["_findings"]:
        print(f"  [{code}] {where}: {what}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
