"""Score purge, pass 2: D2 prose rewrites and method blocks (Michel, 2026-11-25).

- Blocks whose subject is the retired scoring method are deleted (Michel: "Supprimer
  les blocs"): REVOI meta-validation, criticalForREVOI, future REVOI tests, state
  vectors, snake_case score fields, the local m0.thermostat:epistemicGap declaration.
- A dict whose values are all numbers and whose keys are type letters is score data.
- Score figures are removed from prose (D2); domain quantities are kept.
- Descriptions of the TSCG tools' own features are kept (Michel: "Garder").
- Changelogs are untouched (D3).
Writes a review table (before -> after) as TSV on stdout.
Usage: python purge_pass2.py <repo> [--apply]
"""
import json, re, sys, subprocess
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import m0fmt

REPO = Path(sys.argv[1]); APPLY = "--apply" in sys.argv

DEL_KEY = re.compile(r'^(?:[\w.]+:)?(revioMetaValidation|criticalForREVOI|revioFutureTests|stateVector|'
                     r'revoi_vector|asfid_vector|revoi_mean|asfid_mean|revio_mean|asfid_gap|delta_theta|'
                     r'revioState|revoiState|revioValidated|bicephalousValidated|revioRobustness|'
                     r'epistemicGapFormula|spectralClass|focalClass|scoringStatus|reviStateVector|'
                     r'territory_ASFID_mean|map_REVOI_mean)$')
SALVAGE_KEY = re.compile(r'^(?:[\w.]+:)?(epistemic_gap)$')
TYPEKEYS = {"A", "S", "F", "I", "It", "D", "R", "E", "V", "O", "Im", "mean", "total", "exposure",
            "tpack", "fire", "rgb"}
DEL_NODE_IDS = {"m0.thermostat:epistemicGap"}
CHANGELOG = re.compile(r'^(?:[\w.]+:)?(changelog|versionNotes|changes)$')
TOOLS = {"TscgPocletMiner", "TscgOntologyExplorer"}      # kept as they describe the software

NUM = r'(?:0\.\d+|1\.0+)'   # a score: a value in [0, 1] written with decimals
RULES = [
    # "ORIVE_mean = 0.88 → Excellent Map quality" / "REVOI_mean = 0.94 -> EXCEPTIONAL…"
    (re.compile(r'\b(?:ORIVE|REVOI|ASFID)_mean\s*=\s*' + NUM + r'\s*(?:→|->)\s*'), ''),
    (re.compile(r'\s*[-—–]?\s*\b(?:ORIVE|REVOI|ASFID)_mean\s*=\s*' + NUM + r'(?:\s*\([^)]*\))?\.?'), ''),
    # "Score 0.95 — " / "Score 0.95." / "Score 0.70 reflects" / "Score not 1.0 because"
    (re.compile(r'\bScore ' + NUM + r'\s*(?:—|-)\s*'), ''),
    (re.compile(r'\s*\bScore ' + NUM + r'\.(?=\s|$)'), ''),
    (re.compile(r'\bScore (?:not )?' + NUM + r'(?: not (?:1\.0|higher))?\s+because\s+'), 'Limit: '),
    (re.compile(r'\bScore ' + NUM + r'\s+reflects'), 'This reflects'),
    # "(ASFID: 0.95, REVOI: 0.84 provisional)" / "(REVOI=0.84)" / "(0.87/0.86)" / "(0.86)"
    (re.compile(r'\s*\((?:ASFID|REVOI|ORIVE)[^()]*?' + NUM + r'[^()]*\)'), ''),
    (re.compile(r'\s*\((?:' + NUM + r'/)+' + NUM + r'\)'), ''),
    (re.compile(r'(\b(?:ASFID|REVOI)\b[^()]{0,30}?)\s*\(' + NUM + r'\)'), r'\1'),
    # "ASFID mean = 0.76, REVOI mean = 0.87, Epistemic Gap deltaTheta = 0.24."
    (re.compile(r'\s*(?:ASFID|REVOI)\s+mean\s*=?\s*' + NUM + r'[,.;]?'), ''),
    (re.compile(r'\s*(?:Epistemic Gap\s*)?(?:deltaTheta|delta1|δ₁?)\s*(?:=|≈)\s*' + NUM + r'(?:\s*\([^)]*\))?[,.;]?'), ''),
    (re.compile(r'\s*\(δ\s*=\s*' + NUM + r'\)'), ''),
    (re.compile(r'\s*(?:SpectralClass|FocalClass):\s*\w+(?:\s*\([^)]*\))?\.?'), ''),
    # a bare score in parentheses after a name: "Fire Triangle (0.85)"
    (re.compile(r'(?<=[a-z]) \(' + NUM + r'\)(?=[\s,.;:]|$)'), ''),   # applied only in SCOREVOC strings
    # "A(0.95), S(0.98)" -> "A, S"
    (re.compile(r'\b(A|S|F|I|It|D|R|E|V|O|Im)\(' + NUM + r'\)'), r'\1'),
    # "S × R: 0.92 (structure…)" -> "S × R (structure…)"
    (re.compile(r'(\b[A-Z][a-z]? × [A-Z][a-z]?):\s*' + NUM), r'\1'),
    # "REVOI scores V=0.95, O=0.90" -> "REVOI reading of V and O" handled manually; generic "X=0.9"
    (re.compile(r'\b(?:ASFID|REVOI)\s*=\s*' + NUM + r'\s*(?:>|<)\s*(?:ASFID|REVOI)\s*=\s*' + NUM), ''),
    (re.compile(r'\s*\((?:ASFID|REVOI)\s*=\s*' + NUM + r'(?:,\s*(?:ASFID|REVOI)\s*=\s*' + NUM + r')?\)'), ''),
    (re.compile(r'\s*\((?:minimal |small )?epistemic gap\)?\s*\(?' + NUM + r'\)'), ''),
]
# hand rewrites (substring, applied before the rules): (instance, old, new)
MANUAL_SUB = [
    ("Ptoe", "δ₁ ≈ 0.057 places Ptoe", "\x00"),                       # whole note: a spectral class
    ("FourStrokeEngine", "Territory ASFID: (0.85, 0.90, 0.95, 0.80, 0.85)", ""),
    ("FourStrokeEngine", "Gap δ=0.132 = EXCELLENT alignment", "EXCELLENT alignment"),
    ("Kidneys", "Excellent ASFID/REVOI scores (0.87/0.86) with minimal epistemic gap (0.01) validate well-understood biological processor",
                "Minimal epistemic gap: a well-understood biological processor"),
    ("TPACK", "REVOI_mean = 0.94 -> EXCEPTIONAL Map quality (surpasses RGB 0.92, Exposure Triangle 0.92)", "EXCEPTIONAL Map quality"),
    ("TPACK", " Fact it didn't strengthens V score.", " That it did not fail strengthens verifiability."),
    ("TPACK", " High V score earned.", " Verifiability earned."),
    ("World2DProjection", "spectralClass = Liminal (0.15 <= delta1 < 0.30): a substantial", "A substantial"),
    ("ComplexChemicalSynapse", "deltaTheta = ||ASFID_mean - REVOI_mean|| = |0.76 - 0.87| = 0.11 → normalized gap 0.24", ""),
    ("Thermostat", "Scores. Territory: F and D are highest", "Territory: F and D are highest"),
    ("Thermostat", "asfidMean 0.85, revoiMean 0.83, epistemicGap 0.014: Coherent. ", ""),
    ("TscgCanopyGraphVizProto", "V (Verifiability) — Lowest score, honestly:", "V (Verifiability) — The weakest point, honestly:"),
    ("TscgCanopyGraphVizProto", "; corpus properties (epistemicGap, asfidMean, revoiMean) would be more meaningful drivers.", "."),
    ("Bmc", " SpectralClass: Coherent (δ₁=0.033). FocalClass: SlightlyHyperopic (SFE=0.811) — the BMC is a map-dominant framework:", " The BMC is a map-dominant framework:"),
    ("Bmc", "δ₁=0.031 (Coherent class, deep interior). The BMC's slight REVOI dominance (REVOI=0.874 > ASFID=0.830) reflects", "The BMC's slight Map dominance reflects"),
    ("PlateTectonics", "Highest score — 7 major", "The best-mapped dimension — 7 major"),
    ("PlateTectonics", " Slightly below 1.0: Wilson cycle attractors", " Limit: Wilson cycle attractors"),
    ("ButterflyMetamorphosis", "instantiated by this poclet with dominance scores.", "instantiated by this poclet."),
    ("TVTestPattern", " and a Map quality metric (epistemic gap δ).", " and a Map-side reading (the epistemic gap)."),
    ("TVTestPattern", " (REVOI scores V=0.95, O=0.90)", ""),
    ("TVTestPattern", "V⊗O belongs to REVOI poclet scoring, NOT", "V⊗O belongs to the REVOI reading of a poclet, NOT"),
    ("Transistor", "Excellent REVOI (0.86) reflects", "An excellent Map, reflecting"),
    ("TVTestPattern", "V exceptionally high (0.95):", "V exceptionally high:"),
    ("TVTestPattern", "A is exceptionally high (0.95):", "A is exceptionally high:"),
    ("RGB_Additive", "Exceptional Map - Near-perfect ORIVE scores. RGB", "Exceptional Map. RGB"),
    ("Counterpoint", "VALIDATED — ASFID: 0.886, REVOI: 0.870, delta1: 0.016 (Coherent). First", "VALIDATED — First"),
    ("Ptoe", "The table achieves exceptional scores across all REVOI dimensions: near-perfect Representability (R=0.95) via universal chemical notation, high Evolvability (E=0.80) demonstrated by 55 element additions since 1869, exceptional Verifiability (V=0.95) through spectroscopic/chemical tests, strong Observability (O=0.90) of most element properties, and high Interoperability (I=0.85)",
             "The table is strong on every REVOI dimension: Representability via universal chemical notation, Evolvability demonstrated by 55 element additions since 1869, Verifiability through spectroscopic/chemical tests, Observability of most element properties, and Interoperability"),
    ("TriskeleToolchain", "δ₁ epistemic gap — measures alignment between", "epistemic gap — the alignment between"),
]
# hand deletions of method blocks (instance, key) — Michel: "Supprimer les blocs"
DEL_PATH_KEYS = {("TPACK", "revioVersusAsfid"), ("TPACK", "representabilityDominance"),
                 ("TPACK", "implication"), ("TPACK", "hypothesis"), ("ComplexChemicalSynapse", "category"),
                 ("ComplexChemicalSynapse", "formula")}

def tidy(s):
    s = re.sub(r'\s{2,}', ' ', s)
    s = re.sub(r'\s+([,.;:)])', r'\1', s)
    s = re.sub(r'\(\s*\)', '', s)
    s = re.sub(r'([.;,])\s*\1', r'\1', s)
    s = re.sub(r'^[\s,.;:—–-]+', '', s)
    s = re.sub(r'([.!?]\s+)([a-z])', lambda m: m.group(1) + m.group(2).upper(), s)
    s = re.sub(r'(\bMap)\s+(?=[A-Z][a-z])', r'\1. ', s)   # "Excellent Map Four-modes" -> "Excellent Map. Four-modes"
    s = s.strip()
    return s

SCOREVOC = re.compile(r'(REVOI|ASFID|ORIVE|\bMap\b|epistemic|score|Triangle)', re.I)
PAREN_RULE = len(RULES)  # index set below

def rewrite(text, inst=None):
    new = text
    for (i, o, n) in MANUAL_SUB:
        if i == inst and o in new:
            new = new.replace(o, n)
    if "\x00" in new or new.strip() == "":
        return ""
    for idx, (rx, rep) in enumerate(RULES):
        if rx.pattern.startswith('(?<=[a-z]) \\(') and not SCOREVOC.search(new):
            continue
        new = rx.sub(rep, new)
    if new != text:
        new = tidy(new)
        if new and new[0].islower():
            new = new[0].upper() + new[1:]
    return new

def is_num(v):
    if isinstance(v, (int, float)) and not isinstance(v, bool): return True
    if isinstance(v, dict) and set(v) <= {"@value", "@type"} and "@value" in v:
        try: float(v["@value"]); return True
        except (TypeError, ValueError): return False
    if isinstance(v, str):
        try: float(v); return True
        except ValueError: return False
    return False

def numeric_score_dict(v):
    return (isinstance(v, dict) and v and all(is_num(x) for x in v.values())
            and set(k.split(":")[-1] for k in v) <= TYPEKEYS)

def method_block(inst, path, k):
    """Hand-picked blocks whose subject is the retired scoring method."""
    if inst == "TPACK":
        if k in ("revioVersusAsfid", "representabilityDominance"): return "criticalInsights" in path
        if k == "implication": return path.endswith("tpackAsMapOfMap")
        if k == "hypothesis": return path.endswith("revioAnalysis") or "revioFutureTests" in path
    if inst == "ComplexChemicalSynapse" and k in ("formula", "category"):
        return path.endswith("epistemic_gap")
    return False

def walk(o, inst, path, rows):
    if isinstance(o, list):
        for i, v in enumerate(o):
            if isinstance(v, str):
                n = rewrite(v, inst) if inst not in TOOLS else v
                if n != v:
                    rows.append((inst, f"{path}[{i}]", v, n)); o[i] = n
            else:
                walk(v, inst, f"{path}[{i}]", rows)
        o[:] = [v for v in o if v is not None and v != ""]
        return
    if not isinstance(o, dict): return
    for k in list(o):
        v = o[k]
        if CHANGELOG.match(k): continue
        if (k in TYPEKEYS and is_num(v) and re.search(r'(State|asfid|revoi|revi)[^/]*$', path, re.I)):
            rows.append((inst, f"{path}/{k}", json.dumps(v), "<deleted score>")); del o[k]; continue
        if DEL_KEY.match(k) or numeric_score_dict(v) or method_block(inst, path, k):
            rows.append((inst, f"{path}/{k}", json.dumps(v, ensure_ascii=False)[:300], "<deleted block>"))
            del o[k]; continue
        if isinstance(v, str):
            n = rewrite(v, inst) if inst not in TOOLS else v
            if n != v:
                rows.append((inst, f"{path}/{k}", v, n if n else "<deleted: empty>"))
                if n: o[k] = n
                else: del o[k]
            continue
        walk(v, inst, f"{path}/{k}", rows)
        if isinstance(o.get(k), (dict, list)) and not o[k]:
            del o[k]

def main():
    files = [f for f in subprocess.run(["git", "-C", str(REPO), "ls-files", "instances"],
             capture_output=True, text=True).stdout.split() if re.search(r'/M0_[^/]*\.jsonld$', f)]
    rows = []
    for rel in files:
        p = REPO / rel; raw = p.read_text(encoding="utf-8"); d = json.loads(raw)
        inst = rel.split("/")[-1][3:-7]
        before = len(rows)
        g = d.get("@graph", [])
        if isinstance(g, list):
            for node in [n for n in g if isinstance(n, dict) and n.get("@id") in DEL_NODE_IDS]:
                rows.append((inst, f"@graph/{node['@id']}", "local property declaration", "<deleted node>"))
                g.remove(node)
        walk(g, inst, "@graph", rows)
        if len(rows) > before and APPLY:
            p.write_text(m0fmt.dumps(d, raw), encoding="utf-8")
    for r in rows:
        print("\t".join(x.replace("\t", " ").replace("\n", " ") for x in r))

if __name__ == "__main__":
    main()
