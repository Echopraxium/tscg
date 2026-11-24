"""Score purge of the M0 instances (preprint v7, Michel 2026-11-25: "pas de scores").

Decisions (Michel, 2026-11-25):
  D1  a qualitative justification kept inside a score block survives, without its
      number, as skos:note on the same node, one note per type ("A (Attractor) — …").
  D2  score figures are removed from prose; the qualitative judgement is kept when
      it stands alone. Domain quantities (mOsm/kg, mL/min, ns…) are NOT scores.
  D3  changelogs (m3:changelog / m0:changelog, versionNotes) are history: untouched.
  D4  a qualitative "epistemic gap" with no figure (Gauss, ColorSynthesis) is kept.
Usage: python purge_scores.py <repo> [--apply]   (dry run by default)
Run once, 2026-11-25, on HEAD 78838893 + check_m0 1.9.0; kept as the record of the lot.
"""
import json, re, sys, subprocess
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import m0fmt

REPO = Path(sys.argv[1])
APPLY = "--apply" in sys.argv
DATE = "2026-11-25"

LABEL = {"A": "A (Attractor)", "S": "S (Structure)", "F": "F (Flow)", "It": "It (Information)",
         "I": "It (Information)", "D": "D (Dynamics)", "R": "R (Representability)",
         "E": "E (Evolvability)", "V": "V (Verifiability)", "O": "O (Observability)",
         "Im": "Im (Interoperability)"}
REVOI_I = "Im (Interoperability)"

# score containers: removed whole; their prose is salvaged as skos:note (D1)
CONTAINER = re.compile(r'^(?:[\w.]+:)?(asfidScores?|revoiScores?|scoreJustification|epistemicGap|'
                       r'epistemicGapInterpretation|epistemicGapAnalysis|bicephalousSynthesis)$')
# pure score data: removed wherever it sits
NUMKEY = re.compile(r'^(?:[\w.]+:)?(?:[A-Z][a-z]?_score|score|\w+Score|\w+Total|mean|epistemicGap|'
                    r'deltaTheta|norm)$')
# inside a container, keys that are computation, never prose
CALC = re.compile(r'^(?:[\w.]+:)?(formula|deltaVector\w*|asfidVector|revoiVector|differenceVector|'
                  r'calculation|normCalculation|spectralClass\w*|focalClass\w*|rdfs:comment|@id|@type)$')
CHANGELOG = re.compile(r'^(?:[\w.]+:)?(changelog|versionNotes|changes)$')

def is_num(v):
    if isinstance(v, (int, float)) and not isinstance(v, bool): return True
    if isinstance(v, dict) and set(v) <= {"@value", "@type"} and "@value" in v:
        try: float(v["@value"]); return True
        except (TypeError, ValueError): return False
    return False

def type_of(key, in_revoi):
    k = key.split(":")[-1]
    k = re.sub(r'_(score|justification)$', '', k)
    k = re.sub(r'_map$', '', k)
    if in_revoi and k in ("I", "It", "Im"): return REVOI_I
    return LABEL.get(k)

def salvage(container_key, value, out, log, where):
    """Collect the prose of a score container as skos:note strings."""
    in_revoi = "revoi" in container_key.lower()
    def emit(prefix, text):
        if isinstance(text, str) and text.strip():
            out.append(f"{prefix} — {text.strip()}" if prefix else text.strip())
    if isinstance(value, str):
        emit(None, value); return
    if isinstance(value, list):
        for v in value: salvage(container_key, v, out, log, where)
        return
    if not isinstance(value, dict): return
    for k, v in value.items():
        if is_num(v) or v is None or (NUMKEY.match(k) and isinstance(v, (int, float))):
            continue
        if CALC.match(k):
            log.append(f"  drop calc {where}/{container_key}/{k}"); continue
        t = type_of(k, in_revoi)
        if isinstance(v, str):
            if k.split(":")[-1] in ("interpretation", "assessment", "theoremaEgregium", "description") or k == "dcterms:description":
                emit(None, v)
            else:
                emit(t, v)
        elif isinstance(v, dict) and k.split(":")[-1] in ("justification",):
            salvage("revoi" if in_revoi else "asfid", v, out, log, where)
        elif isinstance(v, (list, dict)):
            if k.split(":")[-1] in ("majorDivergences", "lowGap", "moderateGap", "highGap"):
                for x in (v if isinstance(v, list) else [v]):
                    emit(None, x if isinstance(x, str) else json.dumps(x, ensure_ascii=False))
            else:
                salvage(k, v, out, log, where)
        elif is_num(v):
            continue

def purge_node(node, log, where, notes_sink):
    """Remove score data under node; salvaged prose goes to the nearest @graph node."""
    if isinstance(node, list):
        for i, v in enumerate(node): purge_node(v, log, f"{where}[{i}]", notes_sink)
        return
    if not isinstance(node, dict): return
    for k in list(node.keys()):
        v = node[k]
        if CHANGELOG.match(k): continue                       # D3
        if CONTAINER.match(k):
            if k.endswith("bicephalousSynthesis"):
                # keep the block, purge its score keys only (its prose is a reading)
                purge_node(v, log, f"{where}/{k}", notes_sink); continue
            if isinstance(v, (int, float)) and not isinstance(v, bool):
                del node[k]; log.append(f"  del num {where}/{k}"); continue
            salv = []
            salvage(k, v, salv, log, where)
            notes_sink.extend(salv)
            del node[k]; log.append(f"  del container {where}/{k} -> {len(salv)} note(s)")
            continue
        if NUMKEY.match(k) and is_num(v):
            del node[k]; log.append(f"  del num {where}/{k}"); continue
        purge_node(v, log, f"{where}/{k}", notes_sink)

def used_keys(o, acc):
    if isinstance(o, dict):
        for k, v in o.items(): acc.add(k); used_keys(v, acc)
    elif isinstance(o, list):
        for v in o: used_keys(v, acc)
    return acc

SCORE_CTX = re.compile(r'(score|epistemicGap|asfidMean|revoiMean|scoringJustification|asfidScores|revoiScores)', re.I)

def main():
    files = [f for f in subprocess.run(["git", "-C", str(REPO), "ls-files", "instances"],
             capture_output=True, text=True).stdout.split() if re.search(r'/M0_[^/]*\.jsonld$', f)]
    report = {}
    for rel in files:
        p = REPO / rel; raw = p.read_text(encoding="utf-8"); d = json.loads(raw)
        log = []
        graph = d.get("@graph", [])
        for i, n in enumerate(graph if isinstance(graph, list) else [graph]):
            sink = []
            purge_node(n, log, f"@graph[{i}]", sink)
            if sink:
                old = n.get("skos:note")
                notes = ([] if old is None else (old if isinstance(old, list) else [old])) + sink
                n["skos:note"] = notes if len(notes) > 1 else notes[0]
                log.append(f"  +{len(sink)} skos:note on @graph[{i}]")
        # @context: drop score aliases no longer used
        body = used_keys(graph, set())
        ctxs = d["@context"] if isinstance(d["@context"], list) else [d["@context"]]
        for c in ctxs:
            if isinstance(c, dict):
                for k in list(c):
                    if SCORE_CTX.search(k) and k not in body:
                        del c[k]; log.append(f"  del @context {k}")
        if log:
            report[rel] = log
            if APPLY: p.write_text(m0fmt.dumps(d, raw), encoding="utf-8")
    for rel, log in report.items():
        print("##", rel); print("\n".join(log))
    print(f"\n{len(report)} file(s) {'changed' if APPLY else 'would change'}")

if __name__ == "__main__":
    main()
