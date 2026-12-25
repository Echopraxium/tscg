# TSCG — Lot Gs-3a (notation) — inventory, file by file

**Date**: 2026-12-18 · **Author**: Echopraxium with the collaboration of Claude AI
**Base**: HEAD `b0096143` (main = `bb623684` + the HandOver commit). Branch `gs3-notation` created from it (VM clone).
**Baseline gate at `b0096143`**: `GATE: PASS` (reasoner not run: no ontology file changed).
**Source of the decisions**: `_02_housekeeping/2026_12_18/TSCG_HandOver_2026-12-18_consolidated.md` §4–§5.

Counts below = occurrences of the OLD tokens `_^` / `_$` / `_=` / `_<>`, measured at `b0096143`,
**active text only** (changelogs, `versionNotes`, history rows excluded and left untouched).

Measured on the whole repo outside `_02_housekeeping`: 107 files, 579 `_^`, 583 `_$`, 222 `_=`, 57 `_<>`
(matches the HandOver's « ~580 / ~580 / ~220 / 57 »).

---

## 0. Replacement rule

One pass with placeholders (trap 4), per string:

| Old | New | Note |
|---|---|---|
| `_^` | `_<` | Instinctive |
| `_$` | `_>` | Considered |
| `_=` | `_<>` | Ambivalence (one and the other) — **default** |
| `_<>` | `_=` | Indifference (neither) |

Exceptions where an old `_=` is kept as `_=` (its reading is « neither », not « one and the other »):
- M2 §4.3: `m2:Invariant`, `m2:Stase`, `m2:Transducer` (formula and their own comments), and every text that cites
  those three formulas (Stase cites Invariant, M1 AbsorbingState cites Stase).
- Any other case is listed below as a question.

`_=>` (JS arrow) and `__name__==` are not tokens (trap 1): the regex excludes them.

---

## 1. M3

| File | Version | `_^` | `_$` | `_=` | `_<>` | Content beyond the token swap |
|---|---|---|---|---|---|---|
| `ontology/M3_GrammarFoundation.jsonld` | 2.27.0 → 2.28.0 | 53 | 46 | 17 | 20 | marks table §4.2 (see 1.1); examples §4.2; 𝕂 = {_1, _0, _{}, _*, **_=**}; Indifference `m3:symbol` `_=`; Ω of `**`; completeness note (column `_<>` « one and the other », `_=` « neither »); mnemonic of `positivePolePrimitive` / `negativePolePrimitive` (« regex anchor » — **Q1**); label « Choice primitives _< and _> (replaces former ^op) » |
| `ontology/M3_OdinsWisdom.jsonld` | 1.19.0 → 1.20.0 | 36 | 37 | 23 | 9 | Ambivalence symbol `_<>` = `_< \| _>`; Indifference symbol `_=`; `m3:usage` Balance / TriadicBalance / ConstraintBalance → `\| _<>`; Instinctive / Considered definitions (mnemonic **Q1**); Indifference `equilibriumPole` → `_=`; Ambivalence `m3:openQuestion` untouched (debt §7) |
| `ontology/M3_EagleEye.jsonld` | 2.26.0 → 2.26.1 | 1 | 1 | 0 | 0 | `typeF` comment |
| `ontology/M3_GenesisGrammar.jsonld` | 4.26.0 → 4.26.1 | 3 | 2 | 0 | 0 | Gs alphabet line; `F_ArchitecturalAmendments.supersedes` |
| `ontology/M3_SphinxEye.jsonld` | — | 0 | 0 | 0 | 0 | 1 `_=` in `versionNotes` only → untouched |
| `ontology/M3_GrammarFoundation_README.md` | follows | 13 | 13 | 5 | 3 | marks table mirrored |
| `ontology/M3_OdinsWisdom_README.md` | follows | 22 | 23 | 18 | 6 | |
| `ontology/M3_GenesisGrammar_README.md` | follows | 1 | 1 | 0 | 0 | alphabet table |

### 1.1 Marks table — what is NOT a pure swap
After the swap, rows A, D, St, T, L read exactly as §4.2. Row **F** changes meaning:

| Pair | HEAD (after mechanical swap) | §4.2 (to write) |
|---|---|---|
| `F**_<>` | through-flow (in = out, non-empty) | **latent** — drive and restraint both present, nothing passes (jack-in-the-box, charged capacitor left unconnected, gag, HIV latent in lymphocytes, seed, spore) |
| `F**_=` | held / latent (… dormant virus, sleeper agent) | **invalid** (« no exchange » is the absence of F) |

Plus wording: `A**_=` « indifferent (indifference curve) »; `St**_<>` « invalid (composes as `St**_< × St**_>`) ».
New note: « Through-flow is an expression, not a token: `F**_> × F**_<`. Marks are names: `F**_<>` ≠ `F**_> × F**_<`. »
Count: 36 pairs = 22 readings + 14 invalid (HEAD: 23 + 13). Example `F**_$ × F**_^ — an input and an output`
→ `F**_> × F**_< — an input and an output (through-flow)`.

---

## 2. M2 — `ontology/M2_GenericConcepts.jsonld` (16.64.4 → 16.65.0) and README

Active: `_^` 35, `_$` 36, `_=` 32 (1 `_=` in history). README: `_^` 30, `_$` 29, `_=` 25, `_<>` 2.

| Concept | Formula HEAD → Gs-3a | Texts |
|---|---|---|
| Invariant | `\| _=` kept | comment: « neither more (_<) nor less (_>) »; its citation of Balance → `\| _<>` |
| Stase | `\| _=` kept | comment « at equilibrium (_=) » kept; citation of Invariant kept |
| Transducer | `\| _=` kept (provisional) | comment « equilibrium regime _= » kept |
| Storage | `\| _<>` | comment: « _<> = _< \| _>, charge and discharge held by the same device » |
| Balance | `\| _<>` | comment; `polaritySemantics` keys `_<>` / `_<` / `_>`; `m2:revisionNote` (v16.14.0) = history → **untouched** |
| TriadicBalance | `\| _<>` | comment; `formulaSemantics` key `_<>`; `triadicStructure` (symbols `_<` / `_<>` / `_>`, label « Equilibrium pole (_< \| _>) », semantics « neither excess nor deficit » → « both tendencies reconciled »); 7 `hasExample` triplets `(_<) / (_<>) / (_>)`; `vs_Balance`, `vs_Convergence`; `openQuestion` |

Polar pairs (formulas `\| _^` / `\| _$` → `\| _<` / `\| _>`): Coding, Pattern, Synergy, Fusion, Activation, Convergence,
Composition, Amplification, Entropy, Coherence (20 formulas) + Dissipation `D × F | T | _>`.
`m2:positivePole` / `m2:negativePole`: label, comment, `m2:symbol`, `notation_note` (vocabulary « pole » kept — debt §7).
Other comments: Resilience, Memory, Alignment, Dissipation.

README: §« Ternary-Polarity » heading and table, Balance / TriadicBalance blocks, `isStereopsic` token list, summary
table, list items 8 and 10. Rows tagged « ← v16.14.0 » keep their tag, token updated.

---

## 3. M1 — `ontology/M1_CoreConcepts.jsonld` (2.41.1 → 2.41.2) and README

Active: `_^` 5, `_$` 6, `_=` 4 (1 in history).
- Permeability (`_<` open / `_>` closed), Hub (« _< then _> »).
- AbsorbingState `vs_Stase`: Stase `| _=` kept.
- **ConstraintBalance**: `parentGenericConcepts` formula, `triadicStates`, `emergentProperty`, description → follows
  TriadicBalance (`_<>` = BalancedConstraint) — **Q2**.
- README (`_^` 5, `_$` 6, `_=` 5): ConstraintBalance block (same as above), `SelectivePermeability(_=)` « neither fully
  open nor closed » — **Q2**.

## 4. M0_Common — `ontology/M0_Common.jsonld` (1.11.2 → 1.11.3)
One comment (pole selector): `| _^` / `| _$` → `| _<` / `| _>`.

---

## 5. Toolchain

| File | Change |
|---|---|
| `ontology/toolchain/tscg_layercake_health_map.py` | `GRAMMAR_ALPHABET["Gs"]` → `_<`, `_>`, `_<>`, `_=`; regex `_<>\|_<\|_>\|_=\|…` (`_<>` before `_<`) |
| `ontology/toolchain/check-M2/M2_MonoidalFormula_Schema_shacl.ttl` | comments of SHAPE M2-3 only (examples `It**_<`, `A**_>**_>`, `St**_<>` invalid); **regex unchanged**: `<` and `>` are non-identifier characters, so `A**_>**_>` is still caught. Changelog 0.2.1 |
| `ontology/toolchain/validator/tests/test_shacl_runner.py` | fixtures: `It**_< × A \| R`, `A**_>**_> × It \| R`, `(D × F)**_< \| T`; « good » string rewritten with valid pairs of §4.2 (no `F**_=`) |
| `cli_tools/compendium/compendium_template.html` | 2 lines; `_<` / `_>` escaped `_&lt;` / `_&gt;` (trap 2) |
| `ontology/toolchain/golden_values.json` | 1 `_<>` in a `_delta_reason` (history) → untouched; frozen counts may move (shown before `--update-golden`) |
| **Added 2026-12-20 — parser lot** (mbox `TSCG_M2_formula_parser_2026-12-20.mbox`, applied before or after Gs-3a) | |
| `ontology/toolchain/grammars/M2_formula_notation.ebnf` | 6 lines in old notation (the 5 examples + the normal-form note): swap; test T1 parses the examples, so a missed swap FAILS T1 after Gs-3a |
| `ontology/toolchain/grammars/m2_formula.py`, `check-M2/check_M2.py` | 1 docstring line each (examples) — swap. The code holds no Gs token (alphabet and marks table read from M3) |
| `ontology/toolchain/validator/tests/test_m2_formula.py` | 0 — symbols named by role; 1 comment line quoting the swap itself (leave) |
| gate section `M2_FORMULAS` | counts must NOT move: a simulated Gs-3a (full swap on copies of M3 + M2, Invariant / Stase / Transducer kept `_=`) gives MF001 2, MF002 3, MF007 8. A move is a regression of Gs-3a |
| `golden_values.json` order | both lots rewrite the line `"_measured"` → textual conflict on `git am -3` of the second lot: keep the newer date, or simply re-run `--update-golden` (only moved sections are rewritten) |

False positives (not touched): `cli_tools/compendium/build_compendium.py` (`__name__==`),
`src/tscg/rag/code_for_ElectronJS/restore_rag.js` (`` `${stem}_${num}` ``).
No other tool tokenises the Gs suffixes (checked: `run_all_layers.py`, `fm2_notation.py`, M1 / M3 SHACL, `tscg_metrics.py`).

---

## 6. Active docs

| File | Lines |
|---|---|
| `README.md` | 1 (Gs row: « two poles _^ / _$ » → « the Choice _< / _> ») |
| `docs/reboot-kit/TSCG_ReferenceCorpus.md` | 4 (Gs alphabet, `_<>` Ambivalence, `_=` Indifference) |
| `docs/reboot-kit/TSCG_ReferenceCorpus_Bootstrap.md` | 0 — nothing to do |
| `docs/reboot-kit/TSCG_SmartPrompt.md` | 1 — a quotation of the v16 contradiction (`_^ \| _$ = StereopsisEmptySet`) — **Q3** |
| `docs/CoreHypotheses/LayerCake_Models_The_Kit.md` | 1 |
| `docs/CoreHypotheses/OntologicalOverfitting.md` | 5 (BalancedConstraint → `_<>`, with Q2) |
| `docs/CoreHypotheses/ModelSupersession.md` | 1 — decision record « Poles _^ / _$ … Abandoned » — **Q4** |
| `.claude/skills/tscg-instance-pipeline/SKILL.md` | 1 (`Balance = A × St × F \| _<>`) |
| `.claude/skills/tscg-m2-candidate-filter/SKILL.md` | 4 (`A × F × D \| _<>`, table `_<> = _< \| _>`) |
| `ontology/StructuralGrammar/StructuralGrammar_MonoidalOperators_README.md` | 14 |
| `ontology/StructuralGrammar/Structural_Grammar_Foundation_README.md` | 2 |
| `ontology/docs/OntologyModeling_Guidelines.md` | 12 (history rows excluded) |
| `ontology/docs/_01_Worksite/WS-3/M2_Formulas_Review_with_Gs_README.md` | 17 — audit and decision records — **Q4**; §9 changelog untouched |
| `ontology/docs/_01_Worksite/TSCG_Debt_Overview.md` | 2 (l. 827 active; l. 149 a 2026-07 audit — **Q4**) |
| `ontology/docs/_01_Worksite/WS-0/M2_FeedbackLoop_Reclassification_README.md` | 1 (`_>`) |
| `ontology/docs/_01_Worksite/worksite.yaml` | GS-3 note; new item `M3_Gs_Operators_upgrade`; F7 → done; F8 → partial (see 6.1) |

Account-level copies of the skills (claude.ai) are not in the repo: Michel updates them himself if he wants them in sync.

### 6.1 `worksite.yaml`, WS-3 items (proposal)
```yaml
      - { id: F7,   title: "L label contradicts its definition (M3 wording)", status: done,
          note: "2026-12-17 (lot Gs): L = « Where? »" }
      - { id: F8,   title: "Ss label/comment drift (M3 wording)", status: partial,
          note: "2026-12-17: Ss = « Represents? »; the « sign-relation » definition remains" }
      - { id: M3_Gs_Operators_upgrade, title: "Gs operators upgrade: ** and the Choice notation", status: in-progress,
          note: "steps: Gs (3f9edf4, done) · Gs-2 (7b2399c, done) · Gs-3 notation _< _> _<> _= (branch gs3-notation: 3a M3/M2/M1/toolchain/docs, 3b M0, 3c Triskele) · Parser (WS-0 SC-11) · Formulas (M2 formulas rewritten with **)" }
```

---

## 7. Not in Gs-3a

- **Gs-3b** (M0): 37 files under `instances/` (outside Triskele) + `index.html` (embedded READMEs), incl.
  NakamotoConsensus `_=`. Many JS `_$` there are template literals (trap 1).
- **Gs-3c** (Triskele): 16 files (isa.rs 29 / 29 …), `.claude/skills/tscg-rust-vm/SKILL.md`, `docs/reboot-kit/TO_DO.txt`.
- **History**: `_02_housekeeping`, changelogs / `versionNotes` / history rows, preprint v6 and v7 sections (article
  worksite), old Smart Prompts, `Next_Conversation_*` HandOvers, `ontology/StructuralGrammar/HANDOVER_tscg_base16_session.md`,
  `Structural_Grammar_Foundation.md` (13-generator snapshot), `PotentialRefinements_MonoidalOperators.md` (decided table),
  WS-1 / WS-5 / WS-13 records, `golden_values.json` reasons, M2 `m2:revisionNote`.

---

## 8. Questions (one at a time)

- **Q1** — Mnemonic replacing « ^ is the regex start anchor » / « $ is the regex end anchor » (GF `positivePolePrimitive`,
  `negativePolePrimitive`; OW Instinctive / Considered definitions). **Settled (Michel, 2026-12-20 15:54)**:
  « < start (first option), > end (last option) ».
- **Q2 — withdrawn (Michel, 2026-12-20 18:14–18:17)**: M1 combos carry no formula, only Fm2 / Fm1m2. Pre-lot
  « M1 copied-formula cleanup » (mbox `TSCG_M1_copied_formulas_cleanup_2026-12-20.mbox`, 2 commits on `547bdcd`): the
  25 `formula` copies in `m1:parentGenericConcepts` (10 combos) and the README's 2 `Expanded` lines + 3 copied M2
  formulas deleted; M1 2.42.0, README 2.9.2; engine D1 1166 → 1141 frozen; reasoner PASSED. Gs-3a then only swaps the
  Gs tokens that name states in M1 (ConstraintBalance triadic states, emergentProperty, SelectivePermeability label):
  mechanical rule. M1 bump in Gs-3a becomes 2.42.0 → 2.42.1.
- (former text) **Q2** — M1 ConstraintBalance `| _=` → `| _<>` like TriadicBalance (BalancedConstraint = « both, reconciled »);
  M1 README `SelectivePermeability(_=)` « neither fully open nor closed »: `_=` (neither) or `_<>` (open and closed at once)?
- **Q3** — Smart Prompt l. 10 quotes a past contradiction in the old tokens. **Settled (Michel, 2026-12-20 23:57)**:
  left as a quotation, untouched.
- **Q4** — Decision and audit records (WS-3 README §2–§5, ModelSupersession table, Debt Overview l. 149): rewrite
  tokens with a « notation of 2026-12-18 » note at the top (proposal for WS-3 README, an active register), or leave
  as records (proposal for ModelSupersession and Debt Overview l. 149)?

## 8bis. Reopened on 2026-12-20 — a third equilibrium (before writing Gs-3a)

Michel (16:00): a gap between « neither » and « both » → three equilibria, not two. Finding: the column `_<>` of §4.2
holds two readings (D, T « in turn »; F, L, A « at once »), against the Gs-2 rule « one reading per column ».

Claude's proposal (16:11, NOT yet validated as a whole):

| Token | Name | Reading | Status |
|---|---|---|---|
| `_<>` | Ambivalence | one and the other **at once**: forces present and compensated, no motion | derived `_< \| _>` |
| `_::` | Oscillation | one and the other **in turn**: bounded motion around the pole, no net effect outside | new primitive constant of 𝕂 (mnemonic: musical repeat sign) |
| `_=` | **Neutral** | neither one nor the other: neither force nor motion (rest) | primitive constant of 𝕂 |

**Settled (Michel, 2026-12-20 16:13)**: `_=` is named **Neutral** (not Indifference, « a more cognitive sense »).
OWL `m3:odins_wisdom.Indifference` → `m3:odins_wisdom.Neutral` (23 occurrences, 7 files at `547bdcd`; golden reason =
history, untouched). French mnemonic « point mort » (gearbox neutral), with the caveat that PMH / PMB (piston reversal)
is an oscillation turning point. Links: mechanics « neutral equilibrium », Greimas « neutral term ».

**Settled (Michel, 2026-12-20 16:18–16:22) — glyphs** (supersede §0 and HandOver 2026-12-18 §4.1):

| HEAD | New | Name | Reading |
|---|---|---|---|
| `_^` | `_<` | Instinctive | first option (start) |
| `_$` | `_>` | Considered | last option (end) |
| `_=` | `_<>` | Ambivalence | one and the other at once (compensated tensions, no motion) |
| `_<>` | `_><` | Neutral | neither one nor the other (no force, no motion; « point mort »); **antonym of Ambivalence, shown by the mirror glyph** |
| — | `_(.)` | Oscillation | one and the other in turn (bounded motion around the pole, no effect outside); glyph (Michel 16:25–16:26): the dot is the centre, the parentheses the perimeter of oscillation — joins the « drawn » constants `_{}`, `_*` (`_<:>` then `_(o)` dropped: `o` too close to `O` and `_0`) |
| `_=` | retired | — | carries two meanings in history (equilibrium pole before Gs-2, Ambivalence since) |

Consequences: §4.3 Invariant / Stase / Transducer become `| _><` (were « keep `_=` »). Lexer: constants matched
longest first and BEFORE punctuation, so `_(.)` is one token and its `(` is not a group (`_(.)`, then `_<>` / `_><`,
then `_<` / `_>`; parser reads the alphabet from M3: add a T1 case). No `.` in M2 formulas at `547bdcd`. SHACL M2-3
regex unchanged (`**` after `)` already refused, so `A**_(.)**_<` stays caught). Typo risk `_<>` ↔ `_><` (antonyms) partly caught by
the marks table (Neutral invalid on D, St, F, L in the proposal). EBNF header l. 17 states the old swap plan → update.

**Settled (Michel, 2026-12-20 16:28) — overall split**, EXCEPT Transducer (open): three equilibria as above;
`D**_(.)` oscillation / rotation, `T**_<>` constant rate, `A**_(.)` limit cycle, `D**_<>` stalemate, `F**_(.)`
alternating flow; M2 Storage `| _(.)`, Invariant / Stase `| _><`, Balance / TriadicBalance `| _<>`.

**Settled (Michel, 2026-12-20 16:32) — Transducer**: `St × It × F × D | T**_<>` (« constant flow »: the mark on T
qualifies the whole term left of `|`, so the conversion runs at a constant rate). First M2 formula using `**`, written
in Gs-3a; the parser and MarkDomainShape accept it. The Formulas-step form `St × It × F**_> × F**_< × D | T` stays
available.

**Settled (Michel, 2026-12-20 16:34) — `St**_(.)`** = intrinsic vibration of the structure: its natural modes, set by
its arrangement, present even when not excited (bell, crystal lattice / phonons, molecular vibration modes, a bridge's
natural frequency, a string). Boundary to write in M3: `St**_(.)` says what the structure can vibrate at (a capacity
carried by its form); `D**_(.)` says that a motion actually oscillates; resonance = both. Note for the table: row St
then mixes view marks (`_<`, `_>`) and a property mark (`_(.)`).

**Settled (Michel, 2026-12-20 16:36) — `T**_><`** = time frozen (a duration where nothing changes: rate zero; the
time of a Stase — seed, spore, cryogenic freeze). `T**_{}` stays **invalid** (closes the HandOver 2026-12-18 §6.2
candidate « reopen `T**_{}` read time stopped »). Stase may later read `St × It × A | T**_><` (Formulas step).

**Settled (Michel, 2026-12-20 17:56) — `L**_(.)` invalid**: « it could be useful » is overfitting.

**Settled (Michel, 2026-12-20 18:00–18:03) — decomposability on the `_(.)` column**: `A**_(.)` invalid (limit cycle
= `A × D**_(.)`), `F**_(.)` invalid (alternating flow = `F × D**_(.)`; vortex = `F × D**_(.)`, already an example of
m2:Trajectory `A × D × F`). `T**_(.)` pulsed kept. **This supersedes the table below for those two cells: 42 pairs =
24 readings + 18 invalid; `_(.)` reads on D, St, T.**

**Settled (Michel, 2026-12-20 18:09–18:12)**: `_(.)` kept for Oscillation (`_@` considered: elegant, but reads « at »
= L's « Where? »); `_@` stays available for Gc (absorbent of `->`, draft 2026-12-16). Order confirmed: Gs-3 notation →
Formulas step (review of the 74 M2 formulas at `547bdcd` with `**`, Ω = {`_<`, `_>`, `_<>`, `_><`, `_(.)`, `_{}`,
`_*`}) → Gc worksite.

**Resulting marks table** (before 18:03; superseded on `A**_(.)`, `F**_(.)` — see above):

| Type | `_<` | `_>` | `_<>` at once | `_><` neither | `_(.)` in turn | `_{}` | `_*` |
|---|---|---|---|---|---|---|---|
| A | written bare, A | repulsive | saddle | neutral (flat, no restoring force) | limit cycle | invalid | invalid |
| D | forward / up | backward / down | stalemate (forward and backward at once, nothing moves) | invalid | oscillation, rotation (cyclic motion without progression) | invalid | invalid |
| St | global / external | internal | invalid (`St**_< × St**_>`) | invalid | intrinsic vibration (natural modes) | invalid | invalid |
| F | outgoing | incoming | latent | invalid | alternating flow (in then out) | zero flow | leak / diffusion |
| T | intensifies | slows down | constant rate | time frozen | pulsed | invalid | invalid |
| L | inside | outside | on the boundary | invalid | invalid | invalid | invalid |

Typo guard `_<>` ↔ `_><`: caught on D, St, F, L; not on A, T.

Pending (history of the proposal, glyphs updated): the overall split; moves `D**_=`-rotation → `D**_(.)`, constant rate → `T**_<>`; new
cells `A**_(.)` limit cycle, `D**_<>` stalemate, `F**_(.)` alternating flow; candidates `St**_(.)`, `T**_><` (time
frozen), `L**_(.)`; M2 Storage `| _(.)`, Transducer `| _<>` (provisional); governance of `_(.)` (≥ 3 M0 poclets, to
check at HEAD). Σ = 22, Ω = 7 values, table 6 × 7 = 42 pairs if adopted.

**Q4 settled (Michel, 2026-12-20 23:59)**: WS-3 README §2–§5 rewritten with a header note « tokens written in the
notation of 2026-12-20 » (§9 changelog untouched); ModelSupersession table and Debt Overview l. 149 left as records;
Debt Overview l. 827 rewritten.

**State at 23:59**: M1 cleanup pushed (`main` = `e5efeff8` on `520dbd32`); branch `gs3-notation` recreated from it.
All four inventory questions settled. Open before building: does EmptyStereopsis §1–§3
(`claude/TSCG_Gs3_Item_EmptyStereopsis_2026-12-20.md`) join Gs-3a?

**Delivered (2026-12-21)**: `TSCG_Gs-3a_notation_2026-12-21.mbox`, 2 commits on `e5efeff8` (lot + golden freeze),
checked with `git am -3` on a clean clone. Gate PASS in the VM; M3 D1 +1, G6 +1 = registry key « Oscillation »
(verified by removal); M2_FORMULAS unchanged (2 / 3 / 8); reasoner 7 PASSED; M0 sweep unchanged. Choices made while
building (to confirm): Neutral's triadic example = a gearbox (was « balanced constraint », now Ambivalence);
M1 README SelectivePermeability text « open and closed at once »; the dualityOperator comment says « Replaces the
former duality operator ^op ». Debts: T**_<> used in M2 by Transducer with 1 M2 text (governance rule asks ≥ 3);
`_(.)` admitted without the ≥ 3 M0 poclets of the governed extension (to verify); test_bare_S fixture (pre-existing).

**Stop point (Michel, 2026-12-25 00:13)**: Gs-3a → Gs-3b → merge `gs3-notation`, tag the HEAD the preprint cites →
back to preprint v7 (§2 `**` / three equilibria / marks table, §3, §6 parser, regenerate App. A and C, then §7).
Gs-3c, the Formulas step, Gc and the governance debts become « work in progress » in §7. To reconcile with
HandOver 2026-12-24 (order « Gs-3a → A Claim less → B axioms → Formulas → Gc »): « Claim less » is text in the
same READMEs and in the preprint — candidate to be done with the preprint rewrite; B is an axiom lot.

**Gs-3b delivered (2026-12-25)**: `TSCG_Gs-3b_M0_notation_2026-12-25.mbox`, 1 commit on top of Gs-3a (both mboxes
applied in a row with `git am -3` on a clean clone at `e5efeff8`). 23 files; gate PASS, no count moved; reasoner 11
PASSED; M0 sweep unchanged; node --check on every changed script. index.html hand-edited (the generator at HEAD drops
the canonical URLs — debt). New debt: M0 copies of M2 formulas (332 formula keys in 32 JSON-LD files at `e5efeff8`;
NakamotoConsensus « Emergence » copies a concept that no longer exists) — same issue as the M1 copies.

## 9. Check
`git am -3` → `python run_all_layers.py` (reasoner by itself on the changed M3 / M2 / M1 / M0_Common files, Java ≥ 25).
Expected: no new finding; any moved counter shown with its reason before `--update-golden`.
