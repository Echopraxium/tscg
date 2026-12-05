# TSCG HandOver — 2026-12-05: score purge, cold-review points B1–B5 pushed; next = D5 lot 2

**Date**: 2026-12-05 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4). It loads and points; it holds no authoritative
framework content. Every number below is a *pointer to re-measure at HEAD*, not a fact.
**Supersedes** in the Project: `TSCG_HandOver_2026-11-22_ontology-lots.md` (archived in
`_02_housekeeping/2026_11_22/`). Other HandOvers in the Project (2026-11-29 trading /
volume landscape, 2026-12-01 cognitive biases / WS-3) belong to other workstreams: untouched.

---

## 1. Load first — by name

- **`head-over-memory`** — counts, versions, structure: read at HEAD, never recite.
- **`tscg-article-pipeline`** — the preprint v7 is in Step 4 (global review); Step 5
  (assembly) waits for D5 (below).
- **`tscg-ontology-diagnosis-pipeline`** — lot 3 touches the M0 descriptions of three tools.

Then read at HEAD:
1. `docs/papers/preprints/v7_sections/00_Plan.md` — the working record. Its last sections,
   **"Blocking points, one by one"** and **"D5 — no score left anywhere"**, hold every
   decision of Michel (his words) since 2026-11-25 and the lot plan.
2. The commit messages `git log --oneline 6cf6e4d1..d7b342e0` (8 commits): each records
   its decisions, gate moves and reasoner result.
3. `ontology/docs/_01_Worksite/WS-15/ScorePurge_2026-11-25/` — the record of the purge
   (scripts, pass-1 log, review table of every text changed).

---

## 2. What happened (2026-11-25 → 2026-12-05)

| Commit (pushed) | Content |
|---|---|
| `f2d58803` | check-M2 shapes 0.1.1: stale RUNNER header (comments only) |
| `a47e2c91` | check_m0 1.9.0: C16 sees `@context` aliases of deprecated score terms (hidden debt revealed, frozen) |
| `70f2d950` | Score purge: the scoring family leaves 38 M0 instances + the instance template (D1–D6) |
| `f9005ca0` | Paper: B1 (what the gate checks on M2 formulas), B2 (§5.1 on the purge) |
| `12f0f4ea` | Paper: B4 (Tropism ⊂ Behavior; divisibility as a test), counts after WS-3 |
| `53655097` | Paper: B5 (the gate is kept by discipline; "Enforcing the gate" in §7.5) |
| `6fc9e381` | Paper: Bachelard brought forward (§8, §2.1), Husserl (1913) referenced for K |
| `d7b342e0` | D5 lot 1: old copies deleted; PyGame scripts with an HTML page deleted; FourLegs tidied |

Gate PASS with `--reasoner` after each, in the VM and on Michel's machine (2026-12-05).
The one reasoner not-PASSED file is `M0_Yggdrasil` (ERROR, frozen, pre-existing).

### Decisions (non-verifiable — Michel's words; full list in `00_Plan.md`)
- "pas de scores" / "Plus de scores ASFID/REVOI": no score anywhere — **D5 before publication**.
- Q1 (a): the "Scores" tab of the HTML simulations is removed (bars, δ₁ badges, numeric
  comparisons); a qualitative "Reading" tab may come later (template, shared shell).
- Q4 (a): the scoring function leaves TscgPocletMiner, TscgOntologyExplorer,
  TscgOntologyAPIServer; their M0 descriptions follow.
- "Pas de hook 'gate' pour l'instant mais à noter dans les pistes d'amélioration" (done, §7.5).
- WellsFargo (Case Study): **not cited in the paper until Tei Brown agrees** (he submitted it).

---

## 3. Next — in this order

1. **D5 lot 2 — HTML simulations without scores.** Inventory at HEAD (do not trust a list):
   every `*.html` / `*.js` under `instances/`, `lib/`, `cli_tools/` and the root `index.html`
   with a Scores tab, ASFID/REVOI bars, `epistemicGap` / δ₁ / spectral class, or numeric
   comparisons with other poclets (43 files matched a broad pattern on 2026-12-05). Includes
   the shared shell `tscg-shell.js` (3 copies, one in `instances/poclets/_00_template/`) and
   the gallery (`index.html` + `cli_tools/regenerate_simulation_gallery/generate_index.js`).
   Check every page changed: headless screenshot + console errors (Playwright in the VM).
2. **D5 lot 3 — the three tools** + their M0 descriptions (gate + reasoner). Ask Michel first:
   PocletMiner round 3 — deleted, or turned into a qualitative reading?
3. **D5 lot 4 — the rest**: the 3 PyGame scripts kept in `lib/simulation/FourLegs/` (score
   panels out, headless start test), the RAG corpus builders (py + js), `diagnose_scores.py`,
   `modernize_m0.py`, `tscg_migration.py`, `m2_sparql_analysis.py`, the two UserGuide
   samples, the skill `tscg-create-instance-simulation` (Scores tab in its standard layout).
   Then §5.1 of the paper: drop "Some simulations and tools still read or display…".
4. **Step 5 — assembly** of the preprint (placeholders `[month]`, `[sha]`, `[v]`, every SHA
   aligned on the final HEAD, changelog), then a new HandOver.

## 4. Guardrails
- Michel decides wording and semantics; Claude brings inventory, impact, patches (one mbox,
  `git am`); Claude never pushes. Commit identity: author Echopraxium, no Claude trailer.
- `main` moves between sessions (other workstreams): `git fetch` first; rebase and
  **re-measure** `golden_values.json` (never merge it by hand). Michel's clone may hold
  unpushed commits: `git log --oneline origin/main..HEAD` on his side before `git am`.
- No count recited: every number comes from a command run in the session.
- Archives untouched (`docs/papers/inputs/`, `ontology/Ref/`, dated records, changelogs).
- Gate debt noted (not repaired): in the default mode (automatic reasoner on changed files)
  a changed instance whose ERROR is frozen (Yggdrasil) fails the gate; `--reasoner` passes.
