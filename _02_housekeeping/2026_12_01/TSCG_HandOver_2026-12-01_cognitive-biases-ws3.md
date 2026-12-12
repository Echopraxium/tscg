# TSCG HandOver — 2026-12-01: CognitiveBiases (Step 2) → WS-3 debt unstacked (GS-7, F10, M3 F/D)

**Date**: 2026-12-01 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4). It loads and points; it holds no authoritative
framework content. Every number below is a *pointer to re-measure at HEAD*, not a fact.
Does not supersede the 2026-11-29 HandOvers (trading workbench, Volume Landscape: other threads).

---

## 1. Load first — by name

- **`head-over-memory`** — counts, versions, structure: read at HEAD, never recite.
- **`tscg-instance-pipeline`** — the CognitiveBiases poclet is at the end of Step 2.
- **`tscg-ontology-diagnosis-pipeline`** — as soon as an ontology file is touched.
- **`tscg-m2-candidate-filter`** — if a concept is proposed as "missing".

Then read at HEAD:
1. `ontology/docs/_01_Worksite/WS-3/M2_Formulas_Review_with_Gs_README.md` (v1.5.0):
   GS-7, F9, F10, and **§8 "Open front opened 2026-12-01"** (Memory / Processor / Transducer).
2. `instances/poclets/CognitiveBiases/M0_CognitiveBiases_analysis.md` (Step 2 analysis).
3. The five commit messages below.

---

## 2. What happened

| Commit | Content |
|---|---|
| Poclet CognitiveBiases: Step 2 analysis | 30 classic biases, TSCG signatures (stage / M2 operator / polarity / frame), 8 clusters + `Feedback Loop` transversal |
| WS-3 GS-7 | `Representation = It × St \| R \| Ss`, perspective `map` kept; Appendix C regenerated |
| WS-3 F10 | `m2:perspective` declared (was a G8 phantom predicate), M2 16.49.0 |
| M3 EagleEye 2.24.0 | F = inter-system, D = intra-system (rdfs:comment) |
| Golden values | M2 errors 148 → 147 (G8 147 → 146) |

*Check with `git log --oneline origin/main -6`.* Gate PASS; reasoner PASSED on M2 and M3
(Michel's machine, `--reasoner`).

### Decisions (non-verifiable — Michel's words)
- **Method**: unstack technical debt *through use cases* (ontological / epistemological):
  an instance is the trigger that attests the residue (WS-3 rule 7.1). Pulling the thread
  is the point, not a drift.
- **Representation**: "a structure carrying information, made encodable (R), which thereby
  gains a symbolic value (Ss)"; read `((It × St) | R) | Ss`. K removed: "what is represented
  is not necessarily knowledge".
- **Perspective**: "the Territory served as raw material to build the Representation, but the
  Representation is on the Map side". The formula gives the ingredients; the perspective
  gives the side the concept stands on. No separate `ingredients` property (would duplicate
  the formula).
- **F / D**: F = transfer between systems (inter); D = change of state variables (intra).
  Processor needs both, coupled.
- **Memory** is a system, not a function (write / read = functions, cf. `m2:Coding`); it is
  the **output or input of a Transducer** (the MIDI file between two transductions), not a
  subclass of it.
- **Transducer**: "a Processor is temporal too" → Transducer receives D.
- Bias poclet: ~30 classic biases; bottom-up signatures.

---

## 3. Next — candidates (Michel picks)

1. **Memory** — `∫(D−F)dτ` is outside the grammar. Provisional candidate `St × It | T`
   (not decided). Open: relation for "Memory is input of a Transducer" (no declared property;
   `m2:generates` covers the write side). Needed by the bias family "what to remember"
   (sunk cost, hindsight, peak–end).
2. **Processor** — `| T` or not (grain of processing). Consequence for its subtree via rule A.
3. **Transducer** — add D; find the distinguishing factor X ("change of form preserving a
   Pattern, with possible loss of Signature"); until then its core equals Processor's.
4. **CognitiveBiases** — fold the corrected signatures (anchoring → `Convergence`
   per GS-3; loss aversion → `Threshold` + `Amplification`; observer cluster read through
   GS-5 components O / Im / K / It × A) into the analysis, then Step 3.
5. Not blocking: **F9** (Ss used with `×` in Code, Relation, Signature, Language);
   **F10** rest (`hybrid` vs `dual`; five `map` concepts with a pure Territory formula);
   `m2:allowedValues` is also a phantom predicate; Appendix C intro sentence
   ("before the Gs review of WS-3") to reword.

## 4. Guardrails
- Michel decides formulas and wording; Claude brings residues, collision checks (R3,
  M2 + M1_Core + all M1 extensions), objections, patches (one mbox, `git am`).
- Commit identity: author Echopraxium, **no Claude trailer** (`CLAUDE.md` §5; `.githooks`
  refuses it on `git am`).
- No count recited: every number comes from a command run in the session.
- `cmd` on Michel's machine: no heredoc — give commit messages as a file (`git commit -F`).
