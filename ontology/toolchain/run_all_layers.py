#!/usr/bin/env python3
"""
run_all_layers — TSCG ontology acceptance gate (M3 → M0).

Author : Echopraxium with the collaboration of Claude AI
Version: 1.1.0
Date   : 2026-07-13
Home   : ontology/toolchain/run_all_layers.py

WHY GOLDEN VALUES AND NOT PASS/FAIL
-----------------------------------
M1 has NEVER been conformant. A binary CONFORMS gate would have been red every day
for six months — so it would have been ignored, so it would have been useless. That
is exactly how the debt grew *while* the checkers "existed".

So this gate borrows the TriskeleToolchain discipline: SEPTUPLE VALIDATION with EXACT
reference values.

    163 is GREEN.  162 is RED.  164 is RED.

- **164 (or more) = REGRESSION.** Someone introduced a new defect.
- **162 (or fewer) = ALSO RED.** Either a real fix landed — in which case you LOWER the
  golden value on purpose, with `--update-golden`, and the drop is recorded — or, far
  more likely, **a validator stopped biting**: a shape lost its target, a schema was not
  found, a file was skipped. A silently shrinking error count is the most dangerous
  signal in this codebase, because it looks like progress.

The count is therefore a THERMOMETER OF THE DEBT, not a traffic light. It is allowed to
be non-zero. It is not allowed to move by accident.

THE FAILURE MODE THIS EXISTS TO CATCH
-------------------------------------
Every serious defect found on 2026-07-12/13 failed SILENTLY:

  - `m2:morphism_emergence` — a false thesis, never stated as one
  - `structuralGrammarFormulaExpanded` — half its values were empty strings, because
    there was never anything to compute
  - SHAPE 2 ↔ SHAPE 3 — 256 violations of pure noise drowning the real signal
  - `fix_imports_genesis()` — called by run(), never defined
  - `M1_Schema.shacl.ttl` (dot) vs `M1_Schema_shacl.ttl` (underscore) — --shacl found
    no grammar, validated nothing, and exited 0
  - `symbolic-system-grammar` (singular) — a whole instance category skipped
  - `M1_music` listed twice — its errors double-counted
  - a checker that WORKS in a terminal and DIES when called from this launcher, because
    a pipe flips Windows from UTF-8 to cp1252 (caught by this gate on 2026-07-13 — see
    `_utf8_env()`)

None of them crashed. None of them reported failure. They just… didn't do the work.
This script's job is to make that impossible: if a number moves, you hear about it.

USAGE
-----
    python run_all_layers.py                 # the gate
    python run_all_layers.py --verbose       # per-code breakdown
    python run_all_layers.py --update-golden # accept the current counts as the new reference
                                             # (use ONLY after a deliberate fix — it rewrites
                                             #  golden_values.json and records the delta)
    python run_all_layers.py --no-reasoner   # skip the automatic reasoner on changed files (1.10.0)
    python run_all_layers.py --reasoner      # + the OWL reasoner on EVERY M0 instance (1.7.0)
                                             #   and on every ontology file outside instances/
                                             #   changed since origin/main (1.9.0)

THE REASONER RUNS BY ITSELF (1.10.0, 2026-11-28)
------------------------------------------------
Michel, 2026-11-28: "the gate should run the reasoner by itself as soon as Java 25 is
present, instead of asking". Without --reasoner, when Java >= 25 and owlready2 are
available, the gate now reasons every governed ontology file changed since origin/main
(M3, M2, M1, M1 extensions, M0_Common AND changed M0 instances) — seconds to a minute,
only the changed files. A changed file not PASSED fails the gate, as under --reasoner.
Without Java 25 or owlready2 it falls back to the reminder (never "passed"). The full
M0 sweep stays opt-in (--reasoner, minutes). --no-reasoner skips the automatic run.

THE REASONER ON CHANGED FILES (1.9.0, 2026-11-16)
-------------------------------------------------
Until 1.8.0, --reasoner covered the M0 instances only, and the REASONER reminder listed
every changed ontology file even when the sweep had just reasoned it: the gate looked
as if it ran the reasoner everywhere, then asked Michel to run it by hand. Since 1.9.0,
--reasoner also runs it on each governed ontology file outside instances/ (M3, M2, M1,
M1 extensions, M0_Common) changed since origin/main; such a file not PASSED fails the gate (no frozen reference: a changed
ontology file must be consistent — check the same file at origin/main before blaming
the lot). The reminder lists only the files this run did NOT reason, and says so when
nothing is left to run by hand.

PATH_CHECK (1.8.0, 2026-11-15)
------------------------------
Windows does not distinguish the case of file names; Linux, GitHub raw URLs and GitHub
Pages do. A wrong case is invisible on a Windows machine and broken online. The section
PATH_CHECK (path_check.py) counts four kinds of path defect — PC1 instance-folder naming
norm (initial capital), PC2 disk vs git case, PC3 case collisions in git, PC4 a live
file citing a repository path with a wrong case — and is frozen like a layer. Seconds,
always run. The M0 reasoner sweep now takes its file list from git (`git ls-files`),
not from the disk, so that the names it freezes are the names git tracks.

TENSOR_CHECK (1.11.0, 2026-12-09)
---------------------------------
WS-0 / SC-9a (tensor purge, rank 1, Michel 2026-12-09). check_m0 C12 says only PASS or
FAIL per M0 instance; the pages, scripts and documents of the instances were measured
nowhere. TENSOR_CHECK (tensor_check.py) counts the live OCCURRENCES of the retired ⊗ —
TR1 instance JSON-LD, TR2 instance pages and scripts, TR3 instance documents, TR4 M1/M2
ontology files — history (m3:changelog, backups, dated notes) and the files that define,
detect or explain the notation excluded. Frozen like a layer; every repair shows.

M2_FORMULAS (1.12.0, 2026-12-20)
--------------------------------
WS-3 M3_Gs_Operators_upgrade, step « Parser » (WS-0 SC-11). Until now the M2 formulas
were read only by three SHACL regex shapes (G7): nothing parsed them, so typing (× takes
Gt only, + Gm only), the marks of ** and collisions were measured nowhere. check-M2/
check_M2.py parses every m2:hasStructuralGrammarFormula with grammars/m2_formula.py
(grammar: grammars/M2_formula_notation.ebnf; tokens and marks table read from M3, no
copy) and counts MF001 unparseable, MF002 typing, MF003 marks, MF005 collisions
(errors), MF004 canonical marks, MF007 polarity without polar form (warnings). Frozen
like a layer; lower ONLY by repairing formulas (« Formulas » step), never by loosening
the parser.

THE M0 REASONER SWEEP (1.7.0, 2026-11-08)
-----------------------------------------
Until 2026-11-08 the OWL consistency of the M0 corpus was measured nowhere: the first
sweep found 17/43 consistent, and every instance importing M0_Common inconsistent
because M0_Common itself was (owl:oneOf written as plain arrays). --reasoner runs
owl_reasoning_test.py on every M0 file (in parallel) and compares with the frozen
section "M0_REASONER" of golden_values.json: the COUNT of files not PASSED and their
NAMES (a repaired file and a newly broken one would leave the count unchanged).
It needs Java >= 25 (owlready2's bundled Jena): without it, --reasoner reports
"RUNNER FAILED: not run" — never "passed". Without --reasoner the sweep is skipped
and the gate says so; the verdict then covers the other counters only. Opt-in because
it takes minutes, not seconds.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from collections import Counter
from datetime import date
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from tscg_paths import REPO_ROOT, ONTOLOGY_DIR, TOOLCHAIN_DIR, verify_layout  # noqa: E402
import path_check  # noqa: E402
import tensor_check  # noqa: E402
sys.path.insert(0, str(Path(__file__).resolve().parent / "check-M2"))
import check_M2  # noqa: E402

__version__ = "1.12.0"  # 2026-12-20: M2_FORMULAS section (check-M2/check_M2.py, the M2 formula parser) (1.12.0); 2026-12-17: MarkDomainShape (lot « Gs ») mapped to G7 (1.11.1); 2026-12-09: TENSOR_CHECK section (SC-9a, live ⊗ occurrences in instances and M1/M2) (1.11.0); 2026-11-29: a reasoner ERROR is retried alone, and its cause is shown (1.10.2); 1.10.1 2026-11-28: untracked new ontology files count as changed (1.10.1); the reasoner runs BY ITSELF on the changed ontology files when Java >= 25 and owlready2 are present (--no-reasoner to skip); 1.9.0 2026-11-16: --reasoner also on the changed files outside instances/, reminder lists only the files not reasoned; 1.8.0 2026-11-15: PATH_CHECK, reasoner file list from git; 1.7.0 M0 reasoner sweep; 1.6.0 reasoner reminder; 1.5.0 K0 engine plane, G8

GOLDEN_FILE = TOOLCHAIN_DIR / "golden_values.json"

# ---------------------------------------------------------------------------
# Reference values — measured on the real repository, 2026-07-13, after SC-1.
#
# NOT measured on a sandbox reconstruction: an earlier estimate of 126 was made on a
# partial corpus and was WRONG (it lacked BusinessModeling, Music, MapTerritory_Optics).
# Only the repo counts.
# ---------------------------------------------------------------------------
# FALLBACK ONLY: used when golden_values.json is missing. A frozen snapshot dated
# 2026-07-13 (see "_measured"), NOT the live reference — the live values are in
# golden_values.json. Its counts are deliberately left as measured that day.
DEFAULT_GOLDEN = {
    "_measured": "2026-07-13, real repository, after SC-1",
    "M3": {
        "status": "NOT_INSTRUMENTED",
        "note": "No M3 checker exists. An M3_Schema.shacl.ttl dated 2026-07-03 is cited "
                "by older notes but is NOT in the repository (checked 2026-10-03). TODO (WS-5).",
    },
    "M2": {
        "status": "NOT_INSTRUMENTED",
        "note": "No M2 checker exists. TODO (WS-5): see "
                "ontology/docs/_01_Worksite/WS-5/WS-5_M3M2_Instrumentation_Scoping.md.",
    },
    "M1": {
        "status": "INSTRUMENTED",
        "files": 16,
        "errors": 163,
        "warnings": 3,
        "shacl_violations": 502,
        "by_code": {
            "DCC006": 127,   # monoidal operator inside a signature  → SC-6 (the bulk)
            "DCC010": 18,    # Fm1m2's first argument is not a registered Domain
            "EXP001": 12,    # retired m1:structuralGrammarFormulaExpanded (D8)
            "GCC009": 4,     # guard after an Fm2 signature
            "DCC009": 1,     # guard after an Fm1m2 signature
            "DCC008": 1,     # wrong arity  (Amplifier: nested parens + the invented `Ft`)
            "CTX001": 3,     # WARNINGS, not errors — by_code counts every code emitted,
                             # warnings included. Leaving them out of the golden set made
                             # the gate fail against a reference that was itself incomplete.
        },
        "note": "This is the SC-6 BACKLOG, measured. It is expected to be non-zero. "
                "Lower it only by actually repairing formulas — never by loosening a shape.",
    },
    "M0": {
        "status": "INSTRUMENTED",
        "note": "check_m0_instances.py runs; golden counts not yet captured. "
                "Run --update-golden once, review the numbers, then trust them.",
    },
}


REQUIRED_PACKAGES = ("rdflib", "pyshacl", "pyld")   # see requirements.txt


def missing_packages() -> list:
    """Python packages the checkers need but cannot import. The gate still runs (the
    counts then FAIL), but it says WHY first: on 2026-10-06 a missing pyld showed up
    only as 'D7 +6' — correct, but a riddle. Name the cause, then show the evidence."""
    import importlib.util
    return [p for p in REQUIRED_PACKAGES if importlib.util.find_spec(p) is None]


def load_golden() -> dict:
    if GOLDEN_FILE.exists():
        return json.loads(GOLDEN_FILE.read_text(encoding="utf-8"))
    return DEFAULT_GOLDEN


def save_golden(g: dict) -> None:
    GOLDEN_FILE.write_text(json.dumps(g, indent=2, ensure_ascii=False), encoding="utf-8")


# ---------------------------------------------------------------------------
# Runners
# ---------------------------------------------------------------------------


def _utf8_env() -> dict:
    """
    Force UTF-8 on the CHILD process's stdout.

    Windows only: when a script writes to a TERMINAL, Python uses the console encoding
    (UTF-8 on a modern terminal). When it writes to a PIPE — which is exactly what
    subprocess.run(capture_output=True) creates — Python falls back to the ANSI code page,
    cp1252. The checkers print '⊗', 'ℹ️', '≥'… none of which exist in cp1252, so they die
    with UnicodeEncodeError.

    The perverse consequence: `python check_M1.py` works perfectly, and the SAME command
    called from this launcher crashes. A checker that works alone and dies when invoked is
    a checker that reports zero errors inside a gate — which is precisely the class of
    silent failure this gate exists to catch. (It DID catch it, on 2026-07-13, which is the
    only reason you are reading this comment.)
    """
    env = os.environ.copy()
    env["PYTHONIOENCODING"] = "utf-8"
    env["PYTHONUTF8"] = "1"
    return env


def run_m1() -> dict | None:
    """Run check_M1 in dry-run and parse its output. Never let a crash pass as a pass."""
    script = TOOLCHAIN_DIR / "check-M1" / "check_M1.py"
    if not script.exists():
        return {"_error": f"check_M1.py not found at {script}"}

    proc = subprocess.run(
        [sys.executable, str(script), "--dry-run", "--shacl", "--no-color"],
        capture_output=True, text=True, cwd=script.parent,
        env=_utf8_env(), encoding="utf-8", errors="replace",
    )
    out = proc.stdout + proc.stderr

    # A traceback means the checker died. A dead checker reports zero errors, which
    # would otherwise look like a clean run. Fail loudly.
    if "Traceback" in out:
        return {"_error": "check_M1.py CRASHED — a crashed validator reports no errors, "
                          "which looks exactly like success.\n" + out[-800:]}

    import re
    files = errors = warnings = None
    for line in out.splitlines():
        if "SUMMARY:" not in line:
            continue
        m = re.search(r"(\d+)\s+files?\s*\|\s*(\d+)\s+errors?\s*\|\s*(\d+)\s+warnings?", line)
        if m:
            files, errors, warnings = (int(m.group(i)) for i in (1, 2, 3))

    if errors is None:
        return {"_error": "could not parse check_M1 SUMMARY line — the format changed, "
                          "or the run produced no summary at all."}

    by_code = Counter(re.findall(r"\[((?:GCC|DCC|EXP|CTX|ONT|FRBDN|NS|ENC|JSON)\d+[a-z]?)\]", out))

    # SHACL violations are reported PER FILE ("SHACL: 46 violations") and are NOT part
    # of check_M1's own error count. Tracking only `errors` left the gate blind to half
    # the signal: on 2026-07-14, M1_CoreConcepts went from UNREASONABLE to Pellet-clean,
    # and the dashboard said "nothing changed". A counter blind to half its subject is
    # exactly the failure mode this gate exists to prevent — so count them separately.
    shacl = sum(int(m) for m in re.findall(r"SHACL:\s*(\d+)\s+violations?", out))

    return {"files": files, "errors": errors, "warnings": warnings,
            "shacl_violations": shacl, "by_code": dict(by_code)}


# M3 and M2 are measured by the WS-5 validator engine (one script, all planes):
# document plane D1–D7 (--doc), cross-file graph checks G1b/G5/G6 (--ext), SHACL
# grammars registered per layer (--shacl: structural G1–G4, SC-2 G7 on M2).
# Severity -> gate counters:
#   errors           = ERROR findings that are not SHACL results (D2–D7, G1b, G5, G6,
#                      plus any engine fault: SRC-000, D0, EXT-000, SHACL-000)
#   warnings         = WARNING findings (D1 bare-key occurrences, SHACL-BLIND)
#   shacl_violations = SHACL-V (one per sh:ValidationResult, never per text line)
#   by_code          = every non-zero code, SHACL results mapped to their G id; INFO
#                      advisories are not counted.
_SHAPE_TO_G = {
    "OntologyHeaderShape": "G1", "TermDocumentationShape": "G2",
    "NoLiteralAxiomObjectShape": "G3", "IriOnlyObjectShape": "G3",
    "ChangelogEntryShape": "G4",
    "MonoidalFormulaShape": "G7", "NoTeXSerialisationShape": "G7", "MarkDomainShape": "G7",
}


def run_engine(layer: str, shacl: bool = True) -> dict:
    """Run the validator engine on ONE layer (working copy). A crash, a missing report
    or a report without the expected sections is a FAIL, never a pass. shacl=False is
    the M1/M0 'engine' section (lot K0): their SHACL is counted by check_M1/check_m0."""
    import tempfile
    script = TOOLCHAIN_DIR / "validator" / "tscg_validator.py"
    if not script.exists():
        return {"_error": f"tscg_validator.py not found at {script}"}
    with tempfile.TemporaryDirectory() as tmp:
        report = Path(tmp) / f"{layer}.json"
        proc = subprocess.run(
            [sys.executable, str(script), "--source", "local", "--layers", layer,
             "--doc", "--ext"] + (["--shacl"] if shacl else []) + ["--report", str(report)],
            capture_output=True, text=True, cwd=script.parent,
            env=_utf8_env(), encoding="utf-8", errors="replace")
        out = proc.stdout + proc.stderr
        if "Traceback" in out:
            return {"_error": f"tscg_validator.py CRASHED on {layer} — a crashed validator "
                              "reports no errors, which looks exactly like success.\n"
                              + out[-800:]}
        if not report.exists():
            return {"_error": f"tscg_validator.py wrote no report for {layer} "
                              f"(exit {proc.returncode}).\n" + out[-800:]}
        data = json.loads(report.read_text(encoding="utf-8"))

    if data.get("doc_occurrences") is None or data.get("ext") is None \
            or (shacl and not data.get("shacl")):
        return {"_error": f"engine report for {layer} lacks a DOC / EXT / SHACL section: "
                          "a plane did not run."}
    findings = data.get("findings", [])
    if data["ext"].get("g8_declared_properties") is None:
        return {"_error": f"engine report for {layer}: G8 did not run (no declaration "
                          "corpus) — a check that did not run reports nothing."}
    by_code: Counter = Counter()
    errors = warnings = shacl = 0
    for f in findings:
        sev, cid = f.get("severity"), f.get("id", "?")
        if sev == "INFO":
            continue
        n = int(f.get("count", 1))
        if cid == "SHACL-V":
            shacl += 1
            by_code[_SHAPE_TO_G.get(f.get("shape", ""), "SHACL:" + f.get("shape", "?"))] += 1
            continue
        by_code[cid] += n
        if sev == "ERROR":
            errors += n
        else:
            warnings += n
    return {"files": len(data.get("files", [])), "errors": errors, "warnings": warnings,
            "shacl_violations": shacl, "by_code": dict(sorted(by_code.items()))}


def run_m0() -> dict | None:
    script = TOOLCHAIN_DIR / "check-M0" / "check_m0_instances.py"
    if not script.exists():
        return {"_error": f"check_m0_instances.py not found at {script}"}
    proc = subprocess.run([sys.executable, str(script)],
                          capture_output=True, text=True, cwd=script.parent,
                          env=_utf8_env(), encoding="utf-8", errors="replace")
    out = proc.stdout + proc.stderr
    if "Traceback" in out:
        return {"_error": "check_m0_instances.py CRASHED — a crashed validator reports "
                          "no failures, which looks exactly like success.\n" + out[-800:]}

    import re
    # RESULTS: [OK] 18 PASS  [WN] 0 WARN  [XX] 25 FAIL  (total: 43)
    m = re.search(r"RESULTS:.*?(\d+)\s+PASS.*?(\d+)\s+WARN.*?(\d+)\s+FAIL.*?total:\s*(\d+)",
                  out, re.DOTALL)
    if not m:
        return {"_error": "could not parse check_m0 RESULTS line — the format changed, "
                          "or the run produced no summary at all."}
    n_pass, n_warn, n_fail, files = (int(m.group(i)) for i in (1, 2, 3, 4))

    # Per-check FAIL breakdown:  [C02] m0: = M0_Common#: 22 FAIL(s)
    by_code = {code: int(n)
               for code, n in re.findall(r"\[(C\d+)\][^\n]*?:\s*(\d+)\s+FAIL", out)}

    # Mirror M1: SHACL is tracked separately from the structural checks. C15 is the
    # M0 SHACL check; `errors` is the sum of the NON-SHACL check failures. A crashed
    # or format-changed checker was already caught above, so zero here means clean.
    shacl = by_code.get("C15", 0)
    errors = sum(v for k, v in by_code.items() if k != "C15")

    return {"files": files, "errors": errors, "warnings": n_warn,
            "shacl_violations": shacl, "pass": n_pass, "fail": n_fail,
            "by_code": by_code}


# ---------------------------------------------------------------------------
# Comparison
# ---------------------------------------------------------------------------

def _enable_ansi() -> bool:
    """
    Return True if ANSI colour codes will actually RENDER.

    On Windows, cmd.exe only interprets ANSI escapes when "Virtual Terminal
    processing" is enabled on the console handle — which it is not, by default, in
    older cmd.exe. Emitting escapes anyway prints literal garbage:

        ←[31m≠←[0m CTX001   3   0

    …which is strictly WORSE than no colour: the marker column becomes unreadable
    exactly where the eye is supposed to land. So: try to switch VT on; if that
    fails, or if stdout is a pipe/file rather than a terminal, fall back to plain
    ASCII markers. A gate whose output cannot be read is a gate that will not be run.
    """
    if not sys.stdout.isatty():
        return False
    if os.name != "nt":
        return True
    try:
        import ctypes
        k = ctypes.windll.kernel32
        h = k.GetStdHandle(-11)                     # STD_OUTPUT_HANDLE
        mode = ctypes.c_ulong()
        if not k.GetConsoleMode(h, ctypes.byref(mode)):
            return False
        # 0x0004 = ENABLE_VIRTUAL_TERMINAL_PROCESSING
        return bool(k.SetConsoleMode(h, mode.value | 0x0004))
    except Exception:
        return False


_COLOR = _enable_ansi() and "--no-color" not in sys.argv

if _COLOR:
    C_OK, C_BAD, C_WARN, C_DIM, C_END = "\033[32m", "\033[31m", "\033[33m", "\033[2m", "\033[0m"
    M_OK, M_BAD = "OK", "!!"
else:
    C_OK = C_BAD = C_WARN = C_DIM = C_END = ""
    M_OK, M_BAD = "OK", "!!"


def compare(layer: str, actual: dict, golden: dict, verbose: bool) -> bool:
    print(f"\n── {layer} " + "─" * (50 - len(layer)))

    g = golden.get(layer, {})
    if g.get("status") == "NOT_INSTRUMENTED":
        print(f"  {C_WARN}[--] NOT INSTRUMENTED{C_END} — {g.get('note', '')}")
        print(f"  {C_DIM}   An un-instrumented layer is not a passing layer. It is an "
              f"unmeasured one.{C_END}")
        return True  # not a failure, but never reported as a success either

    if actual is None or "_error" in (actual or {}):
        print(f"  {C_BAD}[{M_BAD}] RUNNER FAILED{C_END}")
        print("   " + (actual or {}).get("_error", "unknown"))
        return False

    ok = True
    if not any(k in g for k in ("files", "errors", "warnings", "shacl_violations")):
        # 1.8.0: an instrumented section with nothing frozen used to compare NOTHING and
        # pass. Measured but not frozen is not a pass.
        print(f"  {C_BAD}[{M_BAD}] NOT FROZEN yet: measured "
              f"{ {k: v for k, v in actual.items() if not k.startswith('_')} } — review, "
              f"then --update-golden.{C_END}")
        return False
    for key in ("files", "errors", "warnings", "shacl_violations"):
        exp, got = g.get(key), actual.get(key)
        if exp is None or got is None:
            continue
        if got == exp:
            print(f"  {C_OK}[{M_OK}] {key:<9} {got:>4}{C_END}")
        elif got > exp:
            print(f"  {C_BAD}[{M_BAD}] {key:<9} {got:>4}   expected {exp}   "
                  f"(+{got - exp}) — REGRESSION: a new defect was introduced.{C_END}")
            ok = False
        else:
            print(f"  {C_BAD}[{M_BAD}] {key:<9} {got:>4}   expected {exp}   "
                  f"({got - exp}) — the count DROPPED.{C_END}")
            print(f"     {C_WARN}Either you repaired something on purpose (then run "
                  f"--update-golden), or a validator STOPPED BITING.{C_END}")
            print(f"     {C_DIM}A silently shrinking error count is the most dangerous "
                  f"signal in this repo: it looks like progress.{C_END}")
            ok = False

    exp_codes = g.get("by_code", {})
    got_codes = actual.get("by_code", {})
    if exp_codes and (verbose or exp_codes != got_codes):
        print(f"\n       {'code':<9} {'got':>5} {'golden':>7}")
        for code in sorted(set(exp_codes) | set(got_codes)):
            e, a = exp_codes.get(code, 0), got_codes.get(code, 0)
            if e == a:
                print(f"  {C_OK}[{M_OK}]{C_END} {code:<9} {a:>5} {e:>7}")
            else:
                print(f"  {C_BAD}[{M_BAD}]{C_END} {code:<9} {a:>5} {e:>7}"
                      f"   <-- MISMATCH ({a - e:+d})")
        if exp_codes != got_codes:
            ok = False

    eng_got = actual.get("engine")
    if eng_got is not None:
        eng_exp = g.get("engine")
        print(f"\n  engine plane (doc + ext, lot K0) {'code':<9} {'got':>6} {'golden':>7}")
        if eng_exp is None:
            print(f"  {C_BAD}[{M_BAD}] engine section NOT FROZEN yet: measured but no "
                  f"reference — review the counts, then --update-golden.{C_END}")
            ok = False
        exp_c = (eng_exp or {}).get("by_code", {})
        got_c = eng_got.get("by_code", {})
        for code in sorted(set(exp_c) | set(got_c)):
            e, a = exp_c.get(code, 0), got_c.get(code, 0)
            if e == a and eng_exp is not None:
                print(f"  {C_OK}[{M_OK}]{C_END} {'':<31} {code:<9} {a:>6} {e:>7}")
            else:
                print(f"  {C_BAD}[{M_BAD}]{C_END} {'':<31} {code:<9} {a:>6} {e:>7}"
                      + (f"   <-- MISMATCH ({a - e:+d})" if eng_exp is not None else ""))
                ok = False

    if g.get("note"):
        print(f"\n  {C_DIM}{g['note']}{C_END}")
    return ok


def changed_ontology_files() -> list | None:
    """Governed ontology files changed since the upstream branch (origin/main): the
    commits not pushed yet + the working copy. None when git cannot tell."""
    def git(*a):
        p = subprocess.run(["git", *a], cwd=REPO_ROOT, capture_output=True, text=True,
                           encoding="utf-8", errors="replace")
        return p.stdout.strip() if p.returncode == 0 else None
    base = git("merge-base", "HEAD", "origin/main") or git("rev-parse", "HEAD")
    if not base:
        return None
    out = git("diff", "--name-only", base)
    if out is None:
        return None
    # 1.10.1: a NEW ontology file not yet committed (untracked) is a changed file too;
    # `git diff` alone does not list it, so a brand-new instance escaped the reasoner.
    untracked = git("ls-files", "--others", "--exclude-standard")
    if untracked:
        out = out + "\n" + untracked
    import re
    gov = re.compile(r"^(ontology/M[0-3]_[^/]+\.jsonld|ontology/M1_extensions/[^/]+/M1_[^/]+\.jsonld"
                     r"|instances/.+/M0_[^/]+\.jsonld)$")
    return sorted({p for p in out.splitlines() if gov.match(p) and (REPO_ROOT / p).exists()})


def reasoner_reminder(covered: dict | None = None) -> None:
    """Michel, 2026-11-01: the gate must ASK him to run the reasoner himself on the
    ontology files changed by the lot. The reasoner needs Java 25. 1.9.0: `covered` holds
    the files --reasoner already reasoned in this run (path -> status); only the others
    are listed. This reminder never changes the gate's verdict."""
    covered = covered or {}
    changed = changed_ontology_files()
    files = None if changed is None else [p for p in changed if p not in covered]
    print("\n" + "-" * 62)
    if files is None:
        print(f"  {C_WARN}REASONER — could not tell which ontology files changed (git). "
              f"Michel: if this lot touched an ontology file, run the reasoner on it.{C_END}")
    elif not changed:
        print(f"  {C_DIM}REASONER — no ontology file changed since origin/main: nothing "
              f"to reason.{C_END}")
    elif not files:
        bad = sum(v != "PASSED" for p, v in covered.items() if p in changed)
        colour = C_OK if not bad else C_BAD
        print(f"  {colour}REASONER — the {len(changed)} ontology file(s) changed since origin/main "
              f"were all reasoned in this run ({len(changed) - bad} PASSED, "
              f"{bad} not PASSED: see the two reasoner sections above). Nothing to run by "
              f"hand.{C_END}")
    else:
        print(f"  {C_WARN}REASONER — Michel, please run it before pushing "
              f"({len(files)} of {len(changed)} changed ontology file(s) not reasoned in this run):{C_END}")
        print(f"  {C_DIM}   Either all at once: python ontology/toolchain/run_all_layers.py --reasoner"
              f"   — or one by one:{C_END}")
        for p in files:
            print(f"     python ontology/toolchain/owl_reasoning_test/owl_reasoning_test.py --file {p}")
        print(f"  {C_DIM}   Expected: consistent, no unsatisfiable class. Report the result in "
              f"the conversation. 'UnsupportedClassVersionError … 69.0' = Java older than 25 "
              f"(environment, not ontology): not run, never 'passed'.{C_END}")
    print("-" * 62)


def java_major() -> int | None:
    try:
        p = subprocess.run(["java", "-version"], capture_output=True, text=True)
    except OSError:
        return None
    import re
    m = re.search(r'version "(\d+)', p.stderr + p.stdout)
    return int(m.group(1)) if m else None


def run_m0_reasoner(workers: int = 6) -> tuple:
    """The OWL reasoner on every M0 file. Status per file: PASSED, FAILED (inconsistent
    or unsatisfiable class), or ERROR (the reasoner could not run on it)."""
    major = java_major()
    if major is None or major < 25:
        return {"_error": f"not run: Java {major or 'absent'} — the reasoner needs Java >= 25 "
                          f"(owlready2's bundled Jena). Not run is never 'passed'."}, {}
    # 1.8.0: the file list comes from git, so the frozen names are the names git tracks.
    # Listing the DISK (rglob) froze "yggdrasil" on Linux and found "Yggdrasil" on
    # Windows: the same file reported twice under two names (2026-11-15).
    try:
        import fnmatch
        files = sorted(f for f in path_check.git_files(REPO_ROOT)
                       if f.startswith("instances/") and fnmatch.fnmatch(f.rsplit("/", 1)[-1], "M0_*.jsonld")
                       and (REPO_ROOT / f).exists())
    except RuntimeError:
        files = sorted(str(p.relative_to(REPO_ROOT)).replace(os.sep, "/")
                       for p in (REPO_ROOT / "instances").rglob("M0_*.jsonld"))
    status = reason_files(files, workers)
    bad = {k: v for k, v in sorted(status.items()) if v != "PASSED"}
    summary = {"files": len(files), "not_passed": len(bad),
               "failed": sum(v == "FAILED" for v in bad.values()),
               "error": sum(v == "ERROR" for v in bad.values()),
               "files_not_passed": bad}
    return summary, status


def reason_one(rel: str) -> tuple:
    """owl_reasoning_test.py on one file: PASSED, FAILED (inconsistent or unsatisfiable
    class) or ERROR (the reasoner could not run on it)."""
    script = TOOLCHAIN_DIR / "owl_reasoning_test" / "owl_reasoning_test.py"
    try:
        p = subprocess.run([sys.executable, str(script), "--file", rel], cwd=REPO_ROOT,
                           capture_output=True, text=True, env=_utf8_env(),
                           encoding="utf-8", errors="replace", timeout=600)
        out = p.stdout + p.stderr
    except subprocess.TimeoutExpired:
        REASONER_CAUSES[rel] = "timeout (600 s)"
        return rel, "ERROR"
    if "Status" in out and "PASSED" in out.split("Status", 1)[1][:120]:
        return rel, "PASSED"
    if "Status" in out and "FAILED" in out.split("Status", 1)[1][:120]:
        return rel, "FAILED"
    lines = [l.strip() for l in out.splitlines() if l.strip() and not l.strip().startswith("java ")]
    import re as _re
    hits = [l for l in lines if _re.search(r"(?i)error|exception|could not|❌|traceback", l)]
    pick = (hits or lines)[-2:]
    REASONER_CAUSES[rel] = (f"exit {p.returncode}: " + " | ".join(x[:150] for x in pick)) if pick else f"exit {p.returncode}, no output"
    return rel, "ERROR"


# 1.10.2: why a file ended in ERROR (last lines of the reasoner's output), shown by the gate.
REASONER_CAUSES: dict = {}


def reason_files(files: list, workers: int = 6) -> dict:
    """Parallel run, then (1.10.2) every ERROR is retried ALONE, once. Michel's Windows
    machine, 2026-11-29: the first batch of 6 parallel runs ended in ERROR (each Pellet JVM
    starts with -Xmx2000M), while each of those files PASSED when reasoned alone. A file
    that is still ERROR when run alone is a real ERROR (e.g. M0_Yggdrasil); a retry never
    turns an ERROR into PASSED unless the file really passes on its own."""
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=workers) as ex:
        status = dict(ex.map(reason_one, files))
    for rel in [r for r, v in status.items() if v == "ERROR"]:
        REASONER_CAUSES.pop(rel, None)
        status[rel] = reason_one(rel)[1]
    return status


def run_changed_reasoner(include_instances: bool = False) -> dict:
    """1.9.0: the reasoner on the governed ontology files changed since origin/main outside
    instances/ (M3, M2, M1, M1 extensions, M0_Common): the M0 instances are the sweep's. Java checked by the caller (run_m0_reasoner).
    1.10.0: include_instances=True (automatic run, no sweep) also reasons the changed M0 instances."""
    changed = changed_ontology_files() or []
    return reason_files([p for p in changed if include_instances or not p.startswith("instances/")])


def reasoner_available() -> str | None:
    """1.10.0: None when the reasoner can run here (Java >= 25 and owlready2), otherwise
    the reason it cannot — the automatic run then falls back to the reminder."""
    major = java_major()
    if major is None or major < 25:
        return f"Java {major or 'absent'} (the reasoner needs Java >= 25)"
    import importlib.util
    if importlib.util.find_spec("owlready2") is None:
        return "owlready2 not installed (python -m pip install owlready2)"
    return None


def compare_changed_reasoner(status: dict | None, auto: bool = False) -> bool:
    if auto:
        print("\n── Changed ontology files (reasoner, automatic) " + "─" * 15)
    else:
        print("\n── Changed files outside instances/ (--reasoner) " + "─" * 14)
    if status is None:
        print(f"  {C_DIM}[--] not run (Java >= 25 and owlready2 absent, or --no-reasoner).{C_END}")
        return True
    if "_error" in status:
        print(f"  {C_BAD}[{M_BAD}] RUNNER FAILED{C_END} — {status['_error']}")
        return False
    if not status:
        where = "" if auto else " outside instances/"
        print(f"  {C_DIM}[--] no ontology file{where} changed since origin/main.{C_END}")
        return True
    ok = True
    for k, v in sorted(status.items()):
        if v == "PASSED":
            print(f"  {C_OK}[{M_OK}] PASSED{C_END} {k}")
        else:
            ok = False
            print(f"  {C_BAD}[{M_BAD}] {v:<6}{C_END} {k}")
            if k in REASONER_CAUSES:
                print(f"         cause: {REASONER_CAUSES[k]}")
    if not ok:
        print(f"  {C_DIM}A changed ontology file must be consistent. Baseline before blame: "
              f"run the same file at origin/main (git stash) — a failure already there is "
              f"pre-existing, not this lot's.{C_END}")
    return ok


def compare_reasoner(actual: dict | None, golden: dict) -> bool:
    print("\n── M0 reasoner sweep (--reasoner) " + "─" * 28)
    if actual is None:
        print(f"  {C_DIM}[--] not run (add --reasoner; needs Java >= 25). The verdict below "
              f"does not cover the OWL consistency of M0.{C_END}")
        return True
    if "_error" in actual:
        print(f"  {C_BAD}[{M_BAD}] RUNNER FAILED{C_END} — {actual['_error']}")
        return False
    g = golden.get("M0_REASONER")
    if g is None:
        print(f"  {C_BAD}[{M_BAD}] NOT FROZEN yet: {actual['not_passed']} of {actual['files']} "
              f"files not PASSED — review, then --reasoner --update-golden.{C_END}")
        for k, v in actual["files_not_passed"].items():
            print(f"     {v:<6} {k}")
        return False
    ok = True
    for key in ("files", "not_passed", "failed", "error"):
        e, a = g.get(key), actual.get(key)
        if e == a:
            print(f"  {C_OK}[{M_OK}] {key:<10} {a:>4}{C_END}")
        else:
            print(f"  {C_BAD}[{M_BAD}] {key:<10} {a:>4}   expected {e}   ({a - e:+d}){C_END}")
            ok = False
    eg, ag = g.get("files_not_passed", {}), actual["files_not_passed"]
    if eg != ag:
        ok = False
        for k in sorted(set(eg) | set(ag)):
            if eg.get(k) != ag.get(k):
                print(f"  {C_BAD}[{M_BAD}]{C_END} {k}: {eg.get(k, 'PASSED')} -> {ag.get(k, 'PASSED')}")
                if k in REASONER_CAUSES:
                    print(f"         cause: {REASONER_CAUSES[k]}")
    return ok


def main() -> int:
    ap = argparse.ArgumentParser(description="TSCG ontology acceptance gate (M3 → M0)")
    ap.add_argument("--verbose", "-v", action="store_true", help="per-code breakdown")
    ap.add_argument("--no-color", action="store_true",
                    help="plain output (auto-detected, but forceable — e.g. for CI logs)")
    ap.add_argument("--update-golden", action="store_true",
                    help="accept the CURRENT counts as the new reference (deliberate fixes only)")
    ap.add_argument("--reasoner", action="store_true",
                    help="also run the OWL reasoner on every M0 instance and on the ontology "
                         "files outside instances/ changed since origin/main (Java >= 25, minutes)")
    ap.add_argument("--no-reasoner", action="store_true",
                    help="do not run the reasoner automatically on the changed ontology files "
                         "(1.10.0: it runs by itself when Java >= 25 and owlready2 are present)")
    args = ap.parse_args()

    print("=" * 62)
    print(f"  TSCG — run_all_layers v{__version__}   ({date.today()})")
    print(f"  repo: {REPO_ROOT}")
    print("=" * 62)

    # A missing REQUIRED compartment silently removes a whole populated category from
    # the counts — fatal. A missing OPTIONAL one (planned, never populated) skips nothing.
    # Blocking on the latter would make the gate cry wolf, and a gate that cries wolf is a
    # gate people learn to ignore.
    layout = verify_layout()
    if layout["blocking"]:
        print(f"\n{C_BAD}[!!] A REQUIRED instance compartment is missing — the totals below "
              f"would NOT be comprehensive. Fix the layout before trusting any number.{C_END}")
        return 2

    missing = missing_packages()
    if missing:
        print(f"\n{C_BAD}[!!] Missing Python package(s): {', '.join(missing)}.{C_END}")
        # Install with THIS interpreter: a bare `pip` may belong to another Python
        # (2026-10-06: pip -> Python 3.12, python -> Python 3.14; pyld "already
        # satisfied" in the wrong one).
        req = TOOLCHAIN_DIR / "requirements.txt"
        print(f"     Python running the gate: {sys.executable}")
        print(f'     Install them for THIS Python:  "{sys.executable}" -m pip install -r "{req}"')
        print(f"     {C_DIM}The gate runs anyway and WILL FAIL: the checks that need these "
              f"packages report 'not run', never 'passed'.{C_END}")

    golden = load_golden()
    results = {"M3": run_engine("M3"), "M2": run_engine("M2"),
               "M1": run_m1(), "M0": run_m0()}
    # Lot K0 (2026-11-01): M1 and M0 are counted by their own checkers, which never
    # see the document plane (D1 bare keys, D7 strict JSON-LD) nor the cross-file
    # graph checks (G5/G6, G8 phantom predicates). Freeze the engine's view of them
    # as a SEPARATE section, so the existing counters keep their meaning.
    for layer in ("M1", "M0"):
        res = results.get(layer)
        if res and "_error" not in res:
            eng = run_engine(layer, shacl=False)
            if "_error" in eng:
                results[layer] = eng
            else:
                res["engine"] = {k: eng[k] for k in ("errors", "warnings", "by_code")}

    results["PATH_CHECK"] = path_check.run()
    results["TENSOR_CHECK"] = tensor_check.run()
    results["M2_FORMULAS"] = check_M2.run()

    ok = True
    for layer in ("M3", "M2", "M2_FORMULAS", "M1", "M0", "PATH_CHECK", "TENSOR_CHECK"):
        layer_ok = compare(layer, results.get(layer), golden, args.verbose)
        ok &= layer_ok
        fs = (results.get(layer) or {}).get("_findings")
        if fs and (args.verbose or not layer_ok):
            print(f"\n  findings ({len(fs)}):")
            for code, where, what in fs:
                print(f"     [{code}] {where}: {what}")
    reasoner, covered, changed_status = None, {}, None
    auto = False
    if args.reasoner:
        reasoner, covered = run_m0_reasoner()
        if "_error" not in reasoner:
            changed_status = run_changed_reasoner()
            covered = {**covered, **changed_status}
        else:
            changed_status = {"_error": reasoner["_error"]}
    elif not args.no_reasoner and reasoner_available() is None:
        # 1.10.0 (Michel, 2026-11-28): the reasoner runs by itself on the changed files.
        auto = True
        changed_status = run_changed_reasoner(include_instances=True)
        covered = dict(changed_status)
    ok &= compare_reasoner(reasoner, golden)
    ok &= compare_changed_reasoner(changed_status, auto=auto)

    if args.update_golden:
        # ⚠ Capture EVERY tracked counter, not a hand-written subset. On 2026-07-14 this
        # list read ("files", "errors", "warnings") — it omitted `shacl_violations`, so
        # the 502 → 476 drop was NOT recorded anywhere. The one mechanism whose entire
        # purpose is to make a lowered reference REVIEWABLE quietly failed to review it.
        # A gate that forgets why a number went down is a gate that has stopped working.
        TRACKED = ("files", "errors", "warnings", "shacl_violations")
        for layer, res in results.items():
            if res and "_error" not in res and golden.get(layer, {}).get("status") == "INSTRUMENTED":
                old = {k: golden[layer].get(k) for k in TRACKED if k in golden[layer]}
                new = {k: v for k, v in res.items() if not k.startswith("_")}
                deltas = {k: f"{old[k]} -> {new[k]}" for k in TRACKED
                          if k in old and k in new and old[k] != new[k]}
                codes_moved = golden[layer].get("by_code", {}) != new.get("by_code", {})
                old_eng = golden[layer].get("engine") or {}
                new_eng = new.get("engine") or {}
                if new_eng and old_eng.get("by_code") != new_eng.get("by_code"):
                    oc, nc = old_eng.get("by_code", {}), new_eng.get("by_code", {})
                    for c in sorted(set(oc) | set(nc)):
                        if oc.get(c, 0) != nc.get(c, 0):
                            deltas[f"engine.{c}"] = (f"{oc.get(c, 0)} -> {nc.get(c, 0)}"
                                                     if old_eng else f"first capture {nc[c]}")
                if old and not deltas and not codes_moved:
                    # Nothing moved: keep this layer's _previous/_delta, which record the
                    # LAST REAL change. Rewriting them with "no change" erased that history.
                    continue
                if not old:
                    deltas = "first capture"
                golden[layer].update(new)
                golden[layer]["_previous"] = old or None
                golden[layer]["_delta"] = deltas or "by_code only"
                golden[layer]["_updated"] = str(date.today())
                if deltas:
                    print(f"\n  {C_WARN}[!!] {layer}: {deltas}{C_END}")
                    print(f"     {C_DIM}Recorded under '_previous' and '_delta'. WRITE DOWN WHY, "
                          f"in the commit message.{C_END}")
        if reasoner and "_error" not in reasoner:
            old = golden.get("M0_REASONER")
            if old != {**(old or {}), **reasoner} or old is None:
                golden["M0_REASONER"] = {**reasoner,
                    "_previous": {k: v for k, v in (old or {}).items() if not k.startswith("_")} or None,
                    "_updated": str(date.today())}
                print(f"\n  {C_WARN}[!!] M0_REASONER frozen: {reasoner['not_passed']} of "
                      f"{reasoner['files']} not PASSED. WRITE DOWN WHY, in the commit message.{C_END}")
        golden["_measured"] = f"{date.today()}, real repository (--update-golden)"
        save_golden(golden)
        reasoner_reminder(covered)
        print(f"\n{C_WARN}[!!] Golden values REWRITTEN → {GOLDEN_FILE}{C_END}")
        print(f"   {C_DIM}The previous values are kept under '_previous'. Commit this file: "
              f"a lowered reference must be a reviewable, deliberate act — never a side "
              f"effect.{C_END}")
        return 0

    reasoner_reminder(covered)
    print("\n" + "=" * 62)
    if ok:
        print(f"  {C_OK}GATE: PASS{C_END} — counts match the reference.")
        print(f"  {C_DIM}Non-zero errors are EXPECTED: that is the measured SC-6 backlog, "
              f"not a failure.{C_END}")
    else:
        print(f"  {C_BAD}GATE: FAIL{C_END} — a count moved. Read the direction of the move:")
        print(f"  {C_DIM}up = new defect · down = a fix (then --update-golden) OR a "
              f"validator that stopped working.{C_END}")
    print("=" * 62)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
