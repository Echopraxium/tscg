# M2_GenericConcepts.jsonld

**Version:** 16.19.0
**Layer:** M2
**Type:** Generic Concepts Ontology
**Created:** 2026-01-14
**Last Modified:** 2026-07-24
**Author:** Echopraxium with the collaboration of Claude AI

---

## 🎯 Role

**M2_GenericConcepts** is the **middle layer** of TSCG — the bridge between
abstract M3 grammars and concrete M0 instances. It defines **transdisciplinary
systemic patterns** (GenericConcepts) that emerge from structural composition
of M3 primitive types via the three monoidal operators ×, +, and |.

**Key insight:** Patterns like "Process", "Memory", "Feedback" appear across
all domains (Biology, Computing, Economics, Physics) — M2 formalizes these
as **structural grammar formulas**.

---

## 📐 Three Primitive Alphabets in M2 Formulas — 𝕋₀

M2 formulas draw from all three M3 alphabets, **16 generators in total (𝕋₀)**:

```
𝕋₀(×) = {A, St, F, It, D}      Territory (Eagle Eye / Gt)  — ASFID
𝕋₀(+) = {R, E, V, O, Im}       Map       (Sphinx Eye / Gm)  — REVOI
𝕋₀(|) = {T, _<, _>, K, Ss, L}  Stereopsis (Gs)             — TKSL + Choice

𝕋₀ = 16 generators; with the 6 constants 𝕂 = {_1, _0, _{}, _*, _><, _(.)}, the TSCG alphabet Σ = 𝕋₀ ∪ 𝕂 (22)
```

**Derived Gs elements (v16.14.0)** — not primitives, 𝕋₀ unchanged:

```
_<>  =  _< | _>   (Ambivalence, one and the other at once — see M3_OdinsWisdom 1.20.0)
_><              (Neutral, neither one nor the other — a primitive constant of 𝕂)
_(.)             (Oscillation, one and the other in turn — a primitive constant of 𝕂)
```

**Notation convention — hybrid formulas (with `|`):**

In any formula containing `|`, Territory types that could be confused with
Gs type `Ss` carry their monoid index:

| Symbol | Indexed | Why |
|---|---|---|
| `S` (Structure/Gt) | `St` | avoids confusion with `Ss` (Symbol/Gs) |
| `I` (Information/Gt) | `It` | avoids confusion with `Im` (Interoperability/Gm) |
| `O` (Observability/Gm) | `O` | no ambiguity — unchanged |

Pure intra-monoid formulas and ASFID/REVOI scoring terminology are **unaffected**.

---

## 🧩 Atoms vs Combos — the Functional Grammar (v16.17.0, SC-1)

M2 holds **two kinds of concept**, written in **two different languages**. Conflating them
was the framework's oldest ambiguity; v16.17.0 closes it.

| | Written as | Example |
|---|---|---|
| **Atom** | a **monoidal formula** (`×`, `+`, `\|`) | `Process = D × F` |
| **Combo** | a **function signature** | `Fm2(Cascade, Duplication, Network)` |

### The two producing functions

```
Fm2   : GenericConcept²⁺             →  m2:GenericConceptCombo
Fm1m2 : Domain⁺ , GenericConcept⁺    →  m2:DomainConceptCombo
```

Each combo class declares its own via **`m2:producingFunction`**.

### Functions, **not** functors

`Fm2`/`Fm1m2` produce **emergence**: semantics irreducible to any subset of the arguments.
Emergence is **non-compositional** — and a functor must *preserve* composition. So these are
**functions, not functors** (TSCG declares no functor since preprint v7 ontology lot F).

> **A combo has NO monoidal expansion.** The arguments are **combined, not associated**.

This retires a whole family of compositional residue, all of it descending from one root,
`m2:morphism_emergence`, which declared emergence to be a *morphism*:

| Retired in v16.17.0 | Was |
|---|---|
| `m2:morphism_emergence` | `owl:deprecated` → superseded by `m2:producingFunction` |
| `× ⁿ⇒(M₁,…,Mₙ) = lattice_join(…)` | the compositional definition of `GenericConceptCombo` |
| "union of the parent type sets" | the compositional clause on `m2:hasComboComponent` |
| the 4 operator-style `m2:comboFormula` | rewritten as `Fm2(…)` signatures |

### The rules of a signature

1. **Arguments are named concepts** — from `M2_GenericConcepts.jsonld` or `M1_CoreConcepts.jsonld`.
   **Never primitive types** (`A`, `St`, `F`, `It`, …): a primitive is a *generative dimension*,
   not a concept. *Consequence: M1 extensions are **leaves**.*
2. **Arguments are juxtaposed by comma** — never joined by `×`, `+` or `|`. `×` is reserved to
   the Gt monoid and is never overloaded.
3. **Cardinality**: `Fm2` needs **≥ 2** concepts. `Fm1m2` needs **≥ 1 domain AND ≥ 1 concept** —
   there, the *domain × concept hybridisation itself* is the emergence, so `1 + 1` suffices.
4. **Free recursion** — every combo is a `GenericConcept`, hence a legal argument.
5. **`Fm1` does not exist.** Multi-domain conjunction = juxtaposed domain arguments:
   `Fm1m2(Biology, Chemistry, Catalysis)`.

### `DomainConceptCombo` (renamed, and **re-defined**)

`m2:DomainConceptCombo` → **`m2:DomainConceptCombo`** (hard rename, no alias).

⚠️ The membership criterion **changed** — this is not a cosmetic rename:

| | Criterion |
|---|---|
| Before | parents originating from **distinct epistemological domains** |
| **Now** | the combo is **defined by an `Fm1m2` formula** — a **hybrid of ≥ 1 `Domain` and ≥ 1 `GenericConcept`** |

A domain-less `Fm1m2` is simply an `Fm2` that mislabelled itself.

📖 Full rationale: `StructuralGrammar/Functional_Grammar_Model.md`.

---

## 📐 The Three Operators (atoms only)

### × — Territory structural product

```
D × I × F  =  Process
A × S × F  =  Homeostasis
S × I × A  =  Composition
```

### + — Map structural sum

```
V + E           =  Invariant (Map perspective)
```

### | — Stereopsic fusion

```
A × St × It | R + O   =  Coherence
St × It × A | R        =  Layer
F × T                  =  Gradient      (Territory × Gs primitive T)
D × F | L              =  Bifurcation   (Gs primitive L)
It × Ss                =  Code          (Gs primitive Ss)
Ss × F | K             =  Language      (Gs primitives Ss + K)
A × S × F | _<>         =  Balance       (DerivedGsElement _<>)      ← v16.14.0
A × F × D | _<>         =  TriadicBalance (DerivedGsElement _<>)     ← v16.14.0
D × F × It | R + V + E =  Modelisation  (functionally stereopsic)  ← v16.14.0
St × A × D | O + V     =  Constraint    (Gs)                        ← v16.16.0
```

**39 GenericConcepts** currently use `|` or a Gs primitive — including
11 dual-polarity pairs and 2 ternary-polarity concepts (v16.16.0).

---

## ⊕⊖ Dual-Polarity Formulas — `_<` and `_>`

**11 GenericConcepts** are defined as **dual-polarity pairs** — their formula takes
two forms, one per Gs pole primitive. The property `m2:hasStructuralGrammarFormula`
is stored as a **2-element array** `[formula | _<, formula | _>]`:

| Concept (pair) | `_<` pole | `_>` pole |
|---|---|---|
| Coherence / Incoherence | `A × St × It \| R + O \| _<` | `A × St × It \| R + O \| _>` |
| Amplification / Attenuation | `F × D × It \| R + O \| _<` | `F × D × It \| R + O \| _>` |
| Pattern (Recognition/Reuse) | `St × It × A \| K \| _<` | `St × It × A \| K \| _>` |
| Activation / Inhibition | `A × D \| _<` | `A × D \| _>` |
| Convergence / Divergence | `A × F × D \| T` | `A**_> × F × D \| T` |
| Coding (Encoding/Decoding) | `It × St × D \| _<` | `It × St × D \| _>` |
| Fusion / Fission | `St × D \| _<` | `St × D \| _>` |
| Composition / Decomposition | `St × It × A \| L**_<` | `St × It × A \| L**_>` |
| Entropy / Negentropy | `F × It × D \| _<` | `F × It × D \| _>` |
| Synergy (Positive/Negative) | `It × D \| _<` | `It × D \| _>` |

**Note Entropy:** `_<` = Entropy (natural disorder increase) / `_>` = Negentropy (artificial order).

## ⊕◎⊖ Ternary-Polarity — `_<`, `_<>`, `_>`

**1 GenericConcept** (v16.14.0) uses the **DerivedGsElement `_<> = _< | _>`** as its
equilibrium pole, producing a **ternary** polarity structure:

| Concept | `_<` pole | `_<>` pole | `_>` pole |
|---|---|---|---|
| TriadicBalance | UnderConstrained (excess openness) | BalancedConstraint (optimal) | OverConstrained (excess rigidity) |

**Note Balance revision (v16.14.0):** `m2:Balance` formula revised from `A × S × F`
(Territory pure) to `A × S × F | _<>` (stereopsic) — equilibrium is intrinsically
a Territory/Map correspondence phenomenon. `isStereopsic` updated to `true`.

---

## 🆕 v16.14.0 — Three New GenericConcepts

### m2:Balance (REVISED)

```
Formula (old): A × S × F
Formula (new): A × S × F | _<>
isStereopsic:  false → true
hasPolarity:   neutral → dual
```

**Rationale**: Equilibrium is intrinsically a Territory/Map correspondence
phenomenon — the static equilibrium IS the point where Territory and Map
optimally correspond (`_<> = _< | _>`). The Exposure Triangle poclet
(Balance's discovery context) confirms this: ISO/Aperture/Speed balance
exists only when the photographer's Map matches the Territory light conditions.

### m2:Modelisation (NEW)

```
Formula     : D × F × It | R + V + E
Family      : Dynamic
isStereopsic: true (FUNCTIONAL)
Polarity    : neutral
```

The process of constructing a Map from Territory observations — the M2
reification of the projection Φ: Gt → Gm (observation).

**Functionally stereopsic** — the only M2 concept whose stereopsic nature
is **constitutive** rather than incidental: its purpose IS the Territory→Map
traversal. Unlike structurally stereopsic concepts (formula crosses Gt/Gm
as a side-effect), Modelisation reifies the Φ operator itself.

```
D × F   =  Process heritage — directed temporal construction act
It      =  Territory information being captured
R+V+E   =  Map quality targets: Representable, Verifiable, Evolvable
```

**Distinct from:**
- `m2:Representation` (St×It|R) — the static MAP that results from modelisation
- `m2:Alignment` (I×A×S) — iterative bidirectional; Modelisation is directed
- `m2:Process` (D×F) — generic temporal unfolding without Territory→Map direction

**Ontological Overfitting link**: Modelisation is the process susceptible to
Ontological Overfitting — adding one M2 concept per phenomenon sacrifices
E (Evolvability) and V (Verifiability) for local R (Representability).
See `OntologicalOverfitting.md` in CoreHypotheses/.

**Validated ≥7 domains**: Science, Cartography, TSCG, Machine Learning,
Law, Medicine, Urbanism.

### m2:TriadicBalance (NEW)

```
Formula     : A × F × D | _<>
Family      : Regulatory
isStereopsic: true
Polarity    : ternary (_<, _<>, _>)
```

A system organisation pattern with three qualitatively distinct states:
two opposed excess poles and a central optimal state (`_<>`) that is not
the absence of both poles but their **qualitative synthesis**.

```
_<   UnderConstrained  — insufficient constraint, excess openness
_<>   BalancedConstraint — optimal calibration (_< | _> synthesis)
_>   OverConstrained   — excessive constraint, excess rigidity
```

The central state `_<>` is an **Attractor** (`A`) — the system tends toward it
from both extremes via its own dynamic (`D`).

**Distinct from:**
- `m2:Balance` (A×S×F|_<>) — static equilibrium STATE reached
- `m2:Homeostasis` (A×St×F|L) — actively maintained equilibrium via regulator
- `m2:Convergence` (`A × F × D | T`) — approach of an attractor, not 3-state topology

**Open question**: Does `_<>` require a new Gs primitive (C=Calibration,
As=Adjustment, N=Normativity) for the degree of Territory/Map fit?
Deferred — 𝕋₀ unchanged. Any new generator follows the governed extension of M3
(filter AND ≥ 3 M0 poclets demonstrating insufficiency of `_<>` as DerivedGsElement).

**Validated ≥7 domains**: Machine Learning, Mechanics, Management,
Immunology, TSCG Ontology, Ecology, Chemistry.

---

## 🔭 Gs Primitives in M2 — T, K, Ss, L

The 4 nominal Gs primitives (TKSL) each appear in M2 formulas as inter-grammar mediators:

| Primitive | Question | M2 usage | Example formula |
|---|---|---|---|
| **T** | When? | Temporal interface Gt↔Gm | `F × T` (Gradient) |
| **K** | What? | Cognitive contextualisation of It | `Ss × F \| K` (Language), `St × It × D \| K` (Agent), `St × It × A \| K` (Pattern), `F × It \| K` (Mediator), `Ss \| K` (Role) |
| **Ss** | Represents? | What the symbol stands for | `It × Ss` (Code), `It × Ss \| V` (Signature), `St × Ss` (Relation), `St × F \| Ss` (Channel) |
| **L** | Where? | Position relative to a reference (inside / outside / boundary) | `St × It \| L` (Node/Component/Capacity), `St \| L` (Topology/Space), `A × St × F \| L` (Homeostasis), `D × F \| L` (Bifurcation) |

T supersedes the former approximation `F × D / I × D` for Gradient by isolating
the temporal component precisely.

---

## 🔤 Notation Convention — Subscripted Generators (SC-2, v16.19.0)

**`S` and `I` are never bare in a monoidal formula. They carry a monoid subscript.**

`S` and `I` are the only two letters that collide *across* the three grammars, so a
bare occurrence is ambiguous:

| bare | could mean | disambiguated as |
|---|---|---|
| **S** | Structure (Gt) *or* Symbol (Gs) | **St** / **Ss** |
| **I** | Information (Gt) *or* Interoperability (Gm) | **It** / **Im** |

`A`, `F`, `D` carry no subscript — they belong to a single grammar, no collision.

The subscript is chosen by the **segment's operator**, which fixes the grammar:

- `×` segment → Territory (Gt) → `S` becomes **St**, `I` becomes **It**
  — e.g. `Resilience = A × St`, `Emergence = It × St × D`
- `+` segment → Map (Gm) → `I` becomes **Im**
  — e.g. `Hierarchy(Map view) = O + R + Im`
- `|` segment → Stereopsis (Gs) → `S` becomes **Ss**

**Scope — monoidal formulas only.** This rule governs monoidal formulas
(`m2:hasStructuralGrammarFormula`). Combos carry a **function signature**
(`Fm2`/`Fm1m2`) whose arguments are named concepts, not generators — subscripts do
not apply there (see *Atoms vs Combos*).

**Enforcement.** `ontology/toolchain/check-M2/M2_MonoidalFormula_Schema_shacl.ttl`
(SHAPE M2-1) rejects a bare `S`/`I` in a monoidal formula; the `NOT-1` gauge in
`tscg_metrics.py` counts them. Both read **0** at v16.19.0.

**What a green gauge does NOT mean.** Correct notation is not adequacy.
`m2:Symmetry` (`St`) and `m2:State` (`It`) are correctly subscripted and still
reduce to a single primitive; their semantic revision is deferred to the *M2
Formulas Review with Gs* worksite. A gauge at 0 is not closure.

**Vocabulary.** These subscripted letters are **MonoidalType generators**; a formula
is *built from* them, it is not itself a MonoidalType. The rule therefore speaks of
a *monoidal formula*, not an "atom formula" — "atom" carries an unrelated
generator/non-combo/domain ambiguity elsewhere in the corpus.

---

## 🔑 Critical: It vs Im Disambiguation

Both ASFID and REVOI have an "I" type — M2 distinguishes them explicitly:

| Symbol | Full Name | Grammar | Meaning |
|---|---|---|---|
| **I** (or It) | Information | Gt (Eagle) | Encoded content, state complexity |
| **Im** | Interoperable | Gm (Sphinx) | Integration capability, compatibility |

---

## 📊 Statistics (v16.19.0)

| Metric | Value |
|---|---|
| Total atomic GenericConcepts | 82 |
| GenericConcept combos | 4 |
| GenericConcept families | 9 |
| Gs formulas (`\|`) | 39 |
| Gs primitives used | 6 + _<> (derived) |
| `isStereopsic=true` | 39 GenericConcepts |
| Dual-polarity pairs (`[f\|_<, f\|_>]`) | 11 |
| Ternary-polarity (`_<`, `_<>`, `_>`) | 1 (TriadicBalance) |
| M3 generators available | 16 (𝕋₀) |
| Functionally stereopsic | 1 (Modelisation) |
| Bare `S`/`I` in monoidal formulas (NOT-1) | **0** (was 43 pre-SC-2) |
| Monoidal formulas migrated (SC-2, v16.19.0) | 76 — 58 Gt (`St`/`It`), 18 Gm (`Im`) |
| SC-2 carve-outs → Gs review worksite | 9 (5 sphinxView-in-ASFID, 2 indexed, 2 prose) |
| TeX serialisation fields | 0 (`formulaTeX`, `m2:expressionTeX` retired, tensor-era) |

---

## 🔭 m2:isStereopsic — Stereopsic Flag

**`m2:isStereopsic`** marks GenericConcepts whose structural formula uses
`|` or any Gs element (T, K, Ss, L, _<, _>, _<>, _><, _(.)):

```
m2:isStereopsic = true   →  formula contains | or any of {T, K, Ss, L, _<, _>, _<>, _><, _(.)}
m2:isStereopsic = false  →  formula is purely Territory (×) or Map (+)
```

**Functional vs structural stereopsic:**

```
Structural stereopsic  →  formula crosses Gt/Gm as a structural feature
                           (all 37 stereopsic concepts except Modelisation)

Functional stereopsic  →  concept's PURPOSE is the Territory→Map traversal
                           (m2:Modelisation only — reifies Φ: Gt→Gm)
```

---

## 🔬 M2 Phenomenological Stance

### M2 describes phenomena — not implementations

```
M3  →  Grammar     (what CAN exist — formal structure)
M2  →  Phenomenon  (what IS seen — observer perspective)
M1  →  Domain      (WHERE it appears — disciplinary context)
M0  →  Instance    (HOW it is built — concrete realization)
```

**At M2, structural formulas capture what an observer perceives as
constitutive of the phenomenon — not how it is physically realized.**

### The M2 Triple Filter (Anti-Ontological Overfitting)

Before admitting any candidate to M2, apply three sequential tests:

```
Test 1 — Decomposability   Can it be expressed as Fm2(C1, C2)?
                            IF YES → M1_CoreConcepts
Test 2 — Transdisciplinarity  Validated in ≥6 unrelated domains?
                            IF < 6 → M1_Domain extension
Test 3 — Atomicity         Formula adds genuinely new dimensional combination?
                            IF NO → Reject or reformulate
```

See `OntologicalOverfitting.md` (CoreHypotheses/) and
`tscg-m2-candidate-filter` skill for the full pipeline.

### ValueSpace is a frozen referential

A ValueSpace defines the observation frame — it is frozen at the moment
of observation. Therefore E (Evolvable) is **intentionally absent** from
ValueSpace: `It | V + O + R + Im`.

---

## 🏗️ Architecture Position

```
M3_GrammarFoundation (apex)
         ↓
M3_EagleEye + M3_SphinxEye + M3_OdinsWisdom
         ↓ all imported by
M3_GenesisGrammar
         ↓ imported by
M2_GenericConcepts ← YOU ARE HERE
         ↓ imported by
M1_* extensions + M0_* instances
```

M2 accesses all M3 primitives (including T from Gs) **transitively**
via M3_GenesisGrammar — no direct import of M3_OdinsWisdom needed.

---

## 🎯 Key Takeaways

1. **M2 = Transdisciplinary patterns** as structural grammar formulas
2. **Three operators** ×, +, | — three alphabets from three M3 grammars
3. **16 generators** in 𝕋₀ — ASFID(5) + REVOI(5) + TKSL+Choice(6)
4. **It/Im distinction is crucial** for hybrid formulas
5. **Notation convention** — `S`/`I` always subscripted (`St`/`It`/`Ss`/`Im`) in every monoidal formula; `A`/`F`/`D` bare (v16.19.0, SC-2)
6. **38 stereopsic GenericConcepts** use `|` or a Gs primitive
7. **11 dual-polarity pairs** — `hasStructuralGrammarFormula` is a 2-element array
8. **1 ternary-polarity** — TriadicBalance with `_</_<>/_>` (v16.14.0)
9. **1 functionally stereopsic** — Modelisation reifies Φ: Gt→Gm (v16.14.0)
10. **_<> = _< | _>** — DerivedGsElement, 𝕋₀ unchanged (v16.14.0)
11. **Triple Filter** guards M2 against Ontological Overfitting
12. **Atoms carry monoidal formulas; combos carry function signatures** — never both (v16.17.0)
13. **Fm2 / Fm1m2 are functions, not functors** — emergence is non-compositional, so a combo has **no** monoidal expansion (v16.17.0)
14. **`DomainConceptCombo`** (ex-`DomainConceptCombo`) = defined by its `Fm1m2` formula: **≥1 Domain + ≥1 GenericConcept** (v16.17.0)
15. **Constraint revised** (v16.16.0) — `St × A × D | O + V` (Gs, 6 domains validated)

**M2 is where TSCG's transdisciplinary power becomes explicit.** 🌟

---

---

## 🆕 v16.16.0 — Constraint Formula Revision

### m2:Constraint (REVISED)

```
Formula (old): St | L
Formula (new): St × A × D | O + V
perspective:   territory → stereopsic
isStereopsic:  true (unchanged)
eagleView:     status IMMUTABLE  (its `formula` key removed in v16.18.0)
sphinxView:    O + V (VALIDATED)
```

**Rationale**: The canonical formula `St | L` captured structural fixity and
convergence but missed three essential dimensions of Constraint:

- **A (Attractor)** — a Constraint always has *directional pull*: toward an
  objective to reach, or away from a boundary not to cross
- **D (Dynamics)** — a Constraint expresses itself over time, guiding a
  trajectory (not a static snapshot)
- **O (Observability)** — a Constraint must be *identifiable* — one must
  be able to detect that it is active
- **V (Verifiability)** — a Constraint must be *testable* — one must be
  able to verify whether it is respected or violated

The new formula emerged from the NakamotoConsensus instance analysis
(blockchain proof-of-work difficulty rule) and was validated against
≥6 unrelated domains:

| Domain | St | A | D | O | V |
|--------|----|---|---|---|---|
| Blockchain | Difficulty rule | Hash target | 2016-block adjustment | Mempool observable | Node-verifiable |
| Law | Legal norm | Sanction/reward | Procedure | Applicable | Falsifiable |
| Mechanics | Physical stop | Equilibrium point | Constrained trajectory | Measurable | Testable |
| Optimization | Inequality | Feasible region | Gradient | Detectable | Verifiable |
| Biology | Metabolic limit | Homeostasis target | Regulation | Observable | Measurable |
| Music | Interval rule | Resolution | Melodic progression | Audible | Analyzable |

**Distinct from:**
- `m2:Homeostasis` (A×St×F|L) — actively *maintained* equilibrium via regulator;
  Constraint defines the *rule*, not the maintaining process
- `m2:Regulation` (`A × D × F | T | L**_< | K`) — Regulation *enacts* the response to constraint;
  Constraint defines the *boundary*
- `m2:Threshold` (A×I) — a Threshold is a *point*; a Constraint is a *rule with trajectory*

---

## 🔄 Changelog

| Version | Date | Changes |
|---|---|---|
| **16.19.0** | 2026-07-24 | **SC-2 STEPS 3-4 — NOTATION REFORM.** Bare monoidal generators `S`/`I` now subscripted in every monoidal formula (`St`/`It`/`Ss`/`Im`), per `M3_OdinsWisdom` 1.5.1. **MIGRATED 76** values: 58 Gt (`S→St`, `I→It`), 18 Gm (`I→Im`). Of these, 43 on `m2:hasStructuralGrammarFormula` → gauge **NOT-1 43→0**; 33 in secondary formula fields (so the file does not DISPLAY the old notation where the graph carries the new one). **DELETED 4** tensor-era fields: `formulaTeX`×2, `m2:expressionTeX`×2 (all carried `\otimes`); living twin `m2:expression` survives on both nodes in `×` notation. **CARVED OUT 9**, recorded in `M2_Formulas_Review_with_Gs_Residues.md`: 5 `m2:sphinxView` in the ASFID alphabet, 2 indexed generators, 2 prose glosses. **NOT closed**: `Symmetry`/`State` correctly spelled but single-primitive (→ Gs worksite); `Gradient` keeps prose `or`. Enforced by `check-M2/M2_MonoidalFormula_Schema_shacl.ttl` 0.1.0 via `tscg_metrics --shacl-path`. Triples 2345→2343 (the 2 `m2:expressionTeX`). Shipped with a prerequisite CTX fix (16.18.1, isolated lot): `m2`/`m3` prefixes made absolute + `skos` declared, unresolved predicates 174→0. |
| **16.18.0** | 2026-07-18 | **M2 Formulas Review with Gs** (worksite opening, decision 1.B). REMOVED the `formula` key from all **66** `m2:eagleView` blocks: a **fossil duplicate** of `m2:hasStructuralGrammarFormula` — 38 byte-identical, **28 diverged**, and in every divergent case the canonical was the up-to-date one (e.g. `Layer` canon `St × It × A \| R` vs eagle `S × I × A × R`). **0** nodes had an `eagleView.formula` without a canonical formula → no information lost. Same anti-pattern as the D8 triad retired from M1: one claim stored twice, one copy drifting. Done **before** the SC-2 `St`/`It` migration deliberately — migrating the 43 bare-`S`/`I` formulas first would have widened the divergence from 28 to ~50. **PRESERVED** (surgical): the `eagleView` block itself with its `basis`, `role` (67, ~20 carrying real explanatory content) and `status` keys. **OUT OF SCOPE, still present**: `eagleView.formulaComposition`/`formulaDecomposition` (1 node, same D8 pattern) and the whole `m2:sphinxView` layer (43 blocks split across two key names — `formulaPrimary` 36 / `formula` 7) — separate decisions. See `M2_Formulas_Review_with_Gs_README.md`. |
| **16.17.0** | 2026-07-13 | FUNCTIONAL GRAMMAR MODEL (SC-1). RENAME (hard): `m2:DomainConceptCombo` → `m2:DomainConceptCombo`, **re-defined** by its `Fm1m2` formula (hybrid ≥1 Domain + ≥1 GenericConcept), superseding the former "parents from distinct epistemological domains" criterion. NEW: `m2:producingFunction` — `Fm2 : GenericConcept²⁺ → GenericConceptCombo`; `Fm1m2 : Domain⁺, GenericConcept⁺ → DomainConceptCombo`. A combo's formula **is** the function signature: no monoidal formula, **no monoidal expansion** (emergence is non-compositional → functions, not functors). Arguments = named concepts from M2 or M1_CoreConcepts only, comma-juxtaposed, never primitives, never joined by ×/+/\|. `Fm1` does not exist. DEPRECATED: `m2:morphism_emergence` (the root of the tensor-era residue) → superseded by `m2:producingFunction`. PURGED: the `lattice_join` definition, the "union of the parent type sets" clause, and the 4 operator-style `m2:comboFormula`. |

---

*TSCG Framework — Echopraxium with the collaboration of Claude AI — June 2026*
