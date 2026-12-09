# TSCG HandOver — 2026-12-09: preprint v7 — D5 lots 1–3 done, §3 aligned on WS-3; next = D5 lot 4

**Date**: 2026-12-09 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4). It loads and points; it holds no authoritative
framework content. Every number below is a *pointer to re-measure at HEAD*, not a fact.
**Supersedes** in the Project: `TSCG_HandOver_2026-12-05_D5-no-scores.md` (archived in
`_02_housekeeping/2026_12_05/`; its "next = lot 2" is done). The other HandOvers in the
Project (trading, volume landscape, cognitive biases / WS-3, named constants / WS-3 Processor
cluster) belong to other workstreams: untouched.

---

## 1. Load first — by name

- **`head-over-memory`** — read at HEAD, never recite.
- **`tscg-article-pipeline`** — preprint v7: Step 4 (global review) done except D5;
  Step 5 (assembly) waits for D5 lot 4.
- **`tscg-ontology-diagnosis-pipeline`** — only if lot 4 touches an ontology file.

Then read at HEAD:
1. `docs/papers/preprints/v7_sections/00_Plan.md` — sections **"D5 — no score left
   anywhere"**, **"D5 — decisions of 2026-12-05"** and **"§3 after WS-3 GS-8/9/10 and the R4
   reversal (2026-12-09)"**: Michel's decisions, in his words, and the lot-4 scope.
2. `git log --oneline 541cf57e..origin/main` — the D5 lots 2–3 (another conversation,
   2026-12-05) and the §3 commit of 2026-12-09.

---

## 2. State

| D5 lot | State |
|---|---|
| 1 — old copies, doubled PyGame scripts, FourLegs | done (`d7b342e0`) |
| 2 — HTML simulations, shell, template, gallery without scores | done (2026-12-05, 3 commits) |
| 3 — TscgOntologyExplorer, TscgOntologyAPIServer | done (2026-12-05); TscgPocletMiner out of scope ("en standby, sera remplacé par InstanceBuilder") |
| **4 — the rest** | **next** |

Paper: §3 aligned on WS-3 (2026-12-09, "une signature partagée deviendrait une dette
mesurée, en voie de résorption par WS-3"): shared signatures are debt; counts re-measured at
`e06273d9`; stale combo examples (Hysteresis, Inertia) replaced. WS-3 keeps moving (Processor
cluster, see the named-constants HandOver): re-measure §3 again at assembly.

## 3. Next — D5 lot 4 (scope in `00_Plan.md`, re-inventory at HEAD)

- the 3 PyGame scripts kept in `lib/simulation/FourLegs/` (score panels out; headless start test);
- the RAG corpus builders (py + js), `diagnose_scores.py`, `modernize_m0.py`,
  `tscg_migration.py`, `m2_sparql_analysis.py`, the two UserGuide samples;
- the skill `tscg-create-instance-simulation` (Scores tab in its standard layout);
- **51 instance READMEs** still carrying scores (the gallery republishes them) and the other
  instance documents with δ₁ figures (Ptoe analysis / install guide / Step3 summary, Canopy
  Jetpack note);
- CoreHypotheses: δ₁ as a *measure* out ("retirer δ₁ partout"; the *concept* without scalar
  may stay; measured gaps replaced by the "out of the model" arbitration by at least one
  human observer — `LayerCake_Models_The_Kit.md` §6);
- **ask Michel first**: TriskeleToolchain specification — opcodes IF_EQ / IF_NE on "δ₁ ≈ 0"
  and COHERE "Compute δ₁": keep, rename or remove?
- `m0:dominance` (ButterflyMetamorphosis) is KEPT for now (standby poclet).
Then §5.1 of the paper: drop "Some simulations and tools still read or display…".

## 4. Then — Step 5, assembly
Placeholders `[month]`, `[sha]`, `[v]`; every SHA and count re-measured on the final HEAD;
changelog; WellsFargo still NOT cited until Tei Brown agrees (his review of 2026-12-05 is in
`WellsFargo 1.1.0`; the agreement to be cited is a separate question for Michel).

## 5. Guardrails
- Michel decides wording and semantics; Claude brings inventory, impact, patches (one mbox,
  `git am`); Claude never pushes. Author Echopraxium, no Claude trailer.
- `main` moves between sessions: `git fetch` first; rebase; **re-measure** golden values,
  never merge them. On Michel's side, `git log --oneline origin/main..HEAD` before `git am`
  (unpushed local commits blocked an apply on 2026-12-05).
- No count recited; archives, dated records and changelogs untouched.
