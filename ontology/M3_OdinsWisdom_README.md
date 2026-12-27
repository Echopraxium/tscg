# M3_OdinsWisdom.jsonld

**Version:** 1.5.0
**Layer:** M3
**Type:** Stereopsis Grammar (Gs) — Reification of stereopsic synergy
**Created:** 2026-05-18
**Last Modified:** 2026-07-23
**Author:** Echopraxium with the collaboration of Claude AI

---

## 🎯 Role

**M3_OdinsWisdom (Gs, Stereopsis)** is the **reification of stereopsis** — the
formal algebraic structure that emerges from the two passages between Territory
Grammar Gt (Eagle Eye) and Map Grammar Gm (Sphinx Eye): **observation** Φ
(Territory → Map) and **interpretation** Ψ (Map → Territory).

```
Stereopsis = the depth perception born from binocular fusion
           = what the two TSCG eyes create together
           = formally: the Gs monoid (Gs, |, EmptyStereopsis)
```

**Key insight:** The stereopsic architecture (Eagle Eye + Sphinx Eye) remains
the foundational metaphor — two eyes, two perspectives. Stereopsis is the
**synergy** that emerges from their fusion. Gs **reifies** that synergy as a
first-class algebraic structure with its own operator (|), neutral element
(EmptyStereopsis), and its **primitive alphabet 𝕋₀(|)** — 6 primitives:
`{T, _<, _>, K, Ss, L}` (acronym: **TKSL** for the 4 nominal primitives + the Choice _</_>).

---

## 📐 Stereopsis Grammar Gs — 𝕋₀(|)

**Gs monoidal operator | :**
```
|  :  (Gt ∪ Gm ∪ Gs)_expr × (Gt ∪ Gm ∪ Gs)_expr  →  Gs_expr
```

| operates universally across all three grammars, always producing
a stereopsic (Gs) type expression.

**𝕋₀(|) = {T, _<, _>, K, Ss, L} — 6 primitives**

| Idx | Symbol | Name | Question | Role |
|---|---|---|---|---|
| 0 | **T** | Temporality | When? | Temporal interface Gt↔Gm |
| 1 | **_<** | Instinctive | *(Choice)* | First of an arbitrary pair — reading fixed by position or declared labels |
| 2 | **_>** | Considered | *(Choice)* | Last of an arbitrary pair — alone, carries irreversibility |
| 3 | **K** | Knowledge | What? | Cognitive contextualisation of It |
| 4 | **Ss** | Symbol *(Stereopsic)* | Represents? | What the symbol stands for |
| 5 | **L** | Localizability | Where? | Position relative to a reference — never metric |

**TKSL acronym** — the 4 nominal Gs primitives (T, K, Ss, L). The Choice options _</_>
(Instinctive / Considered, an arbitrary pair) are not included in the acronym.

**Example formulas (with St/It/O indexation):**
```
A × St × It | R + O | _<  =  Coherence      (Gs + first pole)
F × T                      =  Gradient        (Territory × Gs primitive T)
It | V + O + R + Im       =  ValueSpace      (Territory | Map)
St × It | L                =  Node/Component  (structure+info, located)
It × Ss                    =  Code            (information encoded as symbol)
Ss × F | K                 =  Language        (symbol-flow in knowledge context)
A × St × F | L**_<         =  Homeostasis     (attractor+structure+flow, its inside kept stable)
A × St × F | _<>            =  Balance         (equilibrium — _<> = _< | _>)
A × F × D | _<>             =  TriadicBalance  (3-state optimum)
```

**Neutral element:** `m3:odins_wisdom.StereopsisEmptySet` = `_{}` — a primitive constant, no reading in `_1` / `_0`

---

## 🆕 v1.3.0 — Derived Gs Elements

### DerivedGsElement — a new category

A **DerivedGsElement** is a named constant of the Gs monoide that is expressible
from primitives of 𝕋₀(|) via the `|` operator. It is **not a primitive** —
it does not extend 𝕋₀.

```
DerivedGsElement  ≠  new primitive
                  =  named expression in 𝕋₀(|)

Analogy in Gt:  F × D  names  m2:Process   (derived expression, not new primitive)
Analogy in Gs:  _< | _>  names  _<>         (derived element, not new primitive)
```

𝕋₀ is **unchanged** when adding DerivedGsElements.

### _<> — Ambivalence, _>< — Neutral, _(.) — Oscillation (the three equilibria)

```
_<>   =  _< | _>   (Ambivalence — one AND the other at once; derived)
_><               (Neutral — neither one nor the other; primitive constant of 𝕂)
_(.)              (Oscillation — one and the other in turn; primitive constant of 𝕂)
```

| Property | Value |
|---|---|
| Symbol | `_<>` |
| Name | Ambivalence |
| Definition | `_< | _>` |
| Type | `m3:DerivedGsElement` |
| 𝕋₀ impact | None — derived, not primitive |

**Semantics** (Michel, 2026-12-20 — three equilibria, one reading each): `_<>` reads **one and the other at once**
(its definition `_< | _>`: forces present and compensated, no motion). Its antonym `_><` (**Neutral**, « point mort »;
was Indifference) reads **neither one nor the other** — no force, no motion; it has no derivation (Gs has no complement),
so it is a primitive constant of 𝕂. `_(.)` (**Oscillation**) reads **one and the other in turn** — a bounded motion
around a centre (the dot), within a perimeter (the parentheses), without effect outside; no derivation either (Gs has no
operator of succession), a primitive constant of 𝕂. Together with `_<` (Instinctive) and `_>` (Considered) they form the
**Choice** of Gs (replaces « pole »).

**Triadic pattern** — a gearbox:

```
_<   →  first option (e.g. forward gear)
_><  →  neither one nor the other (e.g. neutral: no gear engaged)
_>   →  last option  (e.g. reverse gear)
```

**Usage in M2:**
- `m2:Balance = A × St × F | _<>`
- `m2:TriadicBalance = A × F × D | _<>`

(Both read « one and the other at once »: the opposed tendencies compensate.)

**Open question (deferred)**: Does _<> require a new Gs primitive (C=Calibration,
As=Adjustment, N=Normativity) to fully encode the *degree* of Territory/Map fit?
Current solution (_<> as DerivedGsElement) is sufficient for the current M0 corpus.
Any new generator of 𝕋₀ follows the governed extension (`m3:grammar_foundation:TypeSystem`).

---

## 🔭 T — Temporality

**T (Temporality)** answers: *When?* — its marks (`T**_<` / `T**_>` / `T**_<>`: the motion intensifies / slows down / keeps a constant rate) are in the central marks table, `m3:grammar_foundation:ExternalCompositionLaw`.

The temporal inter-grammar mediator — bridges Territory's dynamic `D` (state
evolution) with Map's recording of temporal observations. Key: `T` is a
**relational** primitive (bridges Gt↔Gm), unlike `D` which is pure Territory.

```
D  (Territory)  =  "the system state evolves"
T  (Gs)         =  "when does this Gt↔Gm correspondence occur?"
```

**Formula role**: `F × T = m2:Gradient` — the most common T-containing formula.
Gradient captures variation of a flux **in time** (temporal derivative F→Gm).

---

## 🔭 _< and _> — Instinctive and Considered (the Choice)

**_< (Instinctive)** and **_> (Considered)** are the two options of a **Choice** — Odin's choices, a hot / cold choice (instinct first,
consideration last). The names are a choice made to preserve the metaphorical vocabulary of Gs,
**not a reading**: it remains an **arbitrary pair** — 0/1, true/false, first/last,
min/max, +/− (mnemonic: `<` start, `>` end). Their reading is fixed by syntactic
position or by the declared labels of the polar concept, never by prose. The readings are
instances of the pair, not rival definitions; the fourth is a passage and its return
(encode / decode, fusion / fission, composition / decomposition). Alone, `| _>` carries irreversibility.

They appear as suffixes in formula expressions:

```
expr | _<   →  first option
expr | _>   →  last option
```

**Key distinction from T, K, Ss, L**: the Choice options are not inter-grammar
mediators answering a transcendental question — they **select an option**
of an already-complete expression. Hence excluded from TKSL acronym.

**Equilibria**: `_<> = _< | _>` — Ambivalence, one and the other at once (derived, v1.3.0); `_><` — Neutral, neither one nor the other (primitive constant of 𝕂, 1.19.0; renamed 1.20.0); `_(.)` — Oscillation, one and the other in turn (primitive constant of 𝕂, 1.20.0).

---

## 🔭 K — Knowledge

**K (Knowledge)** answers: *What?*

The cognitive inter-grammar mediator — contextualises raw Territory Information
(`It`) into Map-level meaning. K is the Gs primitive that formalises the
Bateson sense: *"a difference that makes a difference."*

```
It  (Territory)  =  raw data
K   (Gs)         =  "what does this It mean in a Map context?"
```

Theoretical basis: Maturana/Varela (cognition as enaction), Husserl
(intentionality), Peirce (interpretant), Bateson (meaningful difference).

---

## 🔭 Ss — Symbol (Stereopsic)

**Ss (Symbol/Stereopsic)** answers: *Represents?* — what the symbol stands for.

The semiotic inter-grammar mediator — the sign-relation between a Territory
entity (signifier) and a Map meaning (signified). Formalises Peirce's triad
(sign / object / interpretant) at the M3 level.

**Notation disambiguation (SC-2 rule, v1.5.0)**: `S` and `I` are **always**
monoid-subscripted in **every atom formula** — they are the only letters that collide
across the three grammars:

| Bare | Subscripted | Monoid | Meaning |
|---|---|---|---|
| `S` | `St` | Gt | Structure (Territory) |
| `S` | `Ss` | Gs | Symbol (Stereopsic) |
| `I` | `It` | Gt | Information (Territory) |
| `I` | `Im` | Gm | Interoperability (Map) |

`A`, `F` and `D` stay **bare** — no collision.

**Scope**: atom formulas only (`m2:hasStructuralGrammarFormula`). Combos carry a
function signature (`Fm2`/`Fm1m2`) whose arguments are **named concepts**, never
primitives — no subscript applies there. ASFID/REVOI scoring terminology is unaffected.

> **Retired rule (pre-v1.5.0)**: indexation used to be *context-dependent* — bare in
> pure-Territory formulas, indexed only in formulas containing `|`. That gave one
> primitive two spellings depending on its neighbours: ambiguous to read, impossible
> to check mechanically.

---

## 🔭 L — Localizability

**L (Localizability)** answers: *Where?*

Position — where something is (an object, a target, a destination; also a rank),
relative to a reference: inside, outside or on the boundary (marks `L**_<` / `L**_>` /
`L**_<>`, central marks table). Topological or ordinal, **never metric** (no distance,
no coordinates).

```
St  (Territory)  =  how parts are arranged among themselves
A   (Territory)  =  that a target attracts (A) or repels (A**_>)
L   (Gs)         =  where one given thing is, relative to a reference
```

The former reading of L as convergence toward an Attractor (Wiener, Ashby) moved to
A and its marks (M3 lot « Gs », 2026-12-17).

---

## 🔵 Special Elements

### Neutral element — StereopsisEmptySet `_{}`

```
x | EmptyStereopsis  =  x  for all x       (x | _{} = x)
A primitive constant of 𝕂 — nothing is fused.
```

*Divergent Strabismus* — nothing is fused. Opposite of Universal.

### Pseudo-absorbent — StereopsisUniversalSet `_*`

```
StereopsisUniversalSet | a  =  StereopsisUniversalSet     (_* | a = _*)
A primitive constant of 𝕂, read as 𝕋₀(×) ∪ 𝕋₀(+) ∪ 𝕋₀(|) — all 16 generators at once.
```

*Convergent Strabismus* — degenerate limit: everything is said, nothing means
anything (Borges 1:1 map paradox). NOT a semantic ideal.

### DerivedGsElement — Ambivalence _<> (v1.3.0; renamed 1.19.0)

```
_<>  =  _< | _>   (Ambivalence — named derived constant)
```

See [v1.3.0 section](#-v130--derived-gs-elements) above.

---

## 🔭 Stereopsis Metaphor

Binocular vision creates **depth** from two slightly different flat images:
- Left eye (Eagle Eye / Territory) sees one perspective
- Right eye (Sphinx Eye / Map) sees another
- Brain fuses them → **depth perception** (stereopsis)

Analogously in TSCG:
- Eagle Eye measures Territory (ASFID)
- Sphinx Eye qualifies Map (REVOI)
- Stereopsis fuses them → **systemic depth** — understanding that exists
  in neither perspective alone

**Gs is this depth, formalized.**

---

## 🔭 Why "Odin's Wisdom" — the observer

Odin gives one eye to Mímir's well to gain wisdom: the sacrificed eye stays in
the well (the Map), the remaining eye looks at the world (the Territory). His
wisdom is not sharper sight but knowing that his sight is partial, and what it
cost. This is the stance of the **second-order observer** (von Foerster;
Maturana & Varela): the observer is part of the description.

There is **one Stereopsis** (Gs), the composition of the two views — the
instrument. Two roles must not be confused:

- **Inside the model, Odin is a second-order map** — a map that holds the place
  of the observer — and acts as a co-driver, a guide. Like a navigator or a
  GPS, he locates, reads the Map and raises warnings (*refuel*, *storm
  ahead*). He never decides and never evaluates.
- **Outside the model, the user is the second-order observer proper and
  decides** — with the observers of the mock-up,
  at least one of them human. Facing the Territory, the user reacts to the
  unforeseen, may overrule the Map, and negotiates the best trajectory. The
  user is the only legitimate evaluator
  (`docs/CoreHypotheses/LayerCake_Models_The_Kit.md` §6).

Odin is to the user what the Map is to the Territory. The model may hold a map
of the observer; it never becomes the observer — so it cannot evaluate itself.

This reading of the myth is an interpretation, in the metaphoric vocabulary.

---

## 📚 Key Takeaways

1. **Reification of stereopsis** — not a third head, but the formal algebraic
   structure of what two heads produce together
2. **Gs monoid** (Gs, |, EmptyStereopsis) — closes the structural gap
3. **Gs alphabet** — 𝕋₀(|) = {T, _<, _>, K, Ss, L} — **6 primitives**
4. **TKSL acronym** — 4 nominal Gs primitives (T, K, Ss, L), each answering
   a transcendental question
5. **5-5-6 asymmetry** — Gs has 6 primitives vs 5 for Gt/Gm; semantically justified
6. **Notation convention (SC-2)** — `S`/`I` always subscripted in every atom formula
   (`St`/`Ss`, `It`/`Im`); `A`/`F`/`D` bare; ASFID/REVOI scoring unaffected
7. **| is universal** — operates across all three grammars, always produces Gs types
8. **DerivedGsElement** (v1.3.0) — named Gs constants derived from primitives;
   𝕋₀ unchanged. First instance: `_<> = _< | _>` (Ambivalence)
9. **Divergent/Convergent Strabismus** — documentation metaphors for Empty/Universal

**Stereopsis is where Territory and Map fuse into something neither is alone.** 🔭

---

## 📋 Changelog

| Version | Date | Changes |
|---|---|---|
| **1.5.0** | 2026-07-23 | **SC-2 STEP 1 — notation convention revised at the source.** `m3:notation_disambiguation` no longer states the retired hybrid-only rule. New rule: `S` and `I` are **always** monoid-subscripted in **every atom formula** (`St`/`Ss`, `It`/`Im`); `A`/`F`/`D` stay bare. Scope: atoms only — combo signatures take named concepts, not primitives. The old rule gave one primitive two spellings depending on its neighbours: ambiguous to read, unenforceable mechanically. Also corrected: the `m2:Balance` example read `A × S × F | _0`, now `A × St × F | _0`. Closes the contradiction opened by `M3_EagleEye` 2.10.0 (SC-2 step 2). NEXT: step 3 (SHACL `FormulaShape`), then step 4 (43 M2 atom formulas, gauge NOT-1 → 0). |
| **1.4.0** | 2026-07-23 | **VOC/B1 — 19 properties declared.** This file used **24 `m3:*` keys with 0 declared**; 19 are now `owl:AnnotationProperty`: `role`, `semantics`, `symbol`, `grammar`, `visual`, `usage`, `derivation`, `formula_role`, `independence`, `analogyInGt`, `analogyInGs`, `pairWith`, `triadicPattern`, `theoretical_basis`, `transcendentalQuestion`, `openQuestion`, `rejected_names`, `notation_note`, `notation_disambiguation`. **Declaration only** — no usage, no data changed. HELD: `definition`, `examples` (Family-A candidates → `skos:definition`/`skos:example`), `epistemicGap`. EXCLUDED: `typeSymbol`/`typeIndex` (already defined in `M3_GenesisGrammar` — would have been an STR-1 duplicate). FLAGGED: `pairWith` carries a string where an `@id` is expected (latent reference defect). Also `m2:changelog` → `m3:changelog` (layer inversion + CTX-1). |
| **1.3.1** | 2026-07-18 | @context hygiene fix (CTX): `m3` prefix made **absolute** (`.../ontology/M3_GenesisGrammar.jsonld#`). It was relative and, with `@vocab`=owl#, resolved `m3:*` terms (incl. `MonoidalType`) against owl# — desynchronising this file's IRIs from EagleEye/SphinxEye. Data graph unchanged. |
| **1.3.0** | 2026-06-23 | NEW: `m3:DerivedGsElement` class — named Gs constants derived from primitives, Base16 preserved. NEW: `_0 = _^ | _$` (EquilibriumPole) as first DerivedGsElement. Supports m2:Balance revision and m2:TriadicBalance (M2 v16.14.0). Open question documented: Base16→Base17 deferred. |
| **1.2.0** | 2026-05-27 | BASE16 EXTENSION: K (Knowledge), Ss (Symbol/Stereopsic), L (Localizability) added. TKSL acronym. Transcendental questions map. 5-5-6 asymmetry documented. St/It/O notation convention. |
| **1.1.0** | 2026-05-20 | PositivePole (_^) and NegativePole (_$) added as Gs type primitives. |
| **1.0.0** | 2026-05-18 | Initial release. T (Temporality) as first Gs primitive. |

---

*TSCG Framework — Echopraxium with the collaboration of Claude AI — June 2026*
