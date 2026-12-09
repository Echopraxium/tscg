## 3. The GenericConcepts Layer (M2)

### 3.1 A Concept Has a Signature

A **GenericConcept** is a concept described by a **structural-grammar formula**: a
combination of the primitive types of Gt, Gm and Gs with their operators (§2.2). Its
`×` part is best read as a **monomial** over the primitive types — `A × St × F` as one
reads x²y in school algebra: a product whose order does not matter and in which a type
may recur (Imbrication is `St × St`, that is St²). It is a monomial as a *form*: no
coefficient, no evaluation, no quantity. (The pole, `| _^`, and the Map part of a
formula such as Coherence, `A × St × It | R + O`, fall outside the monomial.)

Unlike a physical dimension — energy and torque share M·L²·T⁻² and remain two
quantities — a TSCG signature is meant to tell its concept apart: two concepts that share
a signature are **debt** (rule R4 of the formula review WS-3, revised in November 2026).
That debt is measured: at HEAD `e06273d9`, 32 of the 82 GenericConcepts still share their
signature with at least one other, in 10 groups (60 distinct signatures in all, under
commutativity), and WS-3 resolves them decision by decision (§3.6). Until it does, the
verbal definition tells such concepts apart.

The formula claims the **co-presence** of its types, with multiplicity, not a sum of
parts. Homeostasis,
`A × St × F | L`, is not Attractor plus Structure plus Flow: it is a stable
organisation, open to its environment, held near an attractor, and read through
Localizability — is the system converging toward it? Remove one type and the concept
changes. This is a structural claim in the language of free commutative monoidal
categories, not a quantity: no type carries a weight, and no formula is evaluated.

Two relations organise the concepts among themselves:

- **Specialisation** (`rdfs:subClassOf`): a Tropism (`A × St × D × F`) is a Behavior
  (`St × D × F`) that has an attractor. Read as monomials, a specialisation should show as
  divisibility — the parent's signature divides the child's. That is a test, not a rule
  of the ontology: specialisations are *declared*, and only 5 of the 10 declared inside M2
  pass it at HEAD `e06273d9` (Tropism ⊂ Behavior, Step ⊂ Node, Duplication ⊂ Process,
  State ⊂ Node, Memory ⊂ Representation); the others are under review with the formulas
  (WS-3, §3.6).
- **Polarity**: one formula, two poles. Entropy is `F × It × D | _^` and
  `F × It × D | _$`; Coherence and Incoherence are the two poles of
  `A × St × It | R + O`. A pair of opposites is one concept, not two.

Combining *named* concepts is not done in M2: it is the job of the producing function
Fm2, whose results — the GenericConceptCombos — live in M1 (§2.6, §3.4).

---

### 3.2 Nine Families

The atomic concepts are grouped in nine families by their dominant structural role.
The counts below were measured at HEAD `e06273d9` (concepts carrying
`m2:hasStructuralGrammarFormula`; M2 holds no combo since ontology lot B1); Appendix C is generated from
HEAD at the time of publication.

| Family | Concepts | Examples (formula at HEAD) |
|---|---|---|
| **Structural** | 24 | Network `St × It × F` · Coherence `A × St × It \| R + O \| _^` |
| **Dynamic** | 17 | Process `D × F` · Bifurcation `D × F \| L` · Modelisation `D × F × It \| R + V + E` |
| **Regulatory** | 10 | Homeostasis `A × St × F \| L` · Threshold `A × It × D \| L` · TriadicBalance `A × F × D \| _=` |
| **Ontological** | 9 | Context `O + R + Im + E` · Observer `It × A \| O + Im \| K` |
| **Informational** | 8 | Signal `It × F` · Language `Ss × F \| K` |
| **Relational** | 5 | Mediator `F × It \| K` · Agent `St × It × D \| K` · Role `Ss \| K` |
| **Adaptive** | 4 | Adaptation `It × F × D` · Resilience `A × St` |
| **Energetic** | 4 | Dissipation `F × D` · Transducer `F × St × It` · Entropy `F × It × D \| _^` |
| **Teleonomic** | 1 | Self-Organization `A × It × D` |
| **Total** | **82** | |

The families are a reading aid, not a partition of the world: a family names the role
a concept mostly plays in the kit, and a concept could be argued into another one.

---

### 3.3 Stereopsic Concepts

Most concepts are written in the Territory grammar alone. A large minority — 40 of
the 82 at `e06273d9` — use the Stereopsis operator `|`: they are **stereopsic
concepts**, whose meaning needs the two perspectives at once. Three patterns recur:

- **Territory read through a Gs type.** Homeostasis `A × St × F | L` needs
  Localizability; Language `Ss × F | K` and Agent `St × It × D | K` need Knowledge —
  there is no language, and no agent, without meaning for someone.
- **Territory and Map fused.** Coherence `A × St × It | R + O` joins an aligned
  structure that shares information (Territory) with the fact of being represented
  and observed (Map). Modelisation `D × F × It | R + V + E` is both a structural
  operation and an act of knowing; it is the concept TSCG applies to itself.
- **A pole.** Entropy, Coherence, Convergence, Amplification and six others take
  their two forms through `_^` and `_$`; TriadicBalance uses the EquilibriumPole `_=`.

Stereopsic concepts are where the architecture earns its name: a concept like
Coherence cannot be stated in Gt alone or in Gm alone.

---

### 3.4 Keeping M2 Small

The value of M2 is its smallness: a short vocabulary that recurs across fields. Every
new concept makes the kit harder to learn and pushes it toward **Ontological
Overfitting** — one concept per phenomenon, which turns the map back into a copy of
the territory. Three instruments keep M2 compact:

1. **Polarity instead of new concepts.** Ten concepts carry two pole forms (§3.1);
   their opposites are not added as separate entries.
2. **Combos go down to M1.** An emergent pattern built from named concepts is a
   GenericConceptCombo, named by Fm2 in `M1_CoreConcepts` — e.g.
   `Fm2(Stase, Entropy) = AbsorbingState`, `Fm2(Cascade, Amplification) =
   CascadeAmplification`. A pattern bound to one discipline is a DomainConceptCombo,
   named by Fm1m2 in that discipline's M1 extension, in the form the apex prescribes —
   e.g. `Fm1m2(Physics, Coherence) = LaserCoherence`. (Many DomainConceptCombos in the
   M1 extensions still take monoidal expressions as arguments instead of named
   concepts; their migration is recorded technical debt, `ontology/docs/_01_Worksite/TSCG_Debt_Overview.md`.)
3. **A three-test filter for candidates.** A concept proposed for M2 must pass, in
   order: **Decomposability** (it cannot be composed from existing concepts),
   **Transdisciplinarity** (it is found in at least six genuinely unrelated domains —
   physics, chemistry and engineering count as one cluster, not three) and
   **Atomicity** (it does not bundle two concepts). Otherwise it is placed in
   M1_CoreConcepts, in an M1 domain, or rejected. The filter is a written procedure
   (a skill used by the human–AI pair, Appendix B), not an automatic check.
   The six-domain rule ties M2 membership to the instance corpus: a concept is kept
   because maquettes in unrelated fields use it, not because it is prominent in one
   well-studied system.

---

### 3.5 An Example: Irreversibility Across Two Layers

The analysis of the NakamotoConsensus poclet produced one of the largest single M2
expansions (Processor, Transducer, Entropy, Stase, Coherence) and a chain that shows
how M2 and M1 work together:

```
M2   Processor (St × It × F × D)
       └─ Transducer (F × St × It)          converts one kind of flux into another
            └─ Dissipation (F × D)          the flux degrades
                 └─ produces Entropy (F × It × D | _^)     irreversibility appears
M1   Fm2(Storage, Entropy) = Inertia         the system keeps the trace
     Fm2(Stase, Entropy)   = AbsorbingState  a ground state sealed for good
```

The chain is read in the concepts' definitions, not in their formulas: Dissipation
(`F × D`) and Transducer (`F × St × It`) do not divide one another, and Transducer is a
declared sub-concept of Processor while its signature divides Processor's the other way
round — two of the specialisations under review (§3.1). The atomic concepts carry the
structure; the combos in M1 name what emerges when they meet. (Inertia and AbsorbingState were moved from an older M2 "Combo" family to M1,
where combos belong; M2 now holds no combo.)

---

### 3.6 Status of the Formulas

The formulas were developed in human–AI collaboration and are held as **provisional**
(defeasibility status, §2.8). They are also, in large part, **out of date**: most M2
formulas were written *before* the Stereopsis monoid Gs was introduced, and have never
been systematically re-examined in its light. Many concepts that should carry a Gs type
— Knowledge, Symbol, Localizability, Temporality, a pole — are still written in Gt
alone, and distinct concepts share a formula, which is debt (§3.1): 32 of the 82 fall
into 10 groups of identical signatures — Hierarchy, Stase, Resilience and Invariant are
all `A × St`; State, Capacity, Node and Component are all `It × St | L`. A dedicated
worksite, **WS-3 "Gs monoid review"**, reviews every formula, concept by concept; it has
taken ten decisions so far (Memory, Representation, Workflow, Observer and Threshold among
them) and brought the collision groups from 13, measured at the end of November 2026, to
10. The formulas quoted in this paper are those at HEAD `e06273d9`, while that review is
under way. Two kinds of check apply today. The acceptance gate (§6) runs two
targeted constraints on M2 formulas
(`ontology/toolchain/check-M2/M2_MonoidalFormula_Schema_shacl.ttl`: no bare `S` or `I`,
no TeX serialisation); it does **not** yet verify that a formula stays within the M3
alphabet and operators — two formulas at HEAD do not (Gradient, `F × T or It × T`; FeedbackLoop, written with named concepts). Whether a formula is *apt* — whether `A × St × F | L` really captures
Homeostasis — no tool can say: it is judged by people, through the maquettes that use
the concept (§5). The notation is inspired by monoidal categories (§2.2); whether it
satisfies their axioms in the strict sense has not been reviewed by a mathematician,
and the paper does not depend on it.
