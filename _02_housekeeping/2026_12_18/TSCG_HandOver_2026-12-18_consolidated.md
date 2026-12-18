# TSCG HandOver — consolidated state (2026-12-18)

**Date**: 2026-12-18 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4), **consolidated**: one document is enough to resume.
Written against HEAD `bb623684` (main). Carries forward what is still open in
`_02_housekeeping/2026_12_16/TSCG_HandOver_2026-12-16_evening_consolidated.md` (kept as history).
Every number is a *pointer to re-measure at HEAD*, not a fact.

**Working records** (claude.ai Project « TSCG Workshop v1 »; read only for the reasoning behind a decision):
- `claude/TSCG_Lot_M3_Gs_Inventory_2026-12-16.md` — lots Gs, Gs-2 and the plan of Gs-3 (§6, §7).
- `claude/TSCG_M2_FormulaParser_Inventory_2026-12-17.md` — the M2 formula parser.

---

## 1. Load first — by name

- `head-over-memory`
- `tscg-ontology-diagnosis-pipeline`
- `tscg-m2-candidate-filter`

Then read at HEAD: `ontology/M3_GrammarFoundation.jsonld` (node `m3:grammar_foundation:ExternalCompositionLaw`
and its marks table, `TypeSystem`, `SpecialElements`, axioms), `ontology/M3_OdinsWisdom.jsonld` (class `Choice`,
`Instinctive`, `Considered`, `Ambivalence`, `Indifference`), `ontology/M2_GenericConcepts.jsonld`,
`ontology/toolchain/check-M2/M2_MonoidalFormula_Schema_shacl.ttl`.

**First action**: create the branch `gs3-notation` from `main` (see §5) — nothing pending on `main`.

---

## 2. Standing rules (unchanged)

- Michel decides wording and semantics; Claude brings inventory, impact, patches (one mbox, `git am -3`); Claude never
  pushes; author Echopraxium, **no Claude trailer**. One question at a time (« un par un »).
- Gate: `git am -3` → `python run_all_layers.py` (the reasoner runs by itself on changed ontology files with Java ≥ 25;
  `--reasoner` adds the full M0 sweep) → push. Every moving counter is shown with its reason before `--update-golden`.
- Changelog retention: 7 entries in an M3 file, 3 elsewhere. History (changelogs, `versionNotes`, README history rows,
  `_02_housekeeping`, old Smart Prompts, published preprint v6) is never rewritten.

---

## 3. Done (pushed)

| Commit | Lot | Content |
|---|---|---|
| `3f9edf4` + `1deb6e9` | **Gs** (2026-12-17) | law of external composition `**`, **partial** on 𝒟 ⊂ {A, D, St, F, T, L} × Ω, one central marks table (`m3:grammar_foundation:marksTable`, every pair: a reading or `invalid`); axioms `stereopsis_commutativity`, `stereopsis_absorbent`, `no_metric` made precise; `_{}` / `_*` primitive constants (readings, not definitions); TSCG alphabet Σ = 𝕋₀ ∪ 𝕂; governed extension of 𝕋₀; L = « Where? », Ss = « Represents? »; repointing M2 / M0_Common; SHACL `MarkDomainShape` (`**` only after A, D, St, F, T, L) + 3 tests. Gate: D1 +2, G6 +2, G8 −1. |
| `7b2399c` + `bb62368` | **Gs-2** (2026-12-18) | « pole » → **Choice**; `_=` = Ambivalence (one and the other); new primitive constant `_<>` = Indifference (neither); Σ = 21; marks table 6 × 6 = 36 pairs; `TSCG_ReferenceCorpus.md` synchronised. Gate: D1 +1, G6 +1. |

Also on `main` from the Tei Brown conversation (2026-12-17): sync lot `50b9a20`, Memory `25c54f1` (M2 16.64.3),
WellsFargo 1.1.1 `4810537`, Hysteresis `9ac19aa` (M1 2.41.1).

---

## 4. Decisions settled on 2026-12-18 (NOT yet in the ontology — they are the content of Gs-3)

### 4.1 Notation (Michel, 16:26–16:31)
`_^` / `_$` are « geeky » (regex) → chevrons, then the two combinations **exchange** their tokens:

| New token | Old token (HEAD) | OWL name (unchanged) | Reading | Status |
|---|---|---|---|---|
| `_<` | `_^` | `m3:odins_wisdom.Instinctive` | first option (start) | generator of 𝕋₀(\|) |
| `_>` | `_$` | `m3:odins_wisdom.Considered` | last option (end) | generator of 𝕋₀(\|) |
| `_<>` | `_=` | `m3:odins_wisdom.Ambivalence` | **one and the other** | derived: `_< \| _>` |
| `_=` | `_<>` | `m3:odins_wisdom.Indifference` | **neither one nor the other** | primitive constant of 𝕂 |

`_==` rejected (a programmer's notation). Guiding reading (Michel, 17:40): **`_<>` = alive, dynamic (tensions held
together); `_=` = death, indifference (nothing moves)**. Names Instinctive / Considered: a metaphorical choice (hot /
cold), not a reading — the pair stays arbitrary. Ω of `**` = {`_<`, `_>`, `_<>`, `_=`, `_{}`, `_*`}.

### 4.2 Final marks table (to write in Gs-3a; 36 pairs = 22 readings + 14 invalid, + 6 bare readings)

| Type | bare | `_<` | `_>` | `_<>` (one and the other) | `_=` (neither) | `_{}` | `_*` |
|---|---|---|---|---|---|---|---|
| A | attractive (stable) | written bare, A | repulsive (unstable) | saddle — attractive along one direction, repulsive along another | indifferent (indifference curve) | invalid | invalid |
| D | motion | forward / up | backward / down | oscillation — forward and backward in alternation | on the spot — motion without progression (rotation, spinning) | invalid | invalid |
| St | structure | global / external (black box) | internal (white box) | invalid (composes as `St**_< × St**_>`) | invalid | invalid | invalid |
| F | flow, direction unspecified | outgoing | incoming | **latent** — drive and restraint both present, nothing passes (jack-in-the-box, charged capacitor left unconnected, gag, HIV latent in lymphocytes, seed, spore) | **invalid** (« no exchange » is the absence of F) | zero flow (a path exists, nothing passes: jam, clot, choking) | leak / diffusion (not confined) |
| T | when | the motion intensifies (\|v\| grows, whatever its orientation) | slows down | pulsed — intensifies and slows in turn (stop-and-go, bursts) | constant rate | invalid | invalid |
| L | position (object, target, destination; a rank) | inside | outside | on the boundary (inside and outside at once) | invalid | invalid | invalid |

- **Through-flow is an expression, not a token: `F**_> × F**_<`** (Michel, 17:38). Marks are names: `F**_<>` ≠
  `F**_> × F**_<` (M3 rule: no equation links `**` to ×, +, |).
- Examples to rewrite accordingly: sigmoid `D**_< | T**_<`, inflection `D**_< | T**_=`, then `D**_< | T**_>`;
  `D**_<> | T**_<` runaway oscillation; `D**_= | T**_<` a rotation that spins up; `D**_< | T**_<>` progress by bursts;
  triplet `A` / `A**_>` / `A**_=` stable / unstable / indifferent, `A**_<>` a saddle; `F**_> × F**_<` input and output.

### 4.3 The six M2 formulas written `_=` at HEAD (token only; reformulations go to the Formulas step, §6)

| Concept | HEAD | Gs-3a | Why |
|---|---|---|---|
| Invariant | `St × It \| V \| K \| _=` | `\| _=` | neither more nor less: a constant |
| Stase | `St × It × A \| T \| _=` | `\| _=` | « a stop of time » (Michel) |
| Transducer | `St × It × F × D \| T \| _=` | `\| _=` (provisional) | steady regime |
| Storage | `St × F \| T \| _=` | **`\| _<>`** | charge and discharge by the same device |
| Balance | `A × St × F \| _=` | **`\| _<>`** | compensation of opposed forces (dynamic equilibria; keystone) |
| TriadicBalance | `A × F × D \| _=` | **`\| _<>`** | the living optimum between two excesses |

Texts follow: Balance `polaritySemantics` and comment, TriadicBalance `triadicStructure` (« neither excess nor
deficit » → both tendencies reconciled), Invariant comment (« neither more (_<) nor less (_>) »). Still to review in
Gs-3b: M0 NakamotoConsensus `It × S × D | _= | L` (a copied formula). No `_=` in M1 formulas.

### 4.4 Worksite
The whole worksite is an item of **WS-3 « Gs monoid review »**: **`M3_Gs_Operators_upgrade`** — steps Gs (done) ·
Gs-2 (done) · **Gs-3 notation** · **Parser** (link to WS-0 SC-11 « M2 grammar ») · **Formulas** (M2 formulas rewritten
with `**`). WS-3 F7 (L label) settled; F8 (Ss drift) partly (question Represents?; the « sign-relation » definition
remains). Registration in `worksite.yaml` belongs to Gs-3a.

---

## 5. Resume here — lot Gs-3 (notation), on the branch `gs3-notation`

**Branch** (Michel): `git checkout -b gs3-notation` from `main`; each sub-lot applied with `git am -3`, gated, then
`git push -u origin gs3-notation`; `main` untouched until the three pass, then fast-forward merge (rebase first if `main`
moved). On the branch the gate compares to `origin/main`: the reasoner sees every file changed since the branch began.

**Measured at `bb62368`**: 105 files, ~580 `_^`, ~580 `_$`, ~220 `_=`, 57 `_<>` (outside `_02_housekeeping`).

**Traps** (no blind replacement):
1. JS false positives: `` `cell_${lat}_${lon}` `` (`_$`), `(_=>1)` and minified `_=1012` (`_=`) are not tokens.
2. HTML: `_^/_$` → `_</_>` makes `</_` a closing tag → escape `&lt;` / `&gt;` in `.html` and in JS writing `innerHTML`.
3. Regex sources (`tscg_layercake_health_map.py`, tests, SHACL): rewrite the patterns, not the escaped text.
4. The swap: old `_=` and old `_<>` exchange — do it in one pass with placeholders, never in sequence.
5. Triskele: the Rust assembler parses `_^_NEW`, `_$_DEL`, `_^_ARENA_B` … — check the lexer accepts `<` / `>`, then
   `cargo build` + `cargo test` (not covered by the TSCG gate).

**Sub-lots**
- **Gs-3a** — M3 (GF, OW, EE, GG), M2 (+ the 6 `_=` of §4.3), M1_CoreConcepts, M0_Common, toolchain (regex, SHACL,
  tests), active docs (READMEs, `docs/reboot-kit/TSCG_ReferenceCorpus.md` and Bootstrap, current Smart Prompt, skills,
  CoreHypotheses, WS-3 README), `worksite.yaml` (item `M3_Gs_Operators_upgrade`, F7 / F8). Check: gate.
- **Gs-3b** — M0 instances (`.jsonld`, simulations `.js` / `.html`, case studies, tscg-tools) + NakamotoConsensus `_=`.
  Check: gate + pages load.
- **Gs-3c** — TriskeleToolchain (specifications, Rust `isa.rs`, `assembler.rs`, `cpu/mod.rs`, `arena.rs`, M0,
  `TscgFoundationGrammar/_static/M0_base16_grid.html`). Check: `cargo build`, `cargo test`.

Out of scope (history): preprint v6, old Smart Prompts, changelogs. Preprint v7 sections (`02_Architecture.md`,
`03_GenericConcepts.md`) still say EquilibriumPole — article worksite.

---

## 6. Next — after Gs-3

### 6.1 Parser (inventory: `claude/TSCG_M2_FormulaParser_Inventory_2026-12-17.md`)
Settled: Q1 typing is a grammar rule (× only Gt, + only Gm, Gs atoms only as `|` operands; MF002 = 3: Code, Language,
Signature); Q2 MF001 = 2 frozen as debt (Gradient « or », FeedbackLoop concept names); Q3 normal form (laws of M3; `_<>`
expands to `_< | _>`, `_=` stays one token, a mark value is a name); Q4 MF005 collision = strings of different concepts
+ the two poles of one pair; MF007 (new) = declared polarity without a polar form, 8 at HEAD (Imbrication, Identity,
Behavior, Tropism, Workflow, FeedbackLoop, ValueSpace, Polarity) — **severity open**. Open: Q5 names and placement, Q6
perimeter (consumers — health map, check_M1, metrics — moved onto the parser before the Formulas step). The 10 polar
pairs are concept pairs (Encoding / Decoding, Fusion / Fission, …).

### 6.2 Formulas step (M2 formulas rewritten with `**`, after the parser)
- Transducer — **decided**: `St × It × F**_> × F**_< × D | T` (with the Processor / Dissipation family).
- Balance — contextualized form to revisit (keystone: compensation of forces, no flow, no oscillation).
- Stase — candidate: reopen `T**_{}` read « time stopped » (a duration where nothing passes, not an instant); revise
  its examples (seed, spore — and frozen capital? — are latent `F**_<>`, not Stase).
- Earlier list (evening HandOver §5.4): Imbrication `St**_< × St**_>`, Tropism, Environment `L**_>`, Threshold,
  Alignment / Event / Threshold lose L-as-converging, FeedbackLoop.
- Governance: ≥ 3 M2 texts (comment or attribute, type in the formula) per marked token before M2 use; re-count after
  the exchange (the §5.2 « through-flow » texts now count for the expression `F**_> × F**_<`).

---

## 7. Debts (logged, not fixed)
- Ambivalence's `m3:openQuestion` (Calibration, « degree of Territory/Map fit ») may belong to Indifference.
- `m1:ConstraintBalance | _=` and other M1 / M0 usages read « neither » or « both » — check with the guiding reading.
- Keys still named « pole »: `underPole` / `equilibriumPole` / `overPole`, `pole_forms`, `positivePolePrimitive`;
  M2 / M0 vocabulary `m2:positivePole`, `m2:negativePole` (labels « positive / onset »), `m2:poleMapping`, `m0:pole`.
- Pole labels of the 10 polar pairs in three heterogeneous fields (`poleMapping`, `dualAspects`, none), inverted
  `p=0` / `p=1` → one structured field (Formulas step).
- `dualityOperator` skos:definition still « Dual type operator … negation »; Ss definition still « sign-relation ».
- Base of a polar pair equal to a plain formula: Composition ~ Polarity, Entropy ~ Adaptation (semantic question).
- M0_TriskeleToolchain: the nibble reason of « Base16 » (deferred from Gs, Q4).
- `test_bare_S_in_formula_is_one_result` fails at HEAD (fixture formula moved with Cluster).
- Carried from the 2026-12-16 evening HandOver §6 (unchanged): see that file.

---

## 8. Resume prompt (suggested)

> Lis le HandOver consolidé `_02_housekeeping/2026_12_18/TSCG_HandOver_2026-12-18_consolidated.md` (HEAD ou
> Project). Vérifie HEAD, crée la branche `gs3-notation`, puis prépare le sous-lot **Gs-3a** (§5) : nouvelle notation
> `_<` `_>` `_<>` `_=` dans M3, M2, M1, M0_Common, toolchain et docs actifs, table finale §4.2, les six formules de §4.3,
> l'item WS-3 `M3_Gs_Operators_upgrade`. Présente l'inventaire fichier par fichier avant d'écrire le patch.
