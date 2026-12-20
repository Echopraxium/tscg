# TSCG Ontology Modeling Guidelines

**Author**: Echopraxium with the collaboration of Claude AI  
**Version**: 1.6.0  
**Created**: 2026-05-20  
**Location**: `ontology/docs/OntologyModeling_Guidelines.md`  
**Status**: Foundational — applies to all TSCG layers (M3, M2, M1, M0)

---

## Purpose

This document collects the architectural principles and modeling rules that
govern the construction of TSCG ontologies across all layers. These guidelines
encode hard-won decisions made during corpus development and should be
consulted before creating or modifying any ontology file.

---

## Guideline 1 — The Phenomenological Stance of M2

### Principle

> **M2 describes phenomena as seen by an observer — not their implementation.**

The three layers have distinct epistemic orientations:

```
M3  →  Grammar     (formal structure — what CAN exist)
M2  →  Phenomenon  (observable pattern — what IS seen)
M1  →  Domain      (disciplinary context — WHERE it appears)
M0  →  Instance    (concrete realization — HOW it is built)
```

### Consequence for structural formulas

When writing a M2 structural formula `hasStructuralGrammarFormula`, include
only the ASFID/REVOI dimensions that an **observer** would perceive as
constitutive of the phenomenon — not the dimensions that describe how
it is physically realized.

**Example — m2:Amplification:**

```
Ft × D × It | R + O     ✓  phenomenological formula
                            Ft = signal observed, D = gain observed, It = information observed

S × Ft × D × It | R + O  ✗  implementation formula
                            S = circuit structure → belongs to M1/M0, not M2
```

The transistor, the op-amp, the enzymatic cascade — these are M0 realizations.
The M2 concept captures only what is common to all of them as observed.

### Consequence for absent dimensions

If an ASFID dimension is **absent** from a M2 formula, it is likely
**intentional** — that dimension belongs to the implementation (M1/M0),
not to the observable phenomenon (M2).

Before adding a dimension to a M2 formula, ask:
> *"Would an observer of the phenomenon see this dimension directly,
> or only after knowing how it is implemented?"*

If the answer is "only after knowing the implementation" → the dimension
belongs to M1/M0.

---

## Guideline 2 — ValueSpace is a Frozen Referential

### Principle

> **A ValueSpace defines the observation referential — it is frozen at the
> moment of observation. If it changes, it is a new ValueSpace.**

A ValueSpace that evolves during observation creates a "fluid" referential,
making measurements non-comparable — like changing the unit of measurement
mid-experiment.

```
ValueSpace v1  →  (re-evaluation process)  →  ValueSpace v2
                   external process
                   produces a NEW ValueSpace, not an evolution of the same
```

### Consequence for the formula

```
It | V + O + R + Im     ✓  E (Evolvable) is absent — intentional
                            The ValueSpace does not generate new predictions;
                            it defines the fixed space within which observations are made.
```

E (Evolvable) is a Map property meaning "the model generates novel predictions".
A ValueSpace does not generate predictions — it provides the referential frame
for existing ones. Therefore E is structurally excluded.

---

## Guideline 3 — Im (Interoperable) Exclusion Criterion

### Principle

> **If the concept being defined IS interoperability itself, Im must be
> excluded from its formula to avoid tautology.**

```
m2:Interoperability  :=  S × I × F | V + E   (Im excluded — tautological)
```

More generally: if a Map dimension is constitutive of the concept's identity
rather than an observable property of it, exclude it.

---

## Guideline 4 — Identical Formulas Are Debt

> **Rewritten in 1.6.0 (2026-12-05).** Until then this guideline said the opposite
> ("Identical Formulas Are Acceptable"). Michel reversed the rule on 2026-11-28
> (WS-3, R4 revised); the old text is kept at the end of this section for history.

### Principle

> **Two GenericConcepts that share the same structural formula are a defect to repair.**

TSCG uses a **commutative** grammar (A × B = B × A): order cannot tell two concepts
apart. When two formulas are equal once normalised, the grammar no longer distinguishes
the concepts — the distinction survives only in prose (`rdfs:comment`, examples), which
no tool, query or reasoner can read as structure. The formula must carry the difference.

### What counts as a collision

- Normalised as in WS-3 R3: the factors of each segment form a multiset, and the whole
  formula — every segment — is compared.
- A **shared Territory core with a different Map or Gs segment is not a collision**:
  that is the normal way to tell neighbours apart (`Layer = St × It × A | R`,
  `Scope = St × It × A | R + V`).
- The two pole variants of one concept (`… | _<` / `… | _>`) are one concept, not a
  collision.

### How to repair

One collision group at a time, in the WS-3 worksite. Find the axis on which the
concepts' own definitions differ, and write it into the formula — usually as a Map
segment or a Gs primitive. **Michel decides each formula**; the collision check is
rerun over M2, M1_Core and every M1 extension before the change is executed.

**Repaired cases:**

| Group | Repair (decision) |
|---|---|
| Observer / Threshold (`A × It`) | `Observer = It × A \| O + Im \| K` (GS-5), `Threshold = A × It × D \| L` (GS-6) |
| Modularity / Representation (`It × St`) | `Representation = It × St \| R \| Ss` (GS-7) |
| Behavior / Workflow (`St × D × F`) | `Workflow = St × D × F \| R + V` (GS-8): Behavior describes, Workflow prescribes |

The groups still open are listed in `ontology/docs/_01_Worksite/TSCG_Debt_Overview.md`
§4 and measured in the WS-3 README (R4).

### Superseded text (1.0.0 – 1.5.0, for history)

> *Identical Formulas Are Acceptable — two GenericConcepts can share the same structural
> formula if their semantic distinction is captured by their definition, comment, and
> examples.* Its two "known cases" no longer hold: Layer / Scope were separated by `+ V`,
> and TopologicalDefect is no longer an M2 GenericConcept (it lives in `M1_CoreConcepts`).

---

## Guideline 5 — T (Time) Usage Criterion

### Principle

> **Use T (from 𝕋₀(|), Stereopsis Grammar Gs) only when the concept
> describes the temporal interface between Territory and Map —
> not whenever time is involved.**

T is the first primitive of the Stereopsis grammar (Gs).
It is distinct from D (Dynamics):

| Dimension | What it captures | Grammar |
|---|---|---|
| **D** | Temporal evolution of a system state — change, phase transitions | Gt (Territory) |
| **T** | Pure temporal interface between Territory observation and Map representation | Gs (Stereopsis) |

**Use T when:** the concept's formula requires the temporal *correspondence*
between Territory and Map — as in m2:Gradient (F × T), where T isolates
the temporal aspect of how flow variation (Territory) corresponds to a
measurable gradient (Map).

**Use D when:** the concept's formula requires temporal evolution of a
state within Territory — as in m2:Process (D × I × F), m2:Duplication
(S × I × F × D).

**Anti-pattern:** replacing D with T whenever time is involved.
D and T are not interchangeable.

---

## Guideline 6 — Layer Assignment Principle

### Principle

> **Assign each modeling decision to the most specific layer that
> can host it without loss of generality.**

```
Is it valid across ALL domains without exception?  →  M2 (GenericConcept)
Is it valid within a knowledge field?              →  M1 (DomainExtension)
Is it a concrete realization?                      →  M0 (Poclet instance)
```

A concept belongs to M2 only if it can be instantiated in at least 6
unrelated domains. If fewer domains validate it, it belongs to M1.

---

## Guideline 7 — Structural Formula Anti-Patterns

Avoid these patterns when writing `hasStructuralGrammarFormula`:

| Anti-pattern | Problem | Correct approach |
|---|---|---|
| Using ⊗ | Former notation — ambiguous | Use ×, + or \| explicitly |
| Using ⊗₂ or ⊗ₙ | Differential operator — not valid in free monoidal grammar | Use F × T (for gradients) |
| Using Im in a concept that IS interoperability | Tautology | Exclude Im |
| Using E in a fixed referential concept | Contradicts referential stability | Exclude E |
| Using S for implementation structure | Belongs to M0 | Describe phenomenon only |
| Replacing D with T indiscriminately | T ≠ D | Use T only for Territory/Map temporal interface |

---

---

## Guideline 8 — Operator Precedence in Structural Formulas

### Principle

> **The three TSCG operators follow an explicit precedence order
> (highest to lowest): × > + > |**

This rule, combined with alphabet constraints, makes all structural
formulas unambiguous without parentheses.

### Precedence table

| Rank | Operator | Name | Precedence |
|---|---|---|---|
| 1 (highest) | `×` | Territory structural product | Binds tightest |
| 2 | `+` | Map structural sum | Medium binding |
| 3 (lowest) | `\|` | Stereopsic fusion | Main separator — binds loosest |

### Reading rule

In any hybrid formula, `|` is always the **main separator** between
the Territory expression (left) and the Map expression (right):

```
A × S × I | R + O
=  (A × S × I) | (R + O)     ← always read this way

Territory part: A × S × I    (× groups tightest)
Map part:       R + O         (+ groups within Map)
```

### Why parentheses are NOT needed in current TSCG formulas

Two mechanisms combine to eliminate ambiguity:

**1. Alphabet constraints** (structurally restrictive):
```
×  operates only on 𝕋₀(×) = {A, S, F, I, D}   — never on REVOI types
+  operates only on 𝕋₀(+) = {R, E, V, O, Im}  — never on ASFID types
```
Cross-alphabet combinations like `O × I` are **invalid by definition** —
they cannot appear in any well-formed formula.

**2. Precedence rule** (× > + > |):
```
Any expression left of |  → grouped by ×  (Territory)
Any expression right of | → grouped by +  (Map)
|                          → always the outermost operator
```

### Verification on all current hybrid formulas

| Formula | Unambiguous reading |
|---|---|
| `A × S × I \| R + O` | `(A × S × I) \| (R + O)` ✓ |
| `S × I × F \| V + E` | `(S × I × F) \| (V + E)` ✓ |
| `Ft × D × It \| R + O` | `(Ft × D × It) \| (R + O)` ✓ |
| `It \| V + O + R + Im` | `It \| (V + O + R + Im)` ✓ |
| `S × I × F × D \| V` | `(S × I × F × D) \| V` ✓ |
| `S × I × A \| R` | `(S × I × A) \| R` ✓ |

### When parentheses ARE recommended

Use explicit parentheses when:
1. A formula contains **T from 𝕋₀(|)** combined with × :
   `F × T` — no ambiguity but T's special status warrants clarity
2. A future formula mixes × and | on the **same side** (unusual):
   `(A | R) × S` — explicit parentheses required
3. For **documentation or pedagogy** — parentheses always improve readability

### This rule must be stated explicitly

This precedence was previously only **implicit** in TSCG. It is now
formally documented here and in `M3_GrammarFoundation.jsonld`
(`operator_grammar_types.precedence` section).


---

## Guideline 9 — It/Im Disambiguation in Hybrid Formulas

### Principle

> **In any formula containing |, always use `It` (Information/Territory)
> and `Im` (Interoperable/Map) — never bare `I`.**

Both ASFID and REVOI have a dimension abbreviated `I`:

```
It  =  Information  (Territory/Eagle Eye — encoded content, state complexity)
Im  =  Interoperable (Map/Sphinx Eye    — integration capability, compatibility)
```

### Rule

```
Pure Territory formula (no |):   I alone is acceptable
                                  D × I × F  (Process)

Hybrid formula (with |):         ALWAYS use It and Im
                                  S × It × A | R + O  ← NOT S × I × A | R + O
```

### Rationale

The | operator and the bare `I` character look similar in many fonts.
Using `It` and `Im` in all hybrid formulas eliminates visual ambiguity
and makes the grammar of each side explicit.

---

## Guideline 10 — Pole Primitives _< and _>

### Principle

> **Use _< and _> (primitives of 𝕋₀(|)) to select the positive or
> negative pole of a GenericConcept pair — applied via | after the
> full formula.**

```
formula | _<   →  positive/onset/amplifying pole
formula | _>   →  negative/terminus/attenuating pole
```

### Why not ^op

`^op` was a vestige of the tensor algebra formalism. In the structural
grammar, types are not vectors — their polarity cannot be "inverted".
`_<` and `_>` are proper type primitives of Gs that SELECT a pole
without any inversion.

### Usage

```
A × S × It | R + O | _<   =  Coherence      (positive pole)
A × S × It | R + O | _>   =  Incoherence    (negative pole)
A × S × F  | _<           =  Homeostasis    (positive pole)
A × S × F  | _>           =  Dysregulation  (negative pole)
```

### Notation rationale

`_<` and `_>` are string notations, not identifiers: the underscore prefix signals
"special reserved type", distinct from operators (×, +, |), and the chevrons carry the
order of the Choice (mnemonic: `<` start, `>` end; notation of 2026-12-20, formerly `_^` / `_$`).


---

## Guideline 11 — One Free Monoid, Multiple Named Vocabularies

### Principle

> **TSCG has ONE free monoid — the layers M3/M2/M1/M0 are not separate
> monoids but named vocabularies within the same free monoid on 𝕋₀.**

### The single TSCG free monoid

```
𝕋₀  =  {A, S, F, I, D, R, E, V, O, Im, T, _<, _>}   13 generators
𝕋*  =  free monoid on 𝕋₀ via ×, +, |                 all well-formed expressions

𝕋ₙ  =  expressions of complexity n
        (formed by exactly n operator applications on 𝕋₀)
```

### The four layers as named vocabularies

```
M3  →  defines 𝕋₀ and the operators (×, +, |)
M2  →  named subset of 𝕋*: GenericConcepts
        (frequently-occurring, transdisciplinary expressions of 𝕋*)
M1  →  named subset of 𝕋*: Combos, domain extensions
        (disciplinary expressions, DomainConceptCombo)
M0  →  concrete instantiations of M2/M1 expressions (Poclets)
```

None of M2, M1, M0 is itself a monoid — they are **lexicons** of
privileged expressions within the single free monoid 𝕋*.

### Why M2 is NOT a monoid

A monoid requires closure under its operator. M2 fails this:

```
Process   =  D × It × F              (Territory expression)
Coherence =  A × S × It | R + O      (Gs expression)

Process × Coherence  →  D × It × F × (A × S × It | R + O)
                         INVALID: × cannot operate on a Gs expression
```

The composition of two M2 GenericConcepts is not guaranteed to produce
another M2 GenericConcept. M2 is a named vocabulary, not a closed set.

### Consequence for modeling

When combining GenericConcepts (Combos), one is not composing monoids —
one is composing expressions of the single free monoid 𝕋* and giving
the result a new name. The algebraic structure is always that of 𝕋*.


---

## Guideline 12 — Fm2 and Fm1m2: a combo's formula IS a function signature

### Principle

> **`Fm2` and `Fm1m2` are FUNCTIONS. They are not operators, not morphisms, and not
> functors.**

```
Fm2   : GenericConcept²⁺            →  m2:GenericConceptCombo   (≥ 2 concepts)
Fm1m2 : Domain⁺ , GenericConcept⁺   →  m2:DomainConceptCombo    (≥ 1 domain AND ≥ 1 concept)
```

### Why not a morphism

A morphism (and a functor) must **preserve composition**: `F(g ∘ f) = F(g) ∘ F(f)`. It
transports a structure without creating anything that was not already there.

`Fm2`/`Fm1m2` do the opposite. Their essence is **combination with emergence**: the
output concept carries semantics **irreducible to any subset of its arguments**. There is
no composition law over the arguments for a morphism to preserve. Emergence is therefore
**non-compositional**, by definition and not by accident.

> ⚠️ Version 1.4.0 of this guideline called them *"composition morphisms"*. **That was
> wrong**, and it was not a wording slip: it descended from `m2:morphism_emergence`, the
> M2 property that declared emergence to be a category-theoretic morphism — the root from
> which `⊗⇒`, `lattice_join(dims(parents))` and `structuralGrammarFormulaExpanded` all
> grew. That property is now `owl:deprecated` (M2 v16.17.0, SC-1).

**`Φ` and `Ψ` form the Territory/Map coupling** — `Φ` is the **projection** (observation:
the Map keeps some invariants of the Territory and distorts others, as a cartographic
projection does), `Ψ` the **grounding** (interpretation: the Map is brought back to the
ground — symbol grounding, Harnad 1990). `Ψ` is not the inverse of `Φ`: what the projection
lost does not come back. Not to be confused with `Ss`, the sign relation itself. They are
not claimed to be morphisms: the category-theory apparatus
(categories, morphisms, functors, natural transformations) was a tensor-era vestige and is
removed from M3 (preprint v7 ontology lot F, 2026-11-22). The two families stay separate:

```
COUPLING         Φ : Gt → Gm      Ψ : Gm → Gt     projection / grounding
FUNCTIONS        Fm2              Fm1m2           emergence; they do NOT compose
```

TSCG declares no functor.

### Atoms vs combos — two different languages

| | Written as | Example |
|---|---|---|
| **Atom** | a **monoidal formula** (`×`, `+`, `\|`) | `Process = D × F` |
| **Combo** | a **function signature** | `Fm2(Cascade, Duplication, Network)` |

> **A combo has NO monoidal formula and NO monoidal expansion.** There is nothing to
> develop *bout-à-bout*: the arguments are **combined, not associated**. Consequently
> `m1:structuralGrammarFormulaExpanded` is **retired** — it stored
> `lattice_join(dims(parents))`, i.e. the compositional thesis as data, which is exactly
> what a combo is not. (Half its values in the corpus were empty strings. There was never
> anything to compute.)

### The rules of a signature

1. **Arguments are NAMED CONCEPTS** declared in `M2_GenericConcepts.jsonld` or
   `M1_CoreConcepts.jsonld`. **Never primitive types** (`A`, `St`, `F`, `It`, …): a
   primitive is a *generative dimension of a grammar*, not a concept.
   *Consequence: **M1 extensions are leaves*** — no combo-of-a-combo inside `M1_Optics`.
2. **Arguments are juxtaposed by COMMA.** Never joined by `×`, `+` or `|`. `×` is reserved
   to the Gt monoid and is **never overloaded** — not in signatures, not for domain
   conjunction, not anywhere.
3. **Cardinality.** `Fm2` needs **≥ 2** concepts (an emergence needs two ingredients;
   `Fm2(X)` would be an identity). `Fm1m2` needs **≥ 1 Domain AND ≥ 1 GenericConcept` —
   there, the *Domain × Concept hybridisation itself* is the emergence, so `1 + 1` suffices.
4. **Free recursion.** Every combo is a `GenericConcept`, hence a legal argument. No
   special case.
5. **`Fm1` does not exist.** Composite domains are never reified. Multi-domain conjunction
   is carried by **juxtaposed domain arguments**: `Fm1m2(Biology, Chemistry, Catalysis)`.

### ⚠️ What `Fm1m2` does NOT mean

**`Fm1m2` is not "the function that crosses the M1/M2 boundary."**

That reading was graved in `M3_GrammarFoundation` (`Fm1m2 : 𝕋₁(M1) × 𝕋₁(M2)ⁿ → 𝕋₁`) and in
v1.4.0 of this very guideline. It **propagated into the corpus**: `M1_CoreConcepts` v1.4.0
"corrected" `Propagation` and `CascadeAmplification` from `Fm2` to `Fm1m2` *"because the
parent `m1:Cascade` is M1, not an M2 atomic"* — producing `Fm1m2(Cascade, Duplication,
Network)`, an `Fm1m2` with **no domain at all**.

What distinguishes `Fm1m2` is **DOMAIN QUALIFICATION** — nothing else. An `Fm2` argument
may legitimately be a named concept from `M1_CoreConcepts`, so "crossing M1/M2"
distinguishes **nothing**.

**And the Domain must be REGISTERED** in `M1_Domains.jsonld`. `DCC010` checks this, and it
found four phantoms: `Music` (the registry says **MusicTheory**), `SystemicModeling`
(**SystemsTheory**), `EnergyGenerators` (absent), `Cascade` (not a domain at all).

### Examples

```
GOOD  Fm2(Memory, Entropy)                       = Inertia
GOOD  Fm2(Incoherence, Invariant)                = TopologicalDefect
GOOD  Fm2(Cascade, Duplication, Network)         ≥ 2 named concepts (Cascade is M1_Core: legal)
GOOD  Fm1m2(Optics, Refraction)                  ≥ 1 registered Domain + ≥ 1 named concept
GOOD  Fm1m2(Economics, Flow, Gradient)           = MarketFlow
GOOD  Fm1m2(Education, Memory, Structure)        = CurriculumDesign

BAD   Fm1m2(Optics, A × St × F × It | R + O)     monoidal expression as an argument
BAD   Fm1m2(Cascade, Duplication, Network)       no Domain → this is an Fm2
BAD   Fm2(Cascade, Amplification) | gain > 1     scalar guard = an M0 measurement leaking into M1
BAD   Fm2²(A, B)                                 RETIRED — there is no "second order"
BAD   Fm1m2(Music, …)                            'Music' is not a registered Domain (→ MusicTheory)
```

### Enforced by

`M1_Schema_shacl.ttl` v1.1.0 (`ComboFormulaShape`, `NoMonoidalExpansionShape`) and
`ontology/toolchain/check-M1/check_M1.py` v2.0.0 (`DCC006`–`DCC010`, `EXP001`).
Run the gate: `ontology/toolchain/_run_all_layers.bat`.

Full rationale: `StructuralGrammar/Functional_Grammar_Model.md`.

---

## Changelog

| Version | Date | Changes |
|---|---|---|
| **1.6.0** | **2026-12-05** | **Guideline 4 REVERSED: "Identical Formulas Are Debt"** (Michel's decision of 2026-11-28, WS-3 R4 revised). Principle, what counts as a collision, how to repair, the repaired cases (GS-5, GS-6, GS-7, GS-8); old text kept as history. |
| 1.5.0 | 2026-07-13 | **Guideline 12 REWRITTEN (SC-1).** `Fm2`/`Fm1m2` are **FUNCTIONS, not morphisms** — v1.4.0 called them "composition morphisms", which was wrong and descended from `m2:morphism_emergence` (now `owl:deprecated`). A morphism composes; an emergence does not. Signature corrected: `Fm1m2 : Domain⁺, GenericConcept⁺ → DomainConceptCombo` — it is **NOT** "the function that crosses the M1/M2 boundary" (`𝕋₁(M1) × 𝕋₁(M2)ⁿ → 𝕋₁`), a definition that had propagated into the corpus. A combo's formula **is** the signature: no monoidal formula, no monoidal expansion. Arguments are named concepts from M2 or M1_CoreConcepts, comma-juxtaposed. `Φ`/`Ψ` remain genuine morphisms — the family is **split, not purged**. |
| 1.4.0 | 2026-05-20 | Added Guideline 12: Fm2 and Fm1m2 composition morphisms. Replaces ⊗⇒. **SUPERSEDED by 1.5.0 — the "morphism" framing was the error.** |
| 1.3.0 | 2026-05-20 | Added Guideline 11: one free monoid, multiple named vocabularies. |
| 1.2.0 | 2026-05-20 | Added Guidelines 9-10: It/Im disambiguation and _^/_$ pole primitives. |
| 1.1.0 | 2026-05-20 | Added Guideline 8: operator precedence × > + > | — formally documents implicit rule. |
| 1.0.0 | 2026-05-20 | Initial release. 7 guidelines: phenomenological stance, ValueSpace, Im exclusion, identical formulas, T criterion, layer assignment, anti-patterns. |
