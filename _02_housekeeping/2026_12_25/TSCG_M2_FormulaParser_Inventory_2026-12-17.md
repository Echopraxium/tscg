# TSCG — M2 formula parser — inventory (2026-12-17)

**Author**: Echopraxium with the collaboration of Claude AI
**Against HEAD** `1deb6e9` (M3 lot « Gs » pushed: M3_GrammarFoundation 2.26.0, marks table 36 entries).
**Status**: inventory only, no file changed. Next tooling worksite of the evening HandOver (§5.3): the parser
is needed by the M2 lot using `**`, the collision check and the blind test.

---

## 1. What exists at HEAD

- **No parser of M2 formulas.** `m2:hasStructuralGrammarFormula` is checked only by three SHACL regex shapes
  in `check-M2/M2_MonoidalFormula_Schema_shacl.ttl` 0.2.0 (bare S/I, retired TeX, domain of `**`), mapped to G7.
  `check-M2/` holds nothing else. The M2 gate section counts D1, D5, G2, G8 only.
- **No collision check in the gate** (the only « collision » code is PATH_CHECK PC3, file-name case).
- **Precedent, M1** — `grammars/Fm2_notation.ebnf` 1.0.0 (75 lines) + `grammars/fm2_notation.py` (242 lines):
  single source of the notation; one function per production; generates the SHACL pattern (SHAPE 2b, a test
  asserts the file holds the generated one); used by `check_M1.py` (GCC/DCC 006–009, 011–013, counted by the gate).
- **Regex consumers of M2 formulas** (would misread `**` once M2 uses it):
  - `tscg_layercake_health_map.py` l.370+: tokens `_\^|_\$|…|[A-Z][a-z]?` — `D**_^` would count a Gs pole;
  - `check-M1/check_M1.py` `_dimensions` l.691: `[A-Za-z]+` ∩ DIMENSION;
  - `tscg_metrics.py` l.333+: NOT-1 gauge.

## 2. The M2 corpus at HEAD (measured)

- 74 concepts carry a formula; 84 formula strings (10 polar arrays `[f1, f2]`).
- Operators used: `×` in 79 strings, `|` in 70, `+` in 22. **No parenthesis, no `**`.**
- A tentative grammar (types of 𝕋₀, constants of 𝕂, `_=`, `**`, `×`, `+`, `|`) **rejects 2 strings**:
  - `m2:Gradient` — `"F × T  or  It × T"` (an alternative written « or »);
  - `m2:FeedbackLoop` — `"m2:Process × m2:Alignment × m2:Homeostasis"` (concept names; logged debt, morning item 2).
- **Typing** (× takes Gt operands, + takes Gm operands, Gs atoms only as `|` operands): **3 strings break it** —
  `m2:Code` `It × Ss`, `m2:Language` `Ss × F | K`, `m2:Signature` `It × Ss | V` (Ss, a Gs primitive, inside a
  Gt product — the F9 family, like Gradient's `F × T`). No `|`-operand mixes × and +.
- **Collisions** after a naive normal form (sort the factors of ×, the terms of +, the operands of |): **0**.
- `_=` appears in 6 formulas (Balance, TriadicBalance, Stase, Transducer, Storage, + 1).

## 3. Proposed shape (to confirm one by one)

1. **Grammar** `grammars/<name>.ebnf` — formula = s_operand { "|" s_operand }; s_operand = Gt product | Gm sum |
   Gs atom | constant; factor = type [ "**" constant ]; precedence `** > × > + > |`; polar array handled at JSON
   level (one string per pole).
2. **Parser** `grammars/<name>.py` — one function per production; reads the marks table from
   `M3_GrammarFoundation.jsonld` **of the same tree** (no copy); returns a normal form.
3. **Checker** `check-M2/check_M2.py`, wired in the gate (M2 engine section), codes frozen in golden_values.json.
   Codes proposed (names to choose):
   | Code | Finding | Severity | Expected at HEAD |
   |---|---|---|---|
   | MF001 | unparseable formula | ERROR | 2 (Gradient, FeedbackLoop) |
   | MF002 | operand of the wrong grammar (typing) | ERROR | 3 (Code, Language, Signature) |
   | MF003 | marked pair invalid or absent from the table | ERROR | 0 |
   | MF004 | non-canonical mark (`A**_^` for `A`) | WARNING | 0 |
   | MF005 | collision: two concepts with the same normal form | ERROR | 0 |
4. **Negative tests** (one per code) in `validator/tests/` or `check-M2/`.
5. Optional: generate the `MarkDomainShape` pattern from the grammar, as SHAPE 2b is generated for M1.

## 4. Open questions (one by one)
- **Q1** ✔ settled (Michel, 2026-12-18 00:08): **typing is a grammar rule** — × only Gt types, + only Gm types,
  Gs atoms only as `|` operands (M3 `operatorForms`: × intra-Gt closed on ASFID, + intra-Gm closed on REVOI).
  MF002 ERROR; 3 at HEAD (Code, Language, Signature) frozen as visible debt.
  Re-measured at HEAD `9ac19aa` (M2 16.64.3) after the pause: same figures (74 / 84 / 10; 2 unparseable; 3 typing).
- **Q2** ✔ settled (Michel, 2026-12-18 00:10): **frozen as debt** — MF001 = 2 (Gradient « or », FeedbackLoop concept
  names); the parser lot changes no M2 formula. Each concept is rewritten later in its own lot.
- **Q3** Normal form: which laws apply — commutativity and associativity of ×, +, | (yes, M3 axioms); neutrals
  `_1`, `_0`, `_{}` removed; `_*` absorbs; canonical marks rewritten; **`_=` expanded to `_^ | _$` or kept as one
  token** (M3 defines it as `_^ | _$`, with the reading « neither one nor the other »)?
  ✔ settled (Michel, 2026-12-18 00:16–00:18): **`_=` means « one AND the other »** (consistent with its M3
  definition `_^ | _$`) → the normalizer **expands `_=` to `_^ | _$`**. New element **`_<>` = « neither one nor the
  other »**, a **primitive constant of 𝕂** (no derivation: Gs has no complement) → Σ = 21 (23 with Gc); `_<>` joins
  Ω (mark values) and stays one token. A mark value (`A**_=`) is a name, never expanded.
  **This reverses the HandOver 2026-12-16 evening §4.1 reading pushed in the M3 lot « Gs »** → a corrective M3 lot is
  needed before the parser (see claude/TSCG_Lot_M3_Gs_Inventory_2026-12-16.md §6). Storage and TriadicBalance
  (`_=` read « both ») are no longer debt.
- **Q4** Collision scope: between concepts only, or also the two poles of one polar array (`f1` ≡ `f2`)?
  ✔ settled (Michel, 2026-12-18 16:24): **MF005 collision** = strings of different concepts + the two poles of one
  pair (`f1 ≡ f2`); the 10 formula pairs are concept pairs (Encoding/Decoding, Fusion/Fission, …). **MF007 (new)**:
  declared polarity (`m2:hasPolarity` ≠ neutral) without a polar form — 8 at HEAD (Imbrication, Identity, Behavior,
  Tropism, Workflow, FeedbackLoop, ValueSpace, Polarity); severity open. Pole labels (3 heterogeneous fields
  `poleMapping` / `dualAspects` / none, inverted p=0/p=1) → one structured field: **M2 debt, M2 lot**, not the parser lot.
  Note: base of a polar pair equal to a plain formula (Composition ~ Polarity, Entropy ~ Adaptation) — semantic
  question for the M2 lot.
- **Order** ✔ changed (Michel, 2026-12-20 13:35): **the parser is brought forward**, before the rest of Gs-3
  (HandOver 2026-12-18 §6 had it after). Consequence: the parser meets the Gs notation **before** the swap
  `_^ _$ _= _<>` → `_< _> _<> _=`; its Gs token table must therefore be read from `M3_OdinsWisdom` /
  `M3_GrammarFoundation` of the same tree (no hard-coded token), so that Gs-3 changes the parser's input, not
  its code. To check at start: state of the branch `gs3-notation` (Gs-3a applied or not).
- **Q3 addendum** (2026-12-20, from the typing decision QE4 = (b), see
  `claude/TSCG_Gs3_Item_EmptyStereopsis_2026-12-20.md`): `|` has codomain Gs and `x | _{} = x` holds for x ∈ Gs
  only. The normalizer may drop `_{}` only when the rest of the `|`-expression is already in Gs; a lone
  `x | _{}` with x ∈ Gt ∪ Gm is the framing ι(x) and is kept.
- **Q5** ✔ settled (Michel, 2026-12-20): `grammars/M2_formula_notation.ebnf`, `grammars/m2_formula.py`,
  `check-M2/check_M2.py`, codes MF001–MF007 (MF006 unassigned).
- **Q6** Perimeter: parser + checker + tests only; consumers (health map, check_M1, metrics) moved onto the
  parser in a later lot, before the M2 lot using `**`? — **taken as default in the 2026-12-20 lot** (consumers
  untouched), to confirm.

## 5. Delivered (2026-12-20, mbox `TSCG_M2_formula_parser_2026-12-20.mbox`, 2 commits on `b009614`)
- `grammars/M2_formula_notation.ebnf` 0.1.0, `grammars/m2_formula.py` 0.1.0 (no token in code: alphabet and
  marks table read from M3), `check-M2/check_M2.py` 0.1.0, `validator/tests/test_m2_formula.py` (6/6, incl.
  a renamed-M3 test simulating Gs-3), `run_all_layers.py` 1.12.0 (section M2_FORMULAS).
- Commit 2 freezes the first capture: errors 5 (MF001 2, MF002 3), warnings 8 (MF007 8). Gate PASS
  (`--no-reasoner`; no ontology file changed).
- Still open: MF007 severity (WARNING in the lot), Q6 confirmation.
