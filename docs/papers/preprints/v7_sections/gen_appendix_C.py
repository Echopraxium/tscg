#!/usr/bin/env python3
"""Generate Appendix C (GenericConcepts catalogue) of the TSCG paper v7 from HEAD.

Run from the repository root:
    python docs/papers/preprints/v7_sections/gen_appendix_C.py > docs/papers/preprints/v7_sections/AC_ConceptCatalogue.md

Rules (stated in the generated text):
- M2 GenericConcept = node carrying m2:hasStructuralGrammarFormula, family other than
  m2:Combo (counting rule of §3.2);
- M1 GenericConceptCombo = node of M1_CoreConcepts subclass of m2:GenericConceptCombo,
  shown with its Fm2 signature;
- the M2 combos still carried by an older "Combo" family are listed apart, as debt.
"""
import json
import subprocess
import collections


def graph(path):
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)["@graph"]


def ids(x):
    xs = x if isinstance(x, list) else ([] if x is None else [x])
    return [e["@id"] if isinstance(e, dict) else e for e in xs]


def formula(n, key):
    f = n.get(key)
    if isinstance(f, list):
        return " ; ".join(str(x) for x in f)
    return str(f) if f is not None else "—"


def cell(s):
    return s.replace("|", "\\|")


sha = subprocess.run(["git", "rev-parse", "--short=8", "origin/main"],
                     capture_output=True, text=True).stdout.strip()
m2 = graph("ontology/M2_GenericConcepts.jsonld")
fam = collections.defaultdict(list)
old_combos = []
for n in m2:
    if "m2:hasStructuralGrammarFormula" not in n:
        continue
    fs = ids(n.get("m2:hasFamily"))
    if "m2:Combo" in fs:
        old_combos.append(n)
        continue
    for f in fs or ["(no family)"]:
        fam[f].append(n)

out = ["## Appendix C — GenericConcepts Catalogue\n",
       f"*Generated from HEAD `{sha}` by `gen_appendix_C.py`; regenerate before publication.*\n",
       "A GenericConcept is a concept described by a structural-grammar formula (§3.1). "
       "Formulas are given as they stand at HEAD, while the reviews WS-3 (Gs) and WS-17 "
       "(the marks of `**`) are under way (§3.6): many were written before the Stereopsis "
       "monoid and the law of external composition.\n"]
total = 0
for f, nodes in sorted(fam.items(), key=lambda kv: (-len(kv[1]), kv[0])):
    total += len(nodes)
    out.append(f"\n### {f.split(':')[-1]} ({len(nodes)})\n")
    out.append("| Concept | Formula |")
    out.append("|---|---|")
    for n in sorted(nodes, key=lambda n: n["@id"]):
        out.append(f"| {n['@id'].split(':')[-1]} | `{cell(formula(n, 'm2:hasStructuralGrammarFormula'))}` |")
out.append(f"\n*Total: {total} atomic GenericConcepts in {len(fam)} families.*\n")

m1 = graph("ontology/M1_CoreConcepts.jsonld")
combos = [n for n in m1 if "m2:GenericConceptCombo" in ids(n.get("rdfs:subClassOf"))]
out.append(f"\n### M1 GenericConceptCombos ({len(combos)})\n")
out.append("Named by the producing function Fm2 in `M1_CoreConcepts` (§2.6).\n")
out.append("| Combo | Fm2 signature |")
out.append("|---|---|")
for n in sorted(combos, key=lambda n: n["@id"]):
    sig = n.get("m1:structuralGrammarFormula") or n.get("m1:comboFormula") or "—"
    out.append(f"| {n['@id'].split(':')[-1]} | `{cell(str(sig))}` |")

if old_combos:
    out.append(f"\n### Combos still in M2 ({len(old_combos)}) — to be moved to M1\n")
    out.append("Written as monoidal formulas in an older M2 \"Combo\" family; recorded "
               "technical debt (Appendix F, #6).\n")
    out.append("| Combo | Formula at HEAD |")
    out.append("|---|---|")
    for n in sorted(old_combos, key=lambda n: n["@id"]):
        out.append(f"| {n['@id'].split(':')[-1]} | `{cell(formula(n, 'm2:hasStructuralGrammarFormula'))}` |")
print("\n".join(out))
