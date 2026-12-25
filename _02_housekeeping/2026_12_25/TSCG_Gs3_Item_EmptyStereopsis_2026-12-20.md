# TSCG — Lot Gs-3, item « EmptyStereopsis » — drop the reading `_{}` ≈ `_1 | _0`

**Date**: 2026-12-20 · **Author**: Echopraxium with the collaboration of Claude AI
**Base**: HEAD `b009614` (read 2026-12-20). Versions at HEAD: `M3_GrammarFoundation` 2.27.0, `M3_OdinsWisdom` 1.19.0.
**Decision source**: Michel, 2026-12-20 (conversation « langage sur M3 / implication ») — « `_{} = _1 | _0` me semble absurde ».
**Companion of**: `claude/TSCG_Gs3a_Inventory_2026-12-18.md` (same files, same version bumps; tokens below are
written in the OLD notation `_^ _$ _=`, the Gs-3a swap applies on top).

Status: **proposal** — not applied. Goes through the diagnosis pipeline and `run_all_layers.py` like any M3 change.

---

## 1. Decision

`_{}` (StereopsisEmptySet, EmptyStereopsis) stays a **primitive constant of 𝕂, neutral of `|`**, and receives
**no reading in terms of other constants**. The reading « EmptyTerritory | EmptyMap (`_1 | _0`) » is removed
everywhere in active text.

## 2. Rationale

1. **Algebra.** `_1` is neutral for `×` only, `_0` for `+` only. `_1 | _0` is therefore an ordinary `|`-fusion of
   two constants, irreducible in the free monoid; identifying it with the neutral of `|` would need an axiom
   linking the three monoids — which HEAD excludes (« a neutral is specific to its monoid »). The GF comment
   (l. 886) already states the premise and keeps the conclusion it refutes.
2. **Semantics.** A neutral is the *absence of contribution* of its operation (`x | _{} = x`: nothing is fused),
   not the operation applied to two empties. `_1 | _0` is a particular, degenerate correspondence (an empty
   territory read by an empty map), not the absence of correspondence.
3. **Metaphor.** « Divergent Strabismus » = two non-empty images that do not fuse — each stays as it is. That
   matches `x | _{} = x` and contradicts `_1 | _0` (two empty images). The metaphor is **kept** (WS-15 decision
   « Strabismus kept »); only its gloss is re-anchored.
4. **Existing evidence.** WS-15 decision record (« Degeneracy inside M3 », argument 3) found that with every
   score at 0 — i.e. read as `_1 | _0` — EmptySet and UniversalSet collapse to the same δ₁. The reading was
   already the foundation of a contradiction.
5. **False parallel.** OdinsWisdom justifies Ambivalence by « as StereopsisEmptySet = EmptyTerritory | EmptyMap,
   `_=` = `_^ | _$` ». The parallel fails: `_=` *is* a fusion of two elements (derived), `_{}` is not (primitive).
   This analogy is the likely origin of the confusion `_{}` ↔ `_^ | _$` noticed on 2026-12-20.
6. **Forward-looking.** If an implication `⊸` is ever studied for `|` (open research thread, see §6), its unit
   gives `_{} ⊸ B ≅ B`; a cross-monoid reading of `_{}` would smuggle a link between the three monoids into the
   logic.

---

## 3. Changes — active text

### 3.1 `ontology/M3_GrammarFoundation.jsonld` (2.27.0 → bump shared with Gs-3a)

| Line | Key | HEAD | Proposed |
|---|---|---|---|
| 886 | `rdfs:comment` | « … A primitive constant of 𝕂, not derived: _1 and _0 are neutral for × and + only, so EmptyTerritory \| EmptyMap is a reading, not a definition. » | « Neutral element of \|: x \| StereopsisEmptySet = x for all x. A primitive constant of 𝕂, not derived and given no reading in other constants: _1 and _0 are neutral for × and + only, and _1 \| _0 is an ordinary (degenerate) fusion, not the neutral of \|. » |
| 891 | `semantics` | « Divergent Strabismus — Territory and Map share nothing; read as EmptyTerritory \| EmptyMap (_1 \| _0) » | « Divergent Strabismus — nothing is fused: the other side contributes nothing (x \| _{} = x). » |

### 3.2 `ontology/M3_OdinsWisdom.jsonld` (1.19.0 → bump shared with Gs-3a)

| Line | Key | HEAD | Proposed |
|---|---|---|---|
| 59 | `neutral_element_semantic` | « Divergent Strabismus — read as EmptyTerritory \| EmptyMap (_1 \| _0); a reading, not a definition » | « Divergent Strabismus — nothing is fused (x \| _{} = x); a primitive constant, no reading in _1 / _0 » |
| 76 | `analogy` (Ambivalence) | « As StereopsisEmptySet = EmptyTerritory \| EmptyMap is the neutral element, _= = _^ \| _$ is the ambivalence element … » | **delete** (false parallel, §2.5) — or replace by the Gt analogy of l. 372 (**QE3**) |
| 326 | `rdfs:comment` | « … A primitive constant (𝕂), not derived — EmptyTerritory \| EmptyMap is a reading. Divergent Strabismus — … » | « … A primitive constant (𝕂), not derived, with no reading in other constants. Divergent Strabismus — nothing is fused. » |
| 329 | `m3:visual` | « Black + Empty pentagon — absence of all Territory and Map types » | « Black + Empty pentagon » (as in GF; the tail is the `_1 \| _0` reading in disguise) |
| 330 | `m3:semantics` | « Divergent Strabismus — Territory and Map share nothing. Opposite of StereopsisUniversalSet. » | « Divergent Strabismus — nothing is fused. Opposite of StereopsisUniversalSet. » |
| 371 | `m3:analogyInGs` | « As StereopsisEmptySet is read EmptyTerritory \| EmptyMap, _= = _^ \| _$ is … » | **delete** (§2.5); `m3:analogyInGt` (l. 372, Process) kept |

### 3.3 READMEs (follow the `.jsonld`)

| File | Line | HEAD | Proposed |
|---|---|---|---|
| `M3_GrammarFoundation_README.md` | 158–159 | « **Asymmetric:** left side = Territory/Bicephalous expression, right side = Map/Bicephalous expression. » — **stale**: contradicts the axiom `stereopsis_commutativity` (`a \| b = b \| a`) | « **Commutative** (`a \| b = b \| a`): the Territory / Map role of an operand is carried by its type (Gt, Gm, Gs), not by its position. » (Michel, 2026-12-20: « \| est commutatif ») |
| `M3_GrammarFoundation_README.md` | 161 | `_{}` = EmptyTerritory \| EmptyMap (`_1 \| _0`) — **stale equation** | « EmptyStereopsis `_{}` — a primitive constant of 𝕂, no reading in `_1` / `_0` » |
| `M3_GrammarFoundation_README.md` | 217 | `EmptyStereopsis read as EmptyTerritory \| EmptyMap` | delete the line; keep 218 (Universal) — see **QE2** |
| `M3_GrammarFoundation_README.md` | 223 | `EmptyStereopsis → Divergent Strabismus — neutral` | kept |
| `M3_OdinsWisdom_README.md` | 71 | « … a primitive constant, read as EmptyTerritory \| EmptyMap (`_1 \| _0`) » | « … a primitive constant, no reading in `_1` / `_0` » |
| `M3_OdinsWisdom_README.md` | 253 | « A primitive constant of 𝕂, read as EmptyTerritory \| EmptyMap — a reading, not a definition. » | « A primitive constant of 𝕂 — nothing is fused. » |
| `M3_OdinsWisdom_README.md` | 256 | « *Divergent Strabismus* — Territory and Map share nothing. » | « *Divergent Strabismus* — nothing is fused. » |

### 3.4 Changelogs
One `versionNotes` sentence in each of the two `.jsonld`, in the Gs-3 entry:
« EmptyStereopsis `_{}`: the reading EmptyTerritory | EmptyMap (`_1 | _0`) is removed — `_1 | _0` is an ordinary
degenerate fusion, not the neutral of |; the Ambivalence analogy built on it is deleted (Michel, 2026-12-20). »

---

## 4. Not touched (records / other worksites)

- `docs/CoreHypotheses/TerritoryMap_Dichotomy.md` l. 208–216 (δ₁ table « δ₁ ≈ 1 → Divergent Strabismus »):
  δ₁ already detached from the special elements by WS-15 SF-3; this doc is a hypothesis essay — flag only.
- `docs/papers/preprints/v7_sections/AD_FormalDetails.md` l. 8: article worksite (`tscg-article-pipeline`), next revision.
- `ontology/docs/_01_Worksite/WS-15/EpistemicGap_Feasibility_DecisionRecord_Draft.md` l. 301: a record — untouched;
  it is cited here as evidence.
- `ontology/StructuralGrammar/StructuralGrammar_MonoidalOperators_README.md` l. 193/200: metaphor only, no `_1 | _0` — kept.
- Changelogs / `versionNotes` / `_02_housekeeping`: history.

---

## 5. Questions (one at a time)

- **QE1** — Status of the expression `_1 | _0` itself: well-formed (Territory left, Map right) and left as an
  ordinary unnamed expression (proposal — naming it would be overfitting), or declared ill-formed?
- **QE2** — The Universal Set keeps its reading « all of 𝕋₀ at once ». By the same logic (a reading in other
  symbols that would need `|` idempotent), should it lose it too, for symmetry? Proposal: keep for now (it is
  explicitly a « degenerate limit »), revisit with QE1.
- **QE3** — OW l. 76 `analogy`: delete, or replace by the Gt analogy (« as F × D names Process, `_^ | _$` names `_=` »)?
  Proposal: replace — the Gt analogy is sound.
- **QE4** — Typing of `|` (found 2026-12-20). HEAD declares `×` : Gt × Gt → Gt and `+` : Gm × Gm → Gm (closed — so
  `_1 × _0`, `_0 + _1` are ill-formed by typing), but `|` : (Gt ∪ Gm ∪ Gs)² → **Gs**, together with
  `x | _{} = x` **for all x**. For `x = A × St` ∈ Gt the two sides have different types. Two exits:
  **(a) embedding** — every Gt / Gm expression is also an element of Gs (a one-eyed, degenerate stereopsis);
  Gt, Gm become subtypes of Gs; **(b) restriction** — the neutral law holds for x ∈ Gs only (then
  `A × St | _{}` ≠ `A × St`). Commutativity (confirmed) does not decide between them; it does make the carrier
  of `|` a multiset of typed factors, which reads more naturally with (a). Not part of Gs-3a: an axiom/typing
  decision, own item once Michel decides.
  **→ Decided (Michel, 2026-12-20): (b) restriction** — « to look with one eye is already something other than
  the thing ». Consequences (to write as an M3 axiom change, own lot, full pipeline):
  - axiom `stereopsis_neutral`: « x | StereopsisEmptySet = x **for all x ∈ Gs** »;
  - `_{}` gains a role: fusing with it is the **framing** of a Gt / Gm expression into Gs,
    `ι(x) = x | _{}` (x ∈ Gt ∪ Gm), with `ι(x) ≠ x`; framing twice adds nothing (`ι(x) | _{} = ι(x)`, since ι(x) ∈ Gs);
  - `stereopsis_absorbent` unaffected (result in Gs);
  - `A | St` (two Gt operands) stays well-formed and is a Gs object distinct from `A × St`.

## 5b. Finding — M2 formulas ill-typed at HEAD (independent of QE4)

Check run 2026-12-20 on `M2_GenericConcepts.jsonld` at `b009614` (64 `m2:hasStructuralGrammarFormula` read; marks
`**…` stripped): with `×` : Gt × Gt → Gt as declared, these put a **Gs primitive under `×`**:

| Concept | Formula | Ill-typed factor |
|---|---|---|
| `m2:Code` | `It × Ss` | `Ss` (Gs) |
| `m2:Language` | `Ss × F \| K` | `Ss` (Gs) |
| `m2:Gradient` | `F × T  or  It × T` | `T` (Gs) — also cited as an example in the GF README (« F × T = Gradient (Territory × Gs) ») |
| `m2:Signature` | `It × Ss \| V` | `Ss` (Gs) |

Plus `m2:FeedbackLoop` = `m2:Process × m2:Alignment × m2:Homeostasis`: `×` between **named concepts** — a combo
written with the Gt monoid, which the Fm2 rule forbids (« `x` is reserved to the Gt monoid and never overloaded »).
No `+` violation found.

**Minimal rewrite proposal (`×` → `|` on the ill-typed factor), collision-checked 2026-12-20** against the 64 HEAD
formulas (token multisets): no collision.

| Concept | HEAD | Proposal | Remark |
|---|---|---|---|
| Code | `It × Ss` | `It \| Ss` | comment speaks of *transformation between domains* → arrow candidate (§6) |
| Language | `Ss × F \| K` | `Ss \| F \| K` | |
| Gradient | `F × T  or  It × T` | `F \| T` (one formula) | « or » = two formulas in one string, itself a defect; `It \| T` variant to decide; note `Process` = `D × F \| T` = Gradient's `F \| T` plus D |
| Signature | `It × Ss \| V` | `It \| Ss \| V` | = Code's factors `\|` V (« a code, evaluated, identifies ») — reading to confirm |
| FeedbackLoop | `m2:Process × m2:Alignment × m2:Homeostasis` | `Fm2(Process, Alignment, Homeostasis)` | combo notation |

**→ Approved (Michel, 2026-12-20)**: the five rewrites above. Stated rule (Michel): « It × Ss is ill-formed. It makes
no sense to combine types of different grammars with × or +; only | has that privilege. » — i.e. `×` takes Gt
operands only, `+` Gm operands only (Gs types included in the ban: `Ss`, `T`, `K`, `L`, Choice tokens, and any
`T**ω` / `L**ω` mark), `|` takes any. This is exactly the HEAD domain declaration of `operator_grammar_types`; what
is missing is an **executable check**: a SHACL / parser rule typing each operand per monoid (to add to the M2
formula schema via `tscg-generate-mn-grammars`, with the 4 HEAD formulas as failing fixtures).
**Correction (same day, after reading the record):** this rule was **already settled** on 2026-12-18 00:08
(`claude/TSCG_M2_FormulaParser_Inventory_2026-12-17.md` Q1; HandOver 2026-12-18 §6.1) as parser code **MF002**
(typing), expected 3 at HEAD (Code, Language, Signature). Gradient is counted under **MF001** (unparseable: « or »),
FeedbackLoop too (concept names). So the executable check is the **parser**, planned after Gs-3 — not a new SHACL
regex shape (regex cannot follow the precedence `** > × > + > |` reliably; the M1 precedent is parser-first, SHACL
pattern generated from it). The rewrites approved today go to the « Formulas » step (HandOver §6.2), each in its
own lot (parser Q2).
**New input for parser Q3 (normal form), from QE4 = (b):** `_{}` may be dropped from a `|`-expression only when
another operand is already in Gs (e.g. a Gs atom, or ≥ 2 operands); a lone `x | _{}` with x ∈ Gt ∪ Gm is the
framing ι(x) and must be kept.

These are M2 changes (diagnosis pipeline + gate), not Gs-3a; the obvious rewrite
(`×` → `|`) changes meaning under (b) and must be decided concept by concept. The SHACL M2 shapes evidently do not
type operands per monoid — a candidate shape for `tscg-generate-mn-grammars`.

## 6. Context — the thread that raised it

Conversation 2026-12-20 « programming language on M3 / implication »: M3 has the commutative-Lambek *types*
(free commutative monoids, no idempotence → resource-sensitive, compatible with linear logic) but no entailment
`⊢` and no residual `⊸` (0 occurrences at HEAD). Open question before anything else: what does `X ⊢ Y` mean in
TSCG — transformation (« X can become Y », Petri-net / chemical-machine reading) or justification? Candidate
types: `Gt ⊸ Gm` = Φ internalised (instrument), `Gm ⊸ Gt` = Ψ internalised (effector), `Ψ ∘ Φ : Gt ⊸ Gt` = a
regulation loop. Constraint: `Fm2`/`Fm1m2` must stay outside `⊸` (emergence does not compose). Related record:
WS-15 « Curry-Howard: Poclet = proof term ».

## 7. Check
Same as Gs-3a §9: `git am -3` → `python run_all_layers.py`; reasoner on the two M3 files. Expected: no new finding
(text-only change, no axiom touched).
