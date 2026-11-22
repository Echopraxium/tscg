# TSCG HandOver — 2026-11-22 (evening): ontology lots A, B1, F, P pushed; next = the paper

**Date**: 2026-11-22 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4). It loads and points; it holds no authoritative
framework content. Every number below is a *pointer to re-measure at HEAD*, not a fact.
**Supersedes** in the Project: `TSCG_HandOver_2026-11-22_preprint-v7.md` (archived in
`_02_housekeeping/2026_11_22/`). Its §4 "Next" still applies, except item 3 (done here).

---

## 1. Load first — by name

- **`head-over-memory`** — counts, versions, structure: read at HEAD, never recite.
- **`tscg-article-pipeline`** — Steps 1–3 done; the next conversation runs **Step 4
  (global review)** then **Step 5 (assembly)**.
- **`tscg-ontology-diagnosis-pipeline`** — only if an ontology file is touched again.

Then read at HEAD:
1. `docs/papers/preprints/v7_sections/00_Plan.md` — the working record of the rewrite. Its
   last section, **"Ontology lots before publication (2026-11-22, evening)"**, lists
   Michel's decisions of tonight, the consequences for the paper and the remaining debt.
2. The four commit messages below (each records the decisions, the gate moves and the
   reasoner result).

---

## 2. What happened (2026-11-22, evening)

| Commit (Michel's SHAs) | Lot |
|---|---|
| `7801e6c1` | A — apex/M3 text fixes, scoring residue (text only) |
| `dc8ace3c` | B1 — Inertia, AbsorbingState → M1; TopologicalDefect and Processor duplicates removed |
| `d4cba3e6` | F — category-theory apparatus removed from M3; F amendments in M3 terms; Φ projection / Ψ grounding |
| `0635ded1` | P — m2:Potentialization removed ("jusqu'à nouvel ordre"), Activation in its place |
| (this HandOver) | `00_Plan.md` section + this file |

*Check with `git log --oneline origin/main -6`.* Gate PASS after each lot; reasoner PASSED
in the VM and confirmed by Michel on his machine (A+B1+F together, then P).

### Decisions (non-verifiable — Michel's words; full list in `00_Plan.md`)
- Combos belong to M1; Fm2 signature only; old IRIs deleted, not deprecated.
- The pole closes the whole product: "(A × D × F) | _^" — F is not polarized.
- "M3 ne peut dépendre de M2": an M3 rule never rests on an M2/M1 concept.
- The functor is "un vestige des notations tensorielles" → whole category-theory apparatus deleted.
- Φ = projection (observation), Ψ = grounding (interpretation, "avoir les pieds sur terre").
- Potentialization: redundant with Activation, removed "jusqu'à nouvel ordre".

---

## 3. Next — in this order

1. **Paper updates caused by the lots** (listed in `00_Plan.md`, "Consequences for the
   paper"): §2.5 and Appendix D (Φ/Ψ no longer natural transformations / morphisms),
   §3 (no combo left in M2), Appendix C (regenerate), Appendix G #6 (Open → Addressed),
   §9 (Harnad 1990, to verify).
2. Then the previous HandOver's §4, items 1, 2 and 4: cold review (Step 4) by a separate
   agent, assembly (Step 5), open questions for Michel.
3. Remaining ontology debt (not blocking the paper): the list at the end of `00_Plan.md`.

## 4. Guardrails
- Michel decides wording; Claude brings inventory, impact, patches (`git am`, one mbox);
  Claude never pushes. Commit identity: author Echopraxium, no Claude trailer (`CLAUDE.md` §5).
- No count recited: every number comes from a command run in the session.
- Archives untouched (`docs/papers/inputs/`, `ontology/Ref/`, dated records, v6 text).
- D1 counts **occurrences** of bare keys (not distinct names) — a correction recorded in lot P.
