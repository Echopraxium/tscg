# TSCG HandOver — 2026-12-09 (evening): D5 lot 4 under way · SC-9 (tensor purge) rank 1, SC-9a done, SC-9b piloted

**Date**: 2026-12-09 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4). It loads and points; it holds no authoritative
framework content. Every number below is a *pointer to re-measure at HEAD*, not a fact.
**Supersedes** in the Project: `TSCG_HandOver_2026-12-09_preprint-v7_D5-lot4.md` (archived in
`_02_housekeeping/2026_12_09/`). The other HandOvers in the Project (trading, volume landscape,
cognitive biases / WS-3, named constants / WS-3 Processor cluster) belong to other workstreams:
untouched.

---

## 1. Load first — by name

- **`head-over-memory`** — read at HEAD, never recite.
- **`tscg-article-pipeline`** — preprint v7, D5 lot 4 then Step 5 (assembly).
- **`tscg-ontology-diagnosis-pipeline`** — every lot touching an ontology file or the gate
  (SC-9c, any instance JSON-LD).
- **`tscg-create-instance-simulation`** — SC-9b on the simulation pages.

Then read at HEAD:
1. `docs/papers/preprints/v7_sections/00_Plan.md` — "D5 — decisions of 2026-12-05" and the
   2026-12-09 bullets under it (TriskeleToolchain answer, m0:dominance removed, the README rule).
2. `ontology/docs/_01_Worksite/worksite.yaml` — WS-0 / **SC-9** (rank 1): sub-lots, gauge,
   Michel's decisions in its note.
3. `ontology/toolchain/golden_values.json` — section **TENSOR_CHECK** (`_delta_reason*`).
4. `git log --oneline 2ae1fc88..origin/main` — today's commits.

---

## 2. State

| Item | State |
|---|---|
| D5 lot 4 — TriskeleToolchain δ₁ opcodes | done: both transcripts kept, "historical" banner (opcodes never implemented; ISA v0.2.0) |
| Preprint abstract | "a subset of knowledge fields (scope yet to be determined by potential users and contributors)" — Michel's wording |
| D5 lot 4 — instance READMEs | **pilot done** (Kidneys, ButterflyMetamorphosis, ColorSynthesis RGB); **Michel's verdict on the pilot still awaited**, then the rest |
| `m0:dominance` | removed (ButterflyMetamorphosis, IChing; READMEs, Butterfly simulation). Michel: "une sorte de score scalaire arbitraire et sans légitimité" |
| SC-9a — instrument | done: `tensor_check.py` + gate section TENSOR_CHECK (occurrences, TR1–TR4); check_m0 C12 skips `m3:changelog`; tests `check-M0/test_check_m0_c12.py` |
| SC-9b — simulations | **ColorSynthesis piloted** (static + Electron): formulas read from M2 on main at load time; polar pair shown as the array `[f1, f2]`; "(not in M2 at HEAD)" when absent |

Michel's rules of the day (his words in `00_Plan.md` / `worksite.yaml`):
- "aucun score ne peut être auto-évalué, pas même sous forme texte" — degree words grading a
  dimension and the framework validating itself through its instances go with the figures.
- "formule injectée depuis HEAD" — a page keeps no copy of a GenericConcept formula.
- A polar pair is shown "comme un tableau [...] avec 2 valeurs" — never joined by a glyph
  (a `·` was refused: it reads as an operator outside Gt / Gm / Gs).
- TscgPocletMiner stays in SC-9 scope: "il servira de point de départ pour son successeur,
  c.-à-d. InstanceBuilder".

---

## 3. Open questions for Michel

1. Verdict on the README pilot, incl. rewording "validates GenericConcept X" → "instantiates";
   then the ~54 remaining READMEs (re-measure the list at HEAD; the gallery `index.html` embeds
   them: regenerate with `generate_index.js --site-url https://echopraxium.github.io/tscg`).
2. `m2:Filter` (CMY) and `m2:Optimization` (CMYK) are declared nowhere (M2 nor M1): repoint or drop.
3. Go for the M2 loader on the other pages with a Concepts tab (list them at HEAD with
   `python ontology/toolchain/tensor_check.py`, code TR2) and in `_00_template`.

## 4. Next

- D5 lot 4 rest (scope in `00_Plan.md`): READMEs, other instance documents (incl.
  `butterfly_metamorphosis_executive_summary.md`, Transistor README), FourLegs scripts, the
  scripts and samples, the skill's Scores tab, CoreHypotheses (δ₁ as a measure out); then §5.1.
- SC-9b on the remaining pages; SC-9c (M0 JSON-LD, C12) and SC-9d (markdown) may follow the
  publication.
- Step 5 assembly of the preprint (placeholders, SHAs and counts re-measured on the final HEAD;
  WellsFargo still not cited until Tei Brown agrees).

## 5. Guardrails

- Michel decides wording and semantics; Claude brings inventory, impact, patches (one mbox,
  `git am -3`: already-applied patches say "No changes -- Patch already applied" → `--skip`).
  Claude never pushes. Author Echopraxium, no Claude trailer.
- `main` moves between sessions: `git fetch` first; **re-measure** golden values, never merge them.
- Every counter that drops is checked against the debt-honesty rule before `--update-golden`,
  with its reason written in `golden_values.json`.
- No count recited; archives, dated records and changelogs untouched.
