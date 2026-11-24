"""Score purge, pass 3: minor version + one m3:changelog entry per changed instance
(convention of lot D1, 2026-11-16: newest first, the 3 most recent entries kept).
Usage: python purge_changelog.py <repo> <pass1_log> <pass2_tsv>
"""
import json, re, sys, subprocess, collections
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import m0fmt

REPO = Path(sys.argv[1]); P1 = sys.argv[2]; P2 = sys.argv[3]
DATE = "2026-11-25"

def counts():
    c = collections.defaultdict(collections.Counter)
    cur = None
    for line in open(P1, encoding="utf-8"):
        if line.startswith("## "):
            cur = line[3:].strip().split("/")[-1][3:-7]; continue
        if cur is None: continue
        if "del container" in line or "del num" in line: c[cur]["data"] += 1
        m = re.search(r'\+(\d+) skos:note', line)
        if m: c[cur]["notes"] += int(m.group(1))
        if "del @context" in line: c[cur]["ctx"] += 1
    for line in open(P2, encoding="utf-8"):
        inst, path, old, new = line.rstrip("\n").split("\t")
        if new in ("<deleted block>", "<deleted node>", "<deleted score>"):
            c[inst]["data" if new == "<deleted score>" or "Score" not in path else "data"] += 1
            if new == "<deleted block>" and not re.search(r'(State|Vector|_mean|reviState|asfid|revoi)', path, re.I):
                c[inst]["method"] += 1
        else:
            c[inst]["prose"] += 1
    return c

def bump(v):
    p = v.split(".")
    while len(p) < 3: p.append("0")
    return f"{p[0]}.{int(p[1]) + 1}.0"

def main():
    c = counts()
    files = subprocess.run(["git", "-C", str(REPO), "diff", "--name-only"], capture_output=True, text=True).stdout.split()
    for rel in files:
        p = REPO / rel; raw = p.read_text(encoding="utf-8"); d = json.loads(raw)
        inst = rel.split("/")[-1][3:-7]; k = c[inst]
        g = d["@graph"] if isinstance(d["@graph"], list) else [d["@graph"]]
        node = next(n for n in g if isinstance(n, dict) and "owl:versionInfo" in n and "m3:changelog" in n)
        new_v = bump(node["owl:versionInfo"]); node["owl:versionInfo"] = new_v
        parts = []
        if k["data"]: parts.append(f"{k['data']} score item(s) deleted (numeric ASFID/REVOI scores, means, state vectors, epistemic-gap values)")
        if k["ctx"]: parts.append(f"{k['ctx']} @context alias(es) of score terms deleted")
        if k["notes"]: parts.append(f"{k['notes']} qualitative justification(s) kept, without figures, as skos:note")
        if k["prose"]: parts.append(f"score figures removed from {k['prose']} text(s), the qualitative judgement kept")
        if k["method"]: parts.append(f"{k['method']} block(s) about the retired scoring method deleted")
        note = ("Score purge (preprint v7 cold review, decided by Michel 2026-11-25: \"pas de scores\"): "
                "the retired scoring family leaves this instance — " + "; ".join(parts) +
                ". Changelog history and domain quantities untouched.")
        node["m3:changelog"] = ([{"owl:versionInfo": new_v, "dcterms:date": DATE, "adms:versionNotes": note}]
                               + node["m3:changelog"])[:3]
        p.write_text(m0fmt.dumps(d, raw), encoding="utf-8")
        print(f"{inst:26} {new_v:9} {note[150:]}")

if __name__ == "__main__":
    main()
