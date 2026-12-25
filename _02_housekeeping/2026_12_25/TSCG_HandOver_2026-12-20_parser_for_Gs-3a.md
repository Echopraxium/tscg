# TSCG — HandOver 2026-12-20 → resume « preprint 7 - suite 9 » (lot Gs-3a)

**Date**: 2026-12-20 14:46 · **Author**: Echopraxium with the collaboration of Claude AI
**From**: conversation « M3 language / axiomatics » (2026-12-20). **To**: « preprint 7 - suite 9 - Lot Gs-3a notation TSCG ».
Pointers and session state only — framework facts are read at HEAD (head-over-memory).

## 1. Load first — by name
- `head-over-memory`
- `tscg-ontology-diagnosis-pipeline`

## 2. State
- **Pushed by Michel (2026-12-20 15:46)**: `main` = `547bdcd` (golden freeze) on `b503f6a` (parser) on `b009614`
  — verified on GitHub; gate PASS on Michel's machine (incl. `--reasoner` M0 sweep, unchanged). Re-read HEAD anyway.
- **Pending delivery**: `TSCG_M2_formula_parser_2026-12-20.mbox` (2 commits on `b009614`, verified with `git am -3`
  on a clean clone): (1) M2 formula parser — `grammars/M2_formula_notation.ebnf`, `grammars/m2_formula.py`,
  `check-M2/check_M2.py`, `validator/tests/test_m2_formula.py` (6/6), `run_all_layers.py` 1.12.0 with new section
  **M2_FORMULAS**; (2) golden freeze of that section: errors 5 (MF001 2 Gradient / FeedbackLoop, MF002 3 Code /
  Language / Signature), warnings 8 (MF007). Gate PASS (`--no-reasoner`; no ontology file changed).
- Branch `gs3-notation` of suite 9: **no commit** (Gs-3a stopped at the inventory and Q1 of 4).

## 3. Order (Michel, 2026-12-20)
1. ~~Michel applies the parser mbox on `main`, runs the gate, pushes.~~ **Done** (`547bdcd`).
2. Suite 9 **recreates `gs3-notation` from that new `main`** and **re-measures** the inventory (new toolchain
   files now exist — see §4), then resumes **Q1 of 4** (mnemonic « < opens (first option), > closes (last option) »).
3. Build Gs-3a.

## 4. What changes for Gs-3a
- **New files in scope** — already added to `claude/TSCG_Gs3a_Inventory_2026-12-18.md` §5 (rows « Added 2026-12-20 »):
  the EBNF (5 examples + normal-form note in old notation; test T1 parses them, so a missed swap FAILS), one
  docstring example line in `m2_formula.py` and in `check_M2.py`. **The parser code holds no Gs token**: generators,
  constants, derived elements and the marks table are read from M3; the tests name Gs symbols by role.
- **New guard**: after the swap, section M2_FORMULAS must stay **MF001 2, MF002 3, MF007 8** (MF003 = MF004 =
  MF005 = 0). A simulated Gs-3a (full swap on copies of M3 + M2, Invariant / Stase / Transducer kept `_=`) gives
  exactly these. A move = a regression of Gs-3a.
- **Candidate content for Gs-3a (same files, same version bumps)** — Michel to confirm it joins the lot:
  `claude/TSCG_Gs3_Item_EmptyStereopsis_2026-12-20.md` §1–§3: drop the reading `_{}` ≈ `_1 | _0` (GF l. 886, 891;
  OW l. 59, 326, 329, 330; READMEs), delete the false Ambivalence analogy (OW l. 76 / 371 — open QE3), fix the
  stale « asymmetric » line of `|` in the GF README (l. 158–159, `|` is commutative). Open: QE1 (`_1 | _0` stays a
  well-formed unnamed fusion?), QE2 (Universal Set reading), QE3.
- **NOT Gs-3a** (own lots, later): QE4 = (b) typing of `|` (axiom `stereopsis_neutral` restricted to x ∈ Gs; `_{}`
  = framing) — an M3 axiom change; the 5 approved M2 rewrites (Code `It | Ss`, Language `Ss | F | K`, Gradient
  `F | T`, Signature `It | Ss | V`, FeedbackLoop `Fm2(…)`) — « Formulas » step.

## 5. Open (not blocking Gs-3a)
- Parser: MF007 severity (WARNING in the lot); Q6 perimeter (consumers — health map, check_M1, metrics — untouched).
- Research thread (no ontology change): `claude/TSCG_Research_M3_Axiomatics_2026-12-20.md` — Gc branching with
  matching (decided), port types = contracts, loop shape = facets, contracts → M3 under the « lose its name »
  test; contract tests to re-run only after `**` and Gc are used in M2.

## 6. Records
- `claude/TSCG_M2_FormulaParser_Inventory_2026-12-17.md` (§4 Q5 settled, §5 delivered)
- `claude/TSCG_Gs3a_Inventory_2026-12-18.md` (§5 additions)
- `claude/TSCG_Gs3_Item_EmptyStereopsis_2026-12-20.md`
- `claude/TSCG_Gc_DryRun_2026-12-16.md` (decision 2026-12-20: branching with matching)
- `claude/TSCG_Research_M3_Axiomatics_2026-12-20.md`
