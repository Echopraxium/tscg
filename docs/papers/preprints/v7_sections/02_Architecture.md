## 2. The TSCG Architecture

TSCG is organised as a **Layer Cake** of four ontology layers, written in JSON-LD (Sporny et al., 2020) on
the W3C Semantic Web stack. The layers are numbered as in the OMG/UML four-layer (Object Management Group, 2016)
metamodel architecture: **M3** is the level every other layer instantiates, **M0**
holds the concrete instances.

```
M3  Genesis Grammar     — three monoidal grammars over 16 primitive types (Base16)
  │   structural composition (×, +, |)
M2  GenericConcepts     — transdisciplinary concepts, each a named formula over M3 types
  │   instantiation in a knowledge field
M1  Domains             — domain vocabularies, GenericConceptCombos, DomainConceptCombos
  │   modelling of one system or paradigm
M0  Instances           — scale models (poclets, frameworks, grammars, tools)
```

**TSCG is not a Grand Unifying Framework** but a toolkit, and the Layer Cake is the
architecture of that toolkit. One reading rule governs it: **M3, M2 and M1 describe the
kit; M0 describes a system or a paradigm *with* the kit**
(`docs/CoreHypotheses/LayerCake_Models_The_Kit.md`). The upper layers structure the
kit's **internal coherence** — how the pieces are defined, how they fit, how a maquette
is assembled — "until further notice"; only M0 reaches toward an object outside the kit,
and only as a maquette. The pieces are **proxies**: a GenericConcept of M2 or a combo of
M1 keeps only the structure needed to build with it, as a LEGO Technic gear does next to
the specification of an industrial gear (material, tolerances, load, wear). The kit is
therefore judged on two grounds only: its **internal coherence** (the gate, the SHACL
grammars, the reasoner, §6 — a contradiction is a real error) and its **usefulness as a
toolkit** (can a maquette be built with these pieces?). Simplifications are legitimate
when they serve the kit, provided they are flagged as such.

---

### 2.1 M3 — Five Ontologies

| File | Role |
|---|---|
| `M3_GrammarFoundation.jsonld` | **Apex**: imports nothing; every other TSCG ontology depends on it. Operators and precedence, type system (§2.6), defeasibility status (§2.8), and the declaration of every external vocabulary term used in the Layer Cake. |
| `M3_GenesisGrammar.jsonld` | Assembles the three grammars, the couplings Φ and Ψ (§2.5), the M0 ontology types and the Facet principle (§2.7). |
| `M3_EagleEye.jsonld` | Territory grammar **Gt** (ASFID). |
| `M3_SphinxEye.jsonld` | Map grammar **Gm** (REVOI). |
| `M3_OdinsWisdom.jsonld` | Stereopsis grammar **Gs** (TKSL and two poles). |

The three grammars are named at **three levels of vocabulary**, used side by side:

| Monoidal | Epistemological | Metaphoric |
|---|---|---|
| Gt (`×`) | Territory — what a system *is* | Eagle Eye |
| Gm (`+`) | Map — how it is *known* | Sphinx Eye |
| Gs (`\|`) | Stereopsis — their synergy | Odin's Wisdom |

The architecture is **stereopsic**: like two eyes whose views fuse into depth, the
Territory and Map perspectives are held together, and what they give jointly neither
gives alone. (Earlier versions called it "bicephalous".)

**The triple vocabulary is deliberate.** Three names for each grammar is a real
mental load, and the author accepts it as an investment. The triplet is itself an
exercise in **context switching** (`docs/CoreHypotheses/ContextSwitching.md`): moving
from `×` to "Territory" to "Eagle Eye" changes the register, not the object, and no
register is the "home" one — the posture of **changing glasses** that TSCG asks of its
users (`docs/CoreHypotheses/_00_TSCG_as_StereoscopicGlasses.md`). Practising this tripod is
meant to make thinking more fluid, through the movement between its three poles: the
monoidal register is checked by tools, the epistemological register states what is
claimed, and the **metaphoric register is a meeting place between imagination and
formalism**. That meeting place is guarded: a metaphor may suggest, it may never stand
as evidence — the familiar image stretched beyond its use is what Bachelard (1938)
called a *verbal obstacle* — the Narcissus and Icarus safeguards
(`docs/CoreHypotheses/_01_Narcissus_and_Icarus_as_Safeguards.md`, §5.2).

**Odin's Wisdom, a map of second-order cybernetics.** In a TSCG reading of the Norse
myth, Odin keeps one eye to see the world and leaves the other in Mímir's well to see
into knowledge; his wisdom is born of both. The name points to **second-order
cybernetics** — the cybernetics of the observing system, where the observer is part
of what is modelled (von Foerster) — and to Ashby's law of requisite variety: the
model alone never holds the variety of what it imitates. In TSCG this becomes a
**cybernetic duo**: the **user is the pilot**, the **AI is the co-pilot**. The pilot
always decides in the last resort; the co-pilot's responsibility is to assist as well
as it can so that the decision is an *informed* one. This division holds "until
further notice": like every TSCG proposal, it is provisional and revisable, and TSCG
can be neither self-validated nor self-refuted
(`docs/CoreHypotheses/ModelSupersession.md`). The metaphor is a reading aid placed
in the narrative documents; inside M3, Gs stays a pure algebra (§2.4).

---

### 2.2 Three Monoidal Grammars

The formalisation is **constructivist** and **inspired by** the commutative variant of
the Lambek calculus (Lambek, 1958) and by free commutative monoidal categories
(Mac Lane, 1963); it borrows their shape, not their full theory. Its purpose is
modest: to give a structured articulation from the most abstract layer of
representation (M3) to the most concrete one (M0) — concrete in the sense of an
*experimentable maquette*, not of a model of reality. Each grammar has one operator,
one neutral element and its own typed primitives; the operator alone identifies the
grammar. `×` binds tighter than `+`, which binds tighter than `|`:
`A × St + R | K` reads `((A × St) + R) | K`.

| Grammar | Operator | Neutral element | Acronym | Primitive types |
|---|---|---|---|---|
| **Gt** — Territory (Eagle Eye) | `×` | EmptyTerritory | **ASFID** | A, St, F, It, D |
| **Gm** — Map (Sphinx Eye) | `+` | EmptyMap | **REVOI** | R, E, V, O, Im |
| **Gs** — Stereopsis (Odin's Wisdom) | `\|` | StereopsisEmptySet | **TKSL** + poles | T, K, Ss, L, `_^`, `_$` |

Together they form **Base16**, the 16 primitive types 𝕋₀ that generate every TSCG
type expression (the operators are not counted).

**Axioms and theorems, not facts.** The primitive types play the role of **axioms**,
and the monoidal formulas the role of **theorems**: expressions built from the axioms
by the rules of the grammar, and consistent with them. Neither the axioms nor the
theorems prove anything about reality. As Poincaré put it: « Les mathématiciens
n'étudient pas des objets, mais des relations entre les objets ; il leur est donc
indifférent de remplacer ces objets par d'autres, pourvu que les relations ne changent
pas. La matière ne leur importe pas, la forme seule les intéresse. » (*La Science et
l'Hypothèse*, 1902, ch. II) — *mathematicians do not study objects but the relations
between objects; it matters little to them if the objects are replaced by others,
provided the relations do not change; the matter does not concern them, only the
form.* TSCG's formulas are forms of this kind. What the notation does in practice is
checkable, within stated limits: the acceptance gate runs two targeted constraints on
every M2 formula (no bare `S` or `I`, no TeX serialisation) together with the
structural grammar shared with M3 (§6.3). A full check of the alphabet and operators
does not exist yet; it is recorded debt. The operators are **monoidal
products, not tensor products**: no metric, no Hilbert space, no inner product, no
scalar multiplication. Coherence, written `A × St × It | R + O`, means the co-presence
of its types, not a quantity. This is the outcome of the **Structural Grammar
migration**, which replaced the earlier tensor reading of the framework (§7.2).

<div style="text-align:center"><img src="Screenshots/Screenshot-TscgFoundationGrammar-M2ConceptOnMonodialGrid.png" width="88%" alt="Figure 1 — TSCG Base16 hexagonal monoidal grid"/></div>

*Figure 1 — The Base16 hexagonal monoidal grid (TscgFoundationGrammar): an M2 concept
shown as a configuration of M3 primitive types.*

---

### 2.3 Gt and Gm — the Eagle Eye and the Sphinx Eye

| Gt (×) | Territory: what to look for in the system | Gm (+) | Map: what to look for in the model |
|---|---|---|---|
| **A** Attractor | convergence points, stable states, equilibria | **R** Representability | the state can be encoded and decoded |
| **St** Structure | spatial or topological organisation | **E** Evolvability | the model generates novel predictions |
| **F** Flow | exchange of matter, energy or information with the environment | **V** Verifiability | predictions can be tested against observations |
| **It** Information | content distinguishing this state from alternatives | **O** Observability | the phenomenon can be detected and measured |
| **D** Dynamics | capacity for temporal evolution | **Im** Interoperability | the model can interface with other models |

Information (**It**, Territory) and Interoperability (**Im**, Map) are always kept
distinct: the index is part of the symbol. Gt carries **structural axioms** stated as
qualitative rules, not inequalities — e.g. Flow cannot be absent from the formula of
a non-degenerate system, since no real system is perfectly isolated.

**At M0, a primitive type is a qualitative reading grid.** Each ASFID or REVOI type
names an aspect of the instance to look for and describe, with **no numeric value**.
Earlier versions scored each type on [0, 1]; that family of scores has been retired,
because a model is not legitimate to evaluate itself (§5).

---

### 2.4 Gs — Odin's Wisdom

Gs reifies the synergy of the two eyes as a third grammar, with operator `|`. Each
nominal type is an **irreducible inter-grammar mediator**, derivable neither from
ASFID nor from REVOI:

| Type | Question | Grounding |
|---|---|---|
| **T** Temporality | *When?* | not derivable from F, D or Im |
| **K** Knowledge | *What does it mean?* | Maturana & Varela; Husserl (1913); Peirce |
| **Ss** Symbol | *What is the sign for?* | Peirce; Saussure; Eco |
| **L** Localizability | *Is the system converging toward its attractor?* | Wiener; Ashby (ordinal, no metric) |
| `_^` / `_$` | positive / negative pole | polarity modifiers |

The poles turn one formula into a pair of opposite concepts: `A × St × It | R + O | _^`
is Coherence, `… | _$` is Incoherence. Their fusion is a **derived** element, the
**EquilibriumPole** `_0 = _^ | _$` — neither excess nor deficit; Base16 is preserved.
**Gs is an algebra, not a feedback loop**: it
names where the two perspectives fuse; it runs, measures and regulates nothing. (Its
limit configurations and the hybrid notation are detailed in Appendix D.)



---

### 2.5 Korzybski Without a Gap: Φ and Ψ

*The map is not the territory* (Korzybski, 1933) is a foundation of TSCG. M3
formalises it with a **coupling** of two directed passages, together called
**Synesthesia** (one perspective evokes the other): **Φ : Gt → Gm**, a **projection**
(observation — like a cartographic projection, the Map keeps some invariants and
distorts others), and **Ψ : Gm → Gt**, a **grounding** (interpretation — the Map is
brought back to the ground, in the sense of symbol grounding; Harnad, 1990). Ψ is not
the inverse of Φ: what the projection lost does not come back. The formalisation is
deliberately minimal: **Φ is never a perfect isomorphism**, and that imperfection is
constitutive of modelling. TSCG derives **no
gap, distance or disparity** from it; the scalar "epistemic gap" of earlier versions
was retired with the scores it was computed from (§5).

The iterative Territory ↔ Map **alignment** is not part of the grammar either: it is
the validation done at the end of modelling by the maquette's users and observers (§5).

---

### 2.6 Types and Producing Functions, in Brief

The 16 primitives form the base level of a small type hierarchy whose upper levels are
the M2 formulas, the M1 combos and the M0 instances. A poclet is then a proof term
*inside the system* — it shows that a maquette inhabiting a conceptual type can be built,
and proves nothing about the real system. Combos are named by two **producing
functions**, Fm2 (from GenericConcepts) and Fm1m2 (with at least one Domain), which name
an emergence and therefore do not compose. Details in Appendix D.

---

### 2.7 Facets

A type tree files each thing in one place, and some things refuse to fit. The
platypus is the classic case: it is a **mammal** — that is its place in the tree — yet
it lays eggs. Making "egg-laying mammal" a new branch would bend the tree for one
special case. A **facet** does it without touching the tree: the platypus stays a
mammal, and on a separate axis, *mode of reproduction*, it takes the value
**oviparous**. The axis is orthogonal to the tree (it cannot be derived from it), has
a closed set of values, and can be shared by any branch.

TSCG adopts this mechanism from Ranganathan's faceted classification (1933). An
`m3:Facet` is a classificatory axis, published as a SKOS concept scheme; its values
(`m3:FacetValue`) are attached to an instance by `m3:hasFacetValue`, and an instance
may carry several. A facet value is a conferred, contingent, Map-side role — it says
how the instance is *used or read*, not what it *is*.

The first facet in use is **Audience** — *for whom* an artefact is produced:
**KitArchitect** (builds the kit), **KitCrafter** (builds maquettes with it),
**KitUser** (explores the maquettes). The Compendium filters its content by this facet
(§6).

---

### 2.8 The Lower Layers, and Keeping Each in Its Place

M2 holds the atomic GenericConcepts (§3); M1 adapts them to knowledge fields
(`M1_Domains`, one extension module per field under `ontology/M1_extensions/`) and holds
the combos; M0 holds the instances (§4), each with an M0 ontology type declared in M3.
Every TSCG model carries a **defeasibility status** — `provisional` by default — and is
held until an observer refutes it or a better model supersedes it. All layers are
JSON-LD on the W3C Semantic Web stack, reusing standard vocabularies rather than
inventing them (Appendix D, §6).

**Keeping each layer in its place.** A concept belongs to the most general layer its
evidence supports, and no higher. The named anti-pattern is **Ontological
Overfitting** — one M2 concept per phenomenon instead of a composition of existing
ones (`docs/CoreHypotheses/OntologicalOverfitting.md`). An M2 candidate must pass
three tests — Decomposability, Transdisciplinarity (at least six genuinely unrelated
domains), Atomicity — or is placed in M1 or rejected (§3.4).
