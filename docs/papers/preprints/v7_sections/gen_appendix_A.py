#!/usr/bin/env python3
"""Generate Appendix A (instance catalogue) of the TSCG paper v7 from HEAD.

Run from the repository root:
    python docs/papers/preprints/v7_sections/gen_appendix_A.py > docs/papers/preprints/v7_sections/AA_InstanceCatalogue.md

Rules (stated in the generated text):
- an instance = a folder under instances/<type>/ holding an M0_*.jsonld file
  (templates excluded); tools listed only if named in ACTIVE_TOOLS;
- key concepts = every M2 GenericConcept or M1 combo whose IRI occurs in the
  instance's M0 files (quoted or in free text), or whose name is given in a
  "name" field, ordered by number of occurrences (at most MAX_SHOWN shown);
- domain = first value of m1:domain / m0:domain / m1:knowledgeField, else the M1
  extension most referenced, else "—".
No count is typed by hand: every number comes from the files at HEAD.
"""
import glob
import json
import os
import re
import subprocess
import collections

MAX_SHOWN = 6
TYPES = [
    ("poclets", "Poclets"),
    ("systemic-frameworks", "Systemic Frameworks"),
    ("symbolic-system-grammars", "Symbolic System Grammars"),
    ("tscg-tools", "TSCG Tools"),
    ("case-studies", "Case Studies"),
]
ACTIVE_TOOLS = {"TscgOntologyExplorer", "TscgOntologyAPIServer"}  # Michel, 2026-11-22
PROTOTYPES = {"CanopyGraphVizProto": "functional prototype; ergonomics still buggy"}


def graph(path):
    with open(path, encoding="utf-8") as fh:
        data = json.load(fh)
    return data.get("@graph", [data]) if isinstance(data, dict) else data


def label(iri):
    return iri.split(":")[-1]


m2 = {n["@id"] for n in graph("ontology/M2_GenericConcepts.jsonld")
      if "m2:hasStructuralGrammarFormula" in n}
m1 = set()
for n in graph("ontology/M1_CoreConcepts.jsonld"):
    sup = n.get("rdfs:subClassOf")
    sups = sup if isinstance(sup, list) else [sup]
    sups = [s["@id"] if isinstance(s, dict) else s for s in sups if s]
    if any(s in ("m2:GenericConceptCombo", "m2:DomainConceptCombo") for s in sups):
        m1.add(n["@id"])
concepts = m2 | m1
by_label = {label(i): i for i in concepts}
iri_re = re.compile(r'\b(m[12]:[A-Za-z][A-Za-z0-9_\-]*)')
name_re = re.compile(r'"name"\s*:\s*"([A-Za-z][A-Za-z0-9_\-]*)"')
dom_re = re.compile(r'"(?:m1:domain|m0:domain|m1:knowledgeField)"\s*:\s*(\[\s*)?"([^"]+)"')
ext_re = re.compile(r'm1:extension:([a-z_]+):')

sha = subprocess.run(["git", "rev-parse", "--short=8", "origin/main"],
                     capture_output=True, text=True).stdout.strip()

out = []
out.append("## Appendix A — Instance Catalogue\n")
out.append(f"*Generated from HEAD `{sha}` by `gen_appendix_A.py`; regenerate before publication.*\n")
out.append("Key concepts are the M2 GenericConcepts and M1 combos referenced in each "
           "instance's M0 files, most referenced first (at most "
           f"{MAX_SHOWN} shown); \"—\" means the M0 file declares no concept in a form "
           "the generator recognises (the M0 files do not yet share one key for this). "
           "M2 formulas are under review (WS-3, WS-17, §3.6).\n")
total = 0
for folder, title in TYPES:
    rows = []
    for d in sorted(glob.glob(f"instances/{folder}/*/")):
        name = os.path.basename(d.rstrip("/"))
        if name.startswith("_"):
            continue
        files = [f for f in glob.glob(d + "M0_*.jsonld")]
        if not files:
            continue
        if folder == "tscg-tools" and name not in ACTIVE_TOOLS:
            continue
        text = "".join(open(f, encoding="utf-8").read() for f in files)
        counts = collections.Counter(i for i in iri_re.findall(text) if i in concepts)
        counts.update(by_label[n] for n in name_re.findall(text) if n in by_label)
        shown = [label(i) + (" (M1)" if i in m1 else "") for i, _ in counts.most_common(MAX_SHOWN)]
        more = len(counts) - len(shown)
        key = ", ".join(shown) + (f" (+{more})" if more > 0 else "") if shown else "—"
        dm = dom_re.search(text)
        if dm:
            domain = dm.group(2).split(":")[-1]
        else:
            ext = collections.Counter(ext_re.findall(text)).most_common(1)
            domain = ext[0][0].replace("_", " ") if ext else "—"
        note = f" *({PROTOTYPES[name]})*" if name in PROTOTYPES else ""
        rows.append(f"| {name}{note} | {domain} | {key} |")
    if not rows:
        continue
    total += len(rows)
    out.append(f"\n### {title} ({len(rows)})\n")
    out.append("| Instance | Domain | Key concepts |")
    out.append("|---|---|---|")
    out.extend(rows)
out.append(f"\n*Total: {total} instances.*")
out.append("\n### Planned TransDisclets (not yet modelled)\n")
out.append("A TransDisclet models one system concept that arises independently in several "
           "disciplines, with a validated case in each (§4.1, §7.5). Two are planned "
           "(Michel, 2026-11-22):\n")
out.append("| TransDisclet | Kit piece | Planned cases |")
out.append("|---|---|---|")
out.append("| **Oscillator** | M1 combo `Oscillator` | mechanical clock · NE555 timer (electronics) · "
           "pulsar (astrophysics) · animal heart (physiology) · cell cycle (cell biology) |")
out.append("| **Transducer** | M2 concept `Transducer` | chlorophyll and haemoglobin (organic chemistry) · "
           "Archimedes screw (mechanics) · optoelectronics · alternator and photovoltaic panel "
           "(energy conversion) · microphone and loudspeaker (sound ↔ electrical signal) |")
print("\n".join(out))
