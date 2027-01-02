## 3. The GenericConcepts Layer (M2)

### 3.1 A Concept Has a Signature

A **GenericConcept** is a concept described by a **structural-grammar formula**: a
combination of the primitive types of Gt, Gm and Gs with their operators (§2.2). Its
`×` part is best read as a **monomial** over the primitive types — `A × St × F` as one
reads x²y in school algebra: a product whose order does not matter and in which a type
may recur (Imbrication is `St × St`, that is St²). It is a monomial as a *form*: no
coefficient, no evaluation, no quantity. (The Choice, `| _<`, the marks `a**ω` and the
Map part of a formula such as Coherence, `A × St × It | R + O`, fall outside the
monomial.)

Unlike a physical dimension — energy and torque share M·L²·T⁻² and remain two
quantities — a TSCG signature is meant to tell its concept apart: two concepts that share
a signature are **debt** (rule R4 of the formula review WS-3, revised in November 2026).
That debt is measured: the M2 formula parser compares the normal forms of all formulas
(§2.2), and at HEAD (2026-12-29) no two of the 73 GenericConcepts share one.

The formula claims the **co-presence** of its types, with multiplicity, not a sum of
parts. Homeostasis, `A × St × F | L**_<`, is not Attractor plus Structure plus Flow: it is
a structure held near a stable attractor, its set point, open to the flows through which
the external perturbations come, and keeping its inside stable (`L**_<`, inside). Remove
one type and the concept changes. This is a structural claim, in a notation inspired by
free commutative monoidal categories (§2.2), not a quantity: no type carries a weight, and
no formula is evaluated.

Two relations organise the concepts among themselves:

- **Specialisation** (`rdfs:subClassOf`): a Tropism (`A × St × D × F`) is a Behavior
  (`St × D × F`) that has an attractor. Read as monomials, a specialisation should show as
  divisibility — the parent's signature divides the child's. That is a test, not a rule
  of the ontology: specialisations are *declared*, and 12 of the 18 declared inside M2 pass
  it at HEAD (2027-01-02), counting every type of the formula with its multiplicity (among them
  Tropism ⊂ Behavior, Dissipation ⊂ Process, Transducer ⊂ Processor, Memory ⊂
  Representation); the six others are under review with the formulas (§3.6).
- **The Choice**: one formula, two options. Entropy is `F × It × D | T | _<` and
  Negentropy `F × It × D | T | _>`; Coherence and Incoherence are the two options of
  `A × St × It | R + O`. A pair of opposites is one concept, not two. The two
  options are **signs, not coefficients**: an artefact to model a pair without any scalar. A
  sign tells which of the two, never how much. It is read by what the pair bears on: a
  *position* — first / last, near / far, inside / outside, minimum / maximum, default /
  alternative, origin / end — or a *variation* — plus / minus, amplification / attenuation.
  Amplification `_<` (gain > 1) and Entropy `_<` (ΔS > 0) are variations; the marks `L**_<`
  (inside) and `F**_<` (outgoing) are positions. Each concept names its two options.

Combining *named* concepts is not done in M2: it is the job of the producing function
Fm2, whose results — the GenericConceptCombos — live in M1 (§2.6, §3.4).

---

### 3.2 Nine Families

The atomic concepts are grouped in nine families by their dominant structural role.
The counts below were measured at HEAD (2026-12-28) (concepts carrying
`m2:hasStructuralGrammarFormula`; M2 holds no combo since ontology lot B1); Appendix C is generated from
HEAD at the time of publication.

| Family | Concepts | Examples (formula at HEAD) |
|---|---|---|
| **Structural** | 21 | Network `St × It × F \| R \| L` · Coherence `A × St × It \| R + O \| _<` · Stase `St × It × A \| T \| _><` |
| **Dynamic** | 14 | Process `D × F \| T` · Modelisation `D × F × It \| R + V + E` · Tropism `A × St × D × F` |
| **Ontological** | 8 | Environment `A × St × It × F × D \| O + Im \| T \| L` · Observer `It × A \| O + Im \| K` · System `St × It × D \| O + Im \| T \| L` |
| **Regulatory** | 9 | Homeostasis `A × St × F \| L**_<` · Regulation `A × D × F \| T \| L**_< \| K` · Threshold `A × It × D \| L` · TriadicBalance `A × F × D \| _<>` |
| **Informational** | 8 | Signal `It × F \| Ss \| T` · Representation `It × St \| R \| Ss` |
| **Relational** | 5 | Mediator `F**_> × F**_< × It \| Ss` · Interface `St × It \| Im \| Ss` |
| **Thermodynamic** | 5 | Dissipation `D × F \| T \| _>` · Transducer `St × It × F × D \| T**_<>` · Entropy `F × It × D \| T \| _<` |
| **Adaptive** | 2 | Adaptation `It × F × D` · Resilience `St × It × A × D × F \| E \| T` |
| **Teleonomic** | 1 | Self-Organization `A × St × It × F × D \| T \| _>` |
| **Total** | **73** | |

The families are a reading aid, not a partition of the world: a family names the role
a concept mostly plays in the kit, and a concept could be argued into another one.

---

### 3.3 Stereopsic Concepts

Most concepts — 62 of the 73 at HEAD (2027-01-02) — use the Stereopsis operator `|`: they are
**stereopsic concepts**, whose meaning needs the two perspectives at once (11 are written
in the Territory grammar alone, none in the Map grammar alone). Three patterns
recur:

- **Territory read through a Gs type.** Homeostasis `A × St × F | L**_<` keeps its inside
  stable (L); Composition `St × It × A | L**_<` holds its parts inside the whole,
  Decomposition `St × It × A | L**_>` lets them out; Mediator `F**_> × F**_< × It | Ss` relays a message as a sign (Ss), without
  necessarily understanding it; Signal `It × F | Ss | T` carries a coded meaning in time.
  Not every concept gains from a mark: none of the marks of `**` holds for all the
  examples of Signal (an action potential, a radio wave, a chemical messenger that
  diffuses), so its formula stays unmarked.
- **Territory and Map fused.** Coherence `A × St × It | R + O` joins an aligned
  structure that shares information (Territory) with the fact of being represented
  and observed (Map). Modelisation `D × F × It | R + V + E` is both a structural
  operation and an act of knowing; it is the concept TSCG applies to itself.
- **The Choice and its equilibria.** Eight concepts take their two forms through `_<` and
  `_>`; Balance and TriadicBalance use Ambivalence `_<>`, Stase and Invariant Neutral
  `_><`, Storage Oscillation `_(.)`; Transducer marks its time, `T**_<>` (a constant
  rate).

Stereopsic concepts are where the architecture earns its name: a concept like
Coherence cannot be stated in Gt alone or in Gm alone.

---

### 3.4 Keeping M2 Small

The value of M2 is its smallness: a short vocabulary that recurs across fields. Every
new concept makes the kit harder to learn and pushes it toward **Ontological
Overfitting** — one concept per phenomenon, which turns the map back into a copy of
the territory. Three instruments keep M2 compact:

1. **The Choice instead of new concepts.** Eight concepts carry two forms of the Choice (§3.1);
   their opposites are not added as separate entries.
2. **Combos go down to M1.** An emergent pattern built from named concepts is a
   GenericConceptCombo, named by Fm2 in `M1_CoreConcepts` — e.g.
   `Fm2(Stase, Entropy) = AbsorbingState`, `Fm2(Cascade, Amplification) =
   CascadeAmplification`. A pattern bound to one discipline is a DomainConceptCombo,
   named by Fm1m2 in that discipline's M1 extension, in the form the apex prescribes —
   e.g. `Fm1m2(Education, Synergy) = EducationalSynergy`. (Most DomainConceptCombos in
   the M1 extensions — 150 of the 153 at HEAD (2026-12-28) — still take monoidal expressions as
   arguments instead of named concepts; their migration is recorded technical debt,
   `ontology/docs/_01_Worksite/TSCG_Debt_Overview.md`.)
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
M2   Processor   (St × It × F × D | T)
       └─ Transducer (St × It × F × D | T**_<>)   converts one kind of flux into another
     Process     (D × F | T)
       └─ Dissipation (D × F | T | _>)            the flux degrades
            └─ produces Entropy (F × It × D | T | _<)   irreversibility appears
M1   Fm2(Storage, Entropy) = Inertia         the system keeps the trace
     Fm2(Stase, Entropy)   = AbsorbingState  a ground state sealed for good
```

The chain can now be read in the formulas too. Transducer is Processor with a marked
time, `T**_<>`: a conversion at a constant rate. Dissipation is a Process with the
option `_>`: the useful flux is attenuated. Entropy has the formula of Dissipation plus It
— it is the measure of the degradation Dissipation produces — with the option `_<`: the
entropy grows. The irreversibility belongs to the options, not to T. The atomic concepts carry the
structure; the combos in M1 name what emerges when they meet. (Inertia and AbsorbingState were moved from an older M2 "Combo" family to M1,
where combos belong; M2 now holds no combo.)

---

### 3.6 Status of the Formulas

The formulas were developed in human–AI collaboration and are held as **provisional**
(defeasibility status, §2.8). Most were written before the Stereopsis monoid Gs, and
before the law of external composition `**` (§2.4b). Two reviews bring them up to date,
concept by concept. **WS-3** (the Gs review) re-examined them in the light of Gs and
resolved the groups of concepts that shared a formula: there were 13 at the end of
November 2026, there are none at HEAD (2026-12-28). **WS-17**, opened in December 2026, asks of each
formula whether a mark of `**` says what its comment had to explain in prose — a mark only
if the comment affirms its reading, one concept per lot; at HEAD (2027-01-02) it has rewritten
Homeostasis, Mediator, Entropy, Regulation, Composition, Self-Organization and Convergence, and kept Signal unmarked. The formulas quoted in this
paper are those at HEAD (2027-01-02), while that review is under way.

Two kinds of check apply. The M2 formula parser, run by the acceptance gate (§6.3), reads
every formula against the alphabet and the marks table of M3; its findings are frozen in
the gate and lowered only by repairing formulas. At HEAD (2026-12-28) it reports five formulas outside
the grammar: Code, Language and Signature put Ss inside a Territory product `×`; Gradient
(`F × T  or  It × T`) holds two formulas in one string; FeedbackLoop is written with named
concepts. Whether a formula is *apt* — whether `A × St × F | L**_<` really captures
Homeostasis — no tool can say: it is judged by people, through the maquettes that use the
concept (§5). The notation is inspired by monoidal categories (§2.2); whether it
satisfies their axioms in the strict sense has not been reviewed by a mathematician,
and the paper does not depend on it.
