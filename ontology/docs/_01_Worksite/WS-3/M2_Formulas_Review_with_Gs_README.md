# M2 Formulas Review with Gs — Worksite README

**Author**: Echopraxium with the collaboration of Claude AI
**Version**: 1.10.0
**Date**: 2026-12-09
**Status**: OPEN — decisions recorded, execution pending
**Layer**: M2 (`M2_GenericConcepts.jsonld`, v16.17.0 at time of audit)
**Pipeline phase**: Phase 0 (change request) + Phase 4 (semantic decisions) of
`tscg-ontology-diagnosis-pipeline`. Phases 2/3/5 not yet run.

> **Notation (lot Gs-3a, 2026-12-21)**: the Choice tokens of §2–§5 are written in the notation of 2026-12-20
> (`_<` Instinctive, `_>` Considered, `_<>` Ambivalence, `_><` Neutral, `_(.)` Oscillation); the records were
> made in the former notation (`_^`, `_$`, `_=`, `_<>`). The §9 changelog keeps the former tokens.

---

## 1. Purpose

The Stereopsis monoid **Gs** (`𝕋₀(|) = {T, _<, _>, K, Ss, L}`, plus the derived
element `_0`) was introduced *after* most M2 canonical formulas were written.
Those formulas have **never been systematically re-examined** in its light.

This worksite is that re-examination: a full review of the **97 canonical formulas**
carried by `m2:hasStructuralGrammarFormula`, asking of each one whether it is
under-specified because Gs was not available when it was authored.

**Trigger**: audit session 2026-07-18 (Michel + Claude), during SC-2 preparation.
Two atoms — `State` and `Symmetry` — were found to carry single-primitive formulas
that Michel judged "too basic on a systemic level". Investigation confirmed
attested residue in both. See §5.

---

## 2. Baseline measurements (M2 v16.17.0, audited 2026-07-18)

| Metric | Value |
|---|---|
| Canonical formulas (`m2:hasStructuralGrammarFormula`) | **97** |
| …already SC-2 conformant (no bare `S`/`I`) | 54 |
| …carrying bare `S` or `I` (SC-2 perimeter) | 43 |
| …using **any** Gs primitive (`T`, `K`, `Ss`, `L`) | **18** (≈19 %) |
| …using an oriented pole (`_<` / `_>`) | 11 concepts |
| …using the equilibrium element `_0` | 2 (`Balance`, `TriadicBalance`) |
| …using `T` | **1**, and it is malformed (`Gradient`, see F3) |
| …using `\| T` (correct stereopsic form) | **0** |
| Distinct formula-collision groups | 14 |

**The headline figure is 18/97.** Roughly four fifths of the M2 corpus predates any
serious use of Gs. That is the quantitative justification for this worksite: it is
not a suspicion, it is measurable.

---

## 3. Scope boundary — this worksite is NOT SC-2

The two must not be merged. They differ in nature, risk, and validation gate.

| | **SC-2** (notation) | **This worksite** (semantics) |
|---|---|---|
| Nature | Mechanical substitution | Conceptual revision |
| Content | `S → St`, `I → It` on 43 formulas | Formula redesign, definition rewrite |
| Risk | Nil (no semantics touched) | Requires domain validation |
| Golden impact | Predictable | Must be assessed per decision |
| Authority | LLM may execute | **Michel only** (semantic architecture) |

**Consequence for `State` and `Symmetry`**: both are inside the SC-2 perimeter
(they carry bare `I` and `S`). SC-2 ships them as the plain migration
`State = It`, `Symmetry = St` — *mandatory*, since SC-2 introduces a SHACL shape
forbidding bare `S`/`I` in atom formulas. Their semantic revisions (§5) ship here,
later, as separate commits.

Cost: the formula field of both concepts is edited twice. This is accepted
deliberately, to buy a readable validation gate — if the golden moves, one can tell
whether it came from notation or from semantics.

---

## 4. Attested rules confirmed during the audit

These are not new rules. They were already in the corpus, and the audit surfaced
them. They are recorded here because they *ground* the decisions in §5 — no formula
below is improvised.

**R1 — Poles are orientation; `_0` is non-orientation.**
All 11 concepts carrying `_<`/`_>` are **directed pairs**: Encoding/Decoding,
Recognition/Reuse, Positive/Negative Synergy, Fusion/Fission,
Activation/Inhibition, Convergence/Divergence, Composition/Decomposition,
Amplification/Attenuation, Entropy/Negentropy, Coherence/Incoherence,
Potentialization/Depotentialization. `_<` marks the onset/amplifying/constructive
direction, `_>` the terminus/attenuating/destructive one. Therefore
`_0 = _< | _>` is the fusion of both directions — i.e. **the absence of a
privileged direction**.

**R2 — Absence of `D` encodes reversibility by construction.**
Stated explicitly in `m2:Stase`: *"Stase is NECESSARILY REVERSIBLE — this
reversibility is structurally encoded by the ABSENCE of D in the structural formula
(a-temporal state)"*, and in its `m2:m3Note`: *"Absence of D in structural formula
guarantees reversibility by construction — no temporal sealing possible."*

**R3 — Formulas are commutative.** Confirmed by Michel, 2026-07-18. The Territory
segment is a multiset: `D × It ≡ It × D`. Collision tests in this worksite normalise
accordingly.

**R4 — REVISED (Michel, 2026-11-28): two concepts sharing the same formula are debt.**
Normalised as in R3, an identical formula (all segments) for two GenericConcepts is a
defect to repair, one group at a time, each new formula decided by Michel (§7 rule 2),
with the collision check of §7 rule 3. Measured on HEAD `4ace790` (M2 v16.45.0): 92
formulas, 67 distinct normalised forms, **13 collision groups (33 concepts)**; 12 after
GS-5, 11 after GS-7, **10 after GS-8 (32 concepts, M2 16.50.0)**. A shared *Territory core* with a different Gs or Map segment is not a collision
(the `Synergy` precedent below stays valid). The superseded text is kept for history:

> *R4 (2026-07-18) — A formula is not an identifier.* 14 collision groups already exist
(e.g. `It × St × D` is shared by Emergence, Path, Segmentation, Step,
Transformation; `A × St` by Hierarchy, Invariant, Resilience, Stase). Formula
collision is therefore **not disqualifying**. Precedent for discrimination resting
entirely on the Gs suffix: `Synergy = It × D | _< / _>` shares its Territory core
with Event, Trigger and Action.

**R5 — Gs primitives are irreducible.** Each Gs primitive carries an explicit
anti-reductionist clause (`T`: *"irreducible — not derivable from F, D, or Im"*;
same pattern for `K`, `Ss`, `L`). A Gs primitive is **never** a composition of Gt/Gm
primitives, whatever the prose of its definition may suggest. See F1.

---

## 5. Decision records

### GS-1 — `m2:State` : `I` → `It × D | T`

**Status**: DECIDED by Michel (2026-07-18). Execution pending.

**Attested residue.** `State` was defined as `I` alone, with the comment
*"Instantaneous configuration of system variables"*. M3 defines the primitive `I`
(Information) as *"Encoded content distinguishing this system **state** from
alternatives"* — the primitive's own definition already contains the notion of
state. `State = It` was therefore **near-tautological**: the concept added nothing
to its own primitive. This is a real defect, not a fabricated one.

**Michel's reading (the resolving argument).** A State is a **state variable**:
it changes dynamically and can be *measured at each instant t*. This dissolves the
apparent tension between "instantaneous" and "dynamic" — in control theory the state
is the minimal information at instant *t* that determines future evolution (Markov
property). Instantaneity is not the absence of dynamics; it is the *support* of
dynamics.

**Component justification.**

| Component | Role |
|---|---|
| `It` | the configurational content |
| `D` | the state determines the evolution (state-variable semantics) |
| `\| T` | measurable at each instant *t*; the temporal cut is a Territory/Map correspondence |

**Why `T` and not more `D`.** M3 states that `T` captures *"what is relational in
time — **not what a system does in time (F, D)**, nor how a model qualifies time
(Im), but how Territory and Map correspond temporally"*. `T` therefore does **not**
carry the dynamic aspect; `D` must be present explicitly for it. Conversely `T` is
what makes the "instant" observer-relative (a market's state per second, a star's
per millennium).

**Collision check**: no exact collision, verified across 17 files (M2 +
M1_CoreConcepts + all M1 extensions). Territory-core neighbours sharing `{D, It}`:
Event, Trigger, Action (`D × It`) and Synergy (`It × D | _</_>`). Discrimination
rests on `| T`, which is legitimate per R4.

**First correct use of `T` in the corpus** — see F3.

**Remaining work when executed**: rewrite `rdfs:comment` (the current wording stops
at "instantaneous configuration" and must carry the state-variable reading); set
`m2:isStereopsic` to `true` (currently absent); decide on the missing `sphinxView`
(open it or declare it empty).

---

### GS-2 — `m2:Symmetry` : `S` → `St | _0`

**Status**: DECIDED by Michel (2026-07-18). Execution pending.

**Attested residue.** `Symmetry = S`, comment *"Invariance under transformation."*
`Invariant = S × A`, comment *"Property unchanged under specific transformations or
operations."* The two definitions were **near-identical**, and Symmetry's formula
was strictly the poorer. Left as-is, this is an OntologicalOverfitting signature
(two concepts for one phenomenon) — or, at minimum, an under-differentiation defect.

**Michel's reading.** Symmetry is **reversible** and **non-oriented**. Both criteria
map onto rules already attested in the corpus:

| Criterion | Formal encoding | Source |
|---|---|---|
| non-oriented | `\| _0` (fusion of `_<` and `_>` = no privileged direction) | R1 |
| reversible | **absence of `D`** in the formula | R2 (Stase) |

`St | _0` satisfies both — the second one *by construction*, with nothing to add.

**Resolution of the Symmetry/Invariant duplication.** The pair becomes crisply
distinct on the orientation axis:

- `Invariant = St × A` — **oriented** (preserved *toward* an attractor)
- `Symmetry = St | _0` — **non-oriented**

And the equilibrium family reads cleanly:

- `Symmetry = St | _0` — static **structural** equilibrium
- `Balance = A × St × F | _0` — **dynamic** equilibrium (attractor + flow)

**On the missing "transformation".** An objection was raised during the audit: the
formula says nothing about transformation, yet "invariance under transformation" is
the classical definition. Michel's position resolves it — the transformation is the
**means of revealing** the symmetry, not what the symmetry *is*. What it is: a
structure with no privileged direction, hence reversible. The formula states exactly
that. **The `rdfs:comment` must be rewritten accordingly** — otherwise formula and
definition describe two different things.

**Collision check**: no exact collision (17 files). Third use of `_0` after Balance
and TriadicBalance — an attested pattern, not a new construct.

**Remaining work when executed**: rewrite `rdfs:comment` (reversibility +
non-orientation); remove or redo the `sphinxView` (see F4).

### The L cluster — trigger (2026-10-10)

While modernising `Component` for the *Digital-Logic-Sim* poclet candidate, the only way
to give `m1:Component` an orientation toward the whole's Attractor was through an M2
parent carrying L (combo arguments are named concepts, never primitives — SC-1). None
carries L cleanly. Investigation shows L is **misallocated** across M2.

**Attested residue (HEAD `6e8035d`).**

`m3:bicephalous:typeL` — label *Localizability*, question *"Converging?"*, definition:
ordinal discrimination of the convergence direction toward an Attractor by successive
state comparison (Wiener, Ashby, Conant & Ashby, Powers). `m3:rejected_names` rejects
*"Origin"* because it *suggests a metric/spatial notion*.

| Concept | Formula at HEAD | L… |
|---|---|---|
| `Homeostasis` | `A × St × F \| L` | ✅ M3 sense |
| `Bifurcation` | `D × F \| L` | ✅ plausible |
| `Topology`, `Space` | `St \| L` | ❌ spatial reading (rejected by M3) |
| `Node`, `Capacity` | `St × It \| L` | ❌ spatial reading |
| `Component` | `St × It \| L` | ❌ — leaves M2 (WS-13) |
| `Regulation` | `A × St × F` | absent — L *is* cybernetic regulation |
| `Alignment` | `It × A × St` | absent — "progressively reduce discrepancy" |
| `Tropism` | `A × St × D × F` | absent — "orientation toward an Attractor" |
| `Convergence` | `F × D \| _<` / `F × D \| _>` | absent — converge/diverge encoded by poles |

L is present where its **rejected** reading applies and absent where its **definition**
applies. Michel's hypothesis: L is under-analysed; the name ("Localizability" = place)
drove the attributions more than the definition (convergence).

### GS-3 — `m2:Convergence` : `F × D | _< / _>` → `A × F × D | L`

**Status**: DECIDED by Michel (2026-10-10). Execution pending.

**Attested residue.** L's definition is literally "converging vs diverging" — the two
poles `Convergence` already carries — yet L is absent from its formula. The concept that
should carry the primitive does not (§7.1 razor: an attested residue, not a "too basic"
impression).

**Michel's reading (option a).** Convergence integrates the Attractor: the point where
flows gather plays the role of the Attractor — a lens' focus included. Consistent with
TSCG usage: an Attractor is not necessarily a goal.

| Component | Role |
|---|---|
| `A` | the gathering point (focus, basin) |
| `F × D` | flows / trajectories that evolve (kept from HEAD) |
| `\| L` | ordinal discrimination: getting closer or farther |

**Open within GS-3**: do the poles `_<` / `_>` stay (the two values L discriminates) or
become redundant with L? Collision check (§7.3) to run before execution.

**Remaining work when executed**: rewrite `rdfs:comment` (convergence *toward an
Attractor*), collision check over M2 + M1 Core + M1 extensions (R3 normalised).

### GS-4 — L is the *sense* of tropism; `Tropism` is a consumer of L

**Status**: PRINCIPLE DECIDED by Michel (2026-10-10). Formula not yet decided.

L is the compass (discriminates direction, implies no movement); `m2:Tropism`
(`A × St × D × F`, ⊂ `Behavior`) is the walk (behaviour following a gradient). A tropism
without direction discrimination would be random motion — L appears constitutive.
Candidate formula: `A × St × D × F | L`. **Michel decides** (rule A: `Tropism ⊂ Behavior`
already conforms; adding `| L` keeps it conformant).

### GS-5 — `m2:Observer` : `It × A` → `It × A | O + Im | K`

**Status**: DECIDED by Michel (2026-11-28) — executed in M2 16.46.0.
**Trigger**: Case Study WellsFargo (Step 2): Observer (`It × A`) and Threshold (`A × It`)
were the same formula under R3 — the observation reference and the target, collapsed.

Michel's reading: *"the Observer shares (Im) the observability (O) of a system in the form
of Patterns"*, and it must involve Gs. Territory `It × A` (information referred to an
attractor, the existing signature) · Map `O + Im` · Gs `K` (contextualisation into meaning,
the Gs primitive Pattern also carries). L was rejected for Observer: it is the comparator of
regulation (Homeostasis, Thermostat) and would have pulled Observer toward the regulator.
Collision check (M2 + M1_Core + all M1 extensions, R3-normalised): none. Threshold is
unchanged (`A × It`); the collision group disappears.

Consequences in the same lot: perspective `map` → `dual`; `m2:isStereopsic true`; the
proposed `sphinxView` `O + Im + V` (PROPOSITION) removed, superseded by the formula. The
generation of Patterns goes through a Process: `Observer m2:implementsProcess m2:Workflow`,
`Observer m2:generates m2:Pattern` — the Workflow carries the attributes of the generation,
the relation stays binary. `m2:produces` (phantom, used once on Dissipation) renamed
`m2:generates` and declared; `m2:implementsProcess` became an annotation property.

### GS-6 — `m2:Threshold` : `A × It` → `A × It × D | L`

**Status**: DECIDED by Michel (2026-11-28) — executed in M2 16.47.0, right after GS-5.

Michel's reading: *"a Threshold is a pole whose approach and crossing induce a change of
trajectory"*, the pole being **A** (not a Gs pole: `_<` / `_>` mark the onset / terminus of
a concept pair, `_0` the centre of a triadic balance). `It` the critical value (signature
`information_criticality`) · `D` the change of dynamics · `L` the approach (converging)
versus the crossing (direction reversed). Threshold is the *place*, `m2:Bifurcation`
(`D × F | L`) the qualitative change that happens there. Collision check (M2 + M1_Core + all
M1 extensions, R3): none. `m1:Hysteresis = Fm2(Threshold, Memory)` unaffected.
`m2:isStereopsic true`; `m3:eagle_eye:Dynamics` added to `m2:hasDominantM3`; perspective
`territory` kept (precedent: Bifurcation, State, Topology, all `… | L`, all `territory`).
Not done: a relation `Threshold m2:triggers m2:Bifurcation` (it would first require
`m2:triggers` as an annotation property — Debt Overview §4).

### GS-7 — `m2:Representation` : `It × St` → `It × St | R | Ss`

**Status**: DECIDED by Michel (2026-12-01) — executed in M2 16.48.0.
**Trigger**: candidate poclet *CognitiveBiases* (Step 2), while reviewing `m2:Memory`
(see the open front in §8): Memory was read as "a representation of a past Territory",
which sent the review to Representation first.

**Attested residue.** Formula `It × St`, purely Territory, while the concept carries
`m2:perspective: map` and the semantic signature `information_structure + symbol_mapping`:
formula and declared nature disagreed. `It × St` was also shared with `m2:Modularity`
(R4 collision group).

Michel's reading: *"a Representation is an information-bearing structure, made encodable
(R), which thereby gains a symbolic value (Ss)"*. Read as `((It × St) | R) | Ss`: the
structure is first made encodable, and the whole then stands for something else. `|` is
associative, so the formula is stored flat; the reading order is kept in `rdfs:comment`.

Path to the decision (kept for the record):
- `It × St | K | Ss` (full Peircean triad, K = interpretant) — **K removed by Michel**:
  what is represented is not necessarily knowledge.
- `It × St + R | Ss` — **ill-typed**: `+` has domain Gm × Gm (`M3_GrammarFoundation`),
  `It × St` is Gt; only `|` joins Territory and Map. Precedence `× > + > |` would have read
  it `((It × St) + R) | Ss` — the parentheses did not repair the typing.

Collision check (M2 + M1_Core + all M1 extensions, R3): none. The Modularity / Representation
collision disappears. `m2:isStereopsic true`; `rdfs:comment` rewritten; perspective `map` **kept** — Michel: *the Territory
served as raw material to build the Representation, but the Representation is on the Map
side*. (`dual` was briefly applied on an inference from the Observer precedent, then
reverted: see F10.)
Consequence noted: `m2:Memory` is not made a subclass of Representation; it shares the core
`It × St` only (provisional, §8).

### GS-8 — `m2:Workflow` : `St × D × F` → `St × D × F | R + V`

**Status**: DECIDED by Michel (2026-12-05) — executed in M2 16.50.0.
**Trigger**: Case Study WellsFargo, query 5 of the SPARQL sample (Tei Brown's review)
printed the two concepts with the same formula.

**Attested residue.** Behavior and Workflow both had `St × D × F` (R4 collision group).
Their own definitions already separated them on one axis: Behavior *describes* what is
observed (Territory, implements `m2:Observable`); Workflow *prescribes* what should occur
(Map-oriented, `sphinxView` PRIMARY, implements a Process). The formula erased that axis.

Decision: option b (proposed by Claude, chosen by Michel) — Behavior keeps `St × D × F`
(pure Territory; `Tropism ⊂ Behavior` from GS-4 unaffected); Workflow gains the Map segment
`R + V`: the prescription **represents** the Process (R) and the execution can be
**verified** against it (V: conformance, audit). Same move as `Scope = Layer + V`.
Considered and not kept: `| R` alone (option a); a Gs primitive `| Ss` (a prescription
exists as a written artefact — that describes its medium, not its role towards execution).
In the WellsFargo maquette the gap between the Reporting workflow and the observed
Gaming behavior is the Goodhart drift; V is what makes that gap expressible.

Collision check (M2 + M1_Core + all M1 extensions, R3): none. `m2:isStereopsic true`;
`rdfs:comment` extended; perspective `dual` kept.

### GS-9 — `m2:Memory` : `∫(D−F)dτ` → `It × St | R + Im | Ss | T`

**Status**: DECIDED by Michel (2026-12-09) — executed in M2 16.52.0 and M1_CoreConcepts 2.31.0.
**Trigger**: poclet CognitiveBiases (bias family "what to remember"); evidence: poclet PietStep
(a stack is `Storage`, a memory is inert until read).

**Attested residue.** `∫(D−F)dτ` is outside the grammar (neither `∫` nor `−` belongs to a
monoid). It read Memory as an *accumulation* over time — which is what `Storage` does.

**Michel's reading.** *"Memory is the encoding of a Map (with loss) and allows the observed
Territory to be restored"* — a performance recorded as MIDI restores the melody without all
of the performer's nuances. What is restored is not the original, but it is statistically
reliable enough to identify which part of the Territory was restored; the loss of detail is
traded for a gain in restitution capacity (an identifiable and interoperable part of the
Territory). Examples: digitisation of sound / image; patterns and symbols; sensory and
sensorimotor memory (waggle dance, taste of a fruit, conjuring trick).

| Component | Role |
|---|---|
| `It × St` | an information-bearing structure (inherited from Representation) |
| `\| R` | made encodable |
| `+ Im` | interoperable: readable by other systems (Michel: "identifiable et interopérable") |
| `\| Ss` | symbolic nature of what is retained (notes, events, Patterns) |
| `\| T` | gives a past back later |

Not in the formula: F (nothing is exchanged), D (inert until read), poles (writing `_<` /
reading `_>` belong to `m2:Coding`), the loss (the Map is not the Territory: it is produced
by `m2:Dissipation`, and what is lost — typically the Signature — is an instance property),
V (a Memory is not necessarily verified; integrity is carried by an `m2:Signature` when it
is needed — composition, not a wider formula).

Decisions in the same lot (all Michel, 2026-12-09):
- `Memory ⊂ Representation` (rule A, WS-13 D1: every parent factor present); perspective
  `territory` → `map`; `m2:isStereopsic true`.
- **New ConceptContract `m2:Restorable`** ("contract extracted from Storage"), implemented by
  Storage and Memory: what is retained can be given back; restitution may be lossy but must
  identify what was retained; the loss is produced by Dissipation → Entropy (a loss of
  quantity for Storage, of detail for Memory); integrity is checked through a Signature
  (MD5 of an ISO image, telecom checksum, read-after-write). Two grades: identification /
  integrity.
- **`m2:Stateful` kept, rewritten per WS-13 D3** (state variables, Markovian, no history —
  "avec état"); its history clause moved to Restorable; Memory and Storage no longer
  implement it (State, Homeostasis do). The T of D3 is left to WS-13 L4.
- **Family `m2:Energetic` renamed `m2:Thermodynamic`** (second law: conservation and
  degradation of what a system holds or converts); old IRI deprecated; Memory joins
  Dissipation, Entropy, Storage, Transducer. The old definition ("High F, high D") excluded
  Storage and Memory.
- **`m1:Inertia` = `Fm2(Memory, Entropy)` → `Fm2(Storage, Entropy)`**: Inertia accumulates
  Entropy. In Memory the past can be restored; in Inertia the past weighs, but cannot be
  restored. `m2:Entropy` `generativeChain` `→[Memory]→ Inertia` becomes `→[Storage]→`
  (removes a loop: Memory degraded by Entropy, and Entropy passing through Memory).

Collision check (M2 + M1_Core + all M1 extensions, R3): none — no formula carried `| T`
before; nearest is Representation (differs by `+ Im` and `| T`). Gate: M2 D1 1330 → 1327
(the three bare keys of Memory's Territory `eagleView` deleted with it; G8 / G2 unchanged).
Reasoner (Java 25, VM): M2 and M1_CoreConcepts PASSED.

**Residues left for the next lots**: `m1:Hysteresis` — resolved by GS-10. Instances —
resolved 2026-12-09 (lot 3, Michel's decisions): ExposureTriangle (Memory kept: sensorimotor
memory, copied formula updated); KindlebergerMinsky (Memory kept: institutional forgetting —
a Memory degraded by Dissipation; nothing to change); Thermostat (Memory → State, Hysteresis
texts updated); ButterflyMetamorphosis (option a: Memory narrowed to larval learning; imaginal
discs and epigenetic states read as State); CellSignalingModes (option b: Memory → State);
`M1_Education` Prior Knowledge mapping reworded; copies of `Fm2(Memory, Entropy)` in the
Thermostat and WellsFargo folders updated. **Still open**: live documentation that uses the
old formulas as examples — `M3_GrammarFoundation.jsonld` (two Fm2 examples),
`M1_CoreConcepts_README.md`, `OntologyModeling_Guidelines.md`, `Functional_Grammar_Model.md`,
`Fm2_notation.ebnf` (comment); copied M2 formulas in instances as a practice (a copy always
goes stale — WS-9); "Energetic" as bare-key family labels in Ptoe, FireTriangle,
CMY_Subtractive, FourStrokeEngine (WS-9); M2 header decision `m2:time_external` still says
Memory requires integration. History left untouched (changelogs, HandOvers, preprint drafts
v4 / v6 / v7, session READMEs, the tensor-era NakamotoConsensus README).

### GS-10 — `m1:Hysteresis` : `Fm2(Threshold, Memory)` → `Fm2(Threshold, State, Trajectory { properties: [shape: Piecewise] })`

**Status**: DECIDED by Michel (2026-12-09) — executed in M1_CoreConcepts 2.32.0.
`shape: Piecewise` is decided **until further notice** (WS-8 commitment: a revisable
decision, stated as such).
**Trigger**: GS-9 residue — after GS-9, Memory is an encoded, readable Map.

**Attested residue.** The combo justified Memory by "the system retains the state it is
in". A B-H loop or a Schmitt trigger encodes nothing and nothing can be read back: the
history matters only through the present state (Markovian — WS-13 D3).

**Decision.** Threshold (the switch) + State (the present configuration, two stable states
in the dead band) + Trajectory (the loop). Michel's analogy: like `m1:Oscillator`
(`Fm2(Component, Process, Trajectory { properties: [shape: Circular, final: true] })`),
but driven, not autonomous — a hysteresis loops only when its driving input goes back and
forth (two attractors), hence no `final: true`. `Circular` (periodic, constant distance
from a centre) does not fit; `Piecewise` (two branches, two jumps) does, except for the
closure. Considered and not kept: a new `Trajectory.shape` value `Loop` (one value for a
single phenomenon — Ontological Overfitting).

Comment rewritten: Oscillator distinction; hysteresis is not a Memory but the physical
substrate of many (magnetic tape, a latch retaining one bit). Example added (Michel):
shape-memory alloys (NiTi) — transformation temperatures differ on heating and cooling.
Noted, not acted on: a shape-memory alloy retains a shape and restores it (identifiable,
degraded by fatigue) without being a Storage or a Memory — a test case for `m2:Restorable`.

**Scope, 2026-12-17 (Michel, option a; trigger: Tei Brown's review of 2026-12-17).**
`m1:Hysteresis` covers bistable switching between two thresholds — the Schmitt trigger is the
reference case. Continuous hysteresis (a smooth loop, no sharp switching value) and nested
minor loops are out of scope for now. Their return-point memory (Preisach model: the system
recalls past extrema of its input) does not fit the Markovian reading of `m2:State` above,
and would reopen the link with `m2:Memory` settled in GS-9: an **open candidate for a
distinct concept**, to be examined against concrete cases (B-H loop with minor loops,
shape-memory alloys). Considered and not kept: option b, widening Hysteresis to cover them.
`shape: Piecewise` stays provisional. Executed in M1_CoreConcepts 2.41.1 (comment, B-H example
qualified as the square-loop approximation; formula unchanged).

Examples revised the same day (Michel): unemployment hysteresis (path dependence) and
shape-memory alloys (a transformation range with minor loops) removed as out of scope;
market entry and exit under sunk costs (Dixit 1989) and bistable apparent motion (Hock,
Kelso & Schöner 1993) added — both two-threshold switches.

**M2 candidate filter, 2026-12-17 (question: move Hysteresis back to M2, now that the `**`
marks exist?).** Test 1 (decomposability): GS-10's `Fm2(Threshold, State, Trajectory)` is a
clean decomposition with an emergent property (the dead band and its bistability) → stays in
**M1** (Michel). A primitive formula such as `A × A**_> × It × D**_< × D**_> | L**_<>` was
considered; it would also have needed the governance base (at least 3 M2 texts per marked
token; none is used in M2 yet). **Open lead**: the `**` marks as a possible successor of the
provisional `shape: Piecewise` — through the arguments' M2 formulas or an extension of the
Fm2 notation (a property value cannot carry a marked token today).

Formula parsed by `fm2_notation.py`; collision check (M1_Core: Cascade, Oscillator,
ButterflyEffect are the only other combos using Trajectory): none. Gate: PASS, no count
moved. Reasoner (Java 25, VM): M1_CoreConcepts PASSED.

---

## 6. Flagged findings (not decisions — inputs to the review)

**F1 — `T`'s definition invites a compositional misreading.**
`skos:definition` says `T` *"emerges from the fusion of Territory time (as
flow/evolution: F, D) and Map time"*, while `rdfs:comment` two lines below says
*"T is irreducible — not derivable from F, D, or Im"*. The first wording caused an
actual misreading during this very audit (Claude argued `It × D | T` double-counted
`D`; Michel corrected it). The other Gs primitives use an "interface" phrasing that
does not invite this. **Wording to harden in M3.**

**F2 — `_0` carries two readings in the corpus.**
Its `rdfs:comment` gives the general one — *"the optimal central state in a triadic
balance: neither excess (`_<`) nor deficit (`_>`)"* — which supports "structure at
equilibrium". Its `m3:semantics` gives a narrower one — *"Territory excess and
Territory deficit fuse into Map-Territory correspondence […] optimal Territory/Map
calibration"* — which is about model/reality fit. This ambivalence produced a
disagreement during the audit. **To harmonise in M3.**

**F3 — `Gradient` is malformed.**
Formula: `F × T  or  I × T`. Two defects: (a) prose inside a formula (the `or`);
(b) `×` (Territory operator) applied to `T`, a Gs primitive — a violation of the
operator reservation rule (`×` = Gt, `+` = Gm, `|` = Gs). This is the *only*
occurrence of `T` in the corpus, and it is wrong. Consequence: GS-1 would be the
first correct use of the primitive.

**F4 — `Symmetry`'s `sphinxView` is non-discriminating.**
`formulaPrimary = "O + V"`, marked *"PROPOSITION (validation in progress)"*. `O` =
*"the phenomenon can be detected and measured"*, `V` = *"model predictions can be
tested against Territory observations"* — true of nearly every M2 concept. The
PROPOSITION marking was lucid; do not grave as-is.

**F5 — `m2:eagleView.formula` is a fossil duplicate.** *(separate decision, pending)*
66 atoms carry it; **38 are identical** to the canonical formula and **28 have
diverged**, always with the canonical being the up-to-date one (e.g. `Layer`: canon
`St × It × A | R` vs eagle `S × I × A × R`; `Code`: canon `It × Ss` vs eagle
`I × S`). **0 atoms** carry an `eagleView.formula` without a canonical formula — it
holds no information of its own. This is structurally the same anti-pattern as the
retired D8 triad in M1 (`…FormulaExpanded/TeX/RawText`): one claim stored twice, one
copy drifting. Note the interaction: **migrating the 43 SC-2 formulas without
resolving this will widen the divergence from 28 to ~50.** Decision required —
synchronise (treats the symptom) or delete (extinguishes the debt).

**F6 — `sphinxView` coverage is thin overall.** Only 7 atoms carry one, and several
use ASFID letters with the `+` operator (e.g. `Behavior: S + D + F`), which is
inconsistent with the REVOI-based Map notation. Needs its own pass.

**F7 — L's label contradicts its own definition *(M3 wording — open)*.**

"Localizability" evokes place; M3 itself rejected the spatial reading. Probable root
cause of the misallocation. A tropism-family label ("Tropicity", "tropic orientation")
would match the definition — **not "Tropism"**, already an M2 concept (cross-layer
homonym, cf. WS-13 rule H). M3 change: Michel only.

**F8 — `Ss` label/comment drift *(M3 wording — open)*.**

Label **"Symbol — Stereopsic (Ss)"**, but the comment frames it as answering *"What is
the sign for?"* (Peirce / Saussure sign theory). The wording led to a misreading during
the 2026-10-10 session. Harden like F1.

**F9 — Ss used as a Territory factor (`×`) in four formulas.** *(found 2026-12-01)*
Same operator-reservation violation as F3, on the semiotic family: `Code = It × Ss`,
`Relation = St × Ss`, `Signature = It × Ss | V`, `Language = Ss × F | K`. `Ss` is a Gs
primitive: it belongs after `|`. Natural next front after GS-7 (same family).

**F10 — `m2:perspective` has no definition, and does not follow the formulas.** *(found 2026-12-01)*
No definition of the attribute or of its values (`territory`, `map`, `dual`, `hybrid`) at
HEAD. Five concepts marked `map` carry a pure Territory formula (`Invariant = St × A`,
`Path`, `Trade-off`, `Mediator`, `Relation`), so "a Map segment implies `dual`" is not an
attested rule. Related open question: `docs/CoreHypotheses/TerritoryMap_Dichotomy.md` §9 #5
(a Map of a Map is a Territory for a meta-observer). Michel's criterion stated for GS-7 —
the perspective says on which side the concept *is*, not where its raw material comes
from — is a first candidate for the definition.
**Update 2026-12-01**: `m2:perspective` was a phantom predicate (G8, 82 uses) — Michel: *it
must be defined / declared*. Declared in M2 16.49.0 (`owl:AnnotationProperty`) with Michel's
criterion as definition. Still open: the `hybrid` / `dual` distinction, and the five `map`
concepts with a pure Territory formula (to re-read with the criterion, not to change
mechanically).

---

## 7. Method & discipline

Applied throughout the audit, and binding on the rest of the worksite:

1. **Anti-overfitting razor.** An addition is legitimate only if it reduces an
   **attested** residue. Both GS-1 and GS-2 point at a documented defect
   (tautology with `It`; near-duplication with `Invariant`). "The formula looks too
   basic" is a *trigger for investigation*, never a justification on its own.
2. **No formula improvisation.** Claude supplies measurements, collision checks,
   corpus evidence and objections. The formula itself is Michel's — semantic
   architecture is the human's role (`tscg-ontology-diagnosis-pipeline`).
3. **Systematic collision check** before any proposal, over M2 + M1_CoreConcepts +
   all M1 extensions, with commutative normalisation (R3).
4. **Formula and definition must agree.** Every formula revision in this worksite
   carries a `rdfs:comment` rewrite. A formula that outruns its definition is new
   technical debt.
5. **Minimality.** A "too basic" formula is not automatically wrong — some concepts
   are legitimately primitive-adjacent. Requiring every atom to be hybrid would be
   OntologicalOverfitting in reverse.

---

## 8. Next candidates

Not yet examined; listed so the worksite has a work front rather than a wish.

- The **invariance cluster**: `Topology` (`St | L`), `Stase` (`St × A`),
  `Invariant` (`St × A`) — GS-2 settled Symmetry vs Invariant, but Stase and
  Invariant still share a formula.
- The **79 formulas with no Gs component** — systematic pass, concept by concept.
- `Gradient` (F3) — repair required regardless of the Gs question.
- The `sphinxView` layer as a whole (F6).
- **Scope extended to the M1_Core combos** (Michel, 2026-10-11): review the `Fm2` /
  `Fm1m2` combos of `M1_CoreConcepts` as well — which Gs-carrying parents they combine,
  and whether a combo with no M1 domain is written `Fm2` (rule: "a combo formula with no
  M1 domain is an Fm2"; first application: `Propagation`, `CascadeAmplification`).
  Related debt found the same day: the `parentGenericConcepts` entries COPY their
  parents' formulas, and the copies have drifted (bare S / I, e.g. `m2:Step` copied as
  `S × I × D`) — the same anti-pattern as F5 (`eagleView.formula`).
- **The L work front** (2026-10-10):
  - **Spatial usages**: `Topology`, `Space` (`St | L`), `Node`, `Capacity` (`St × It | L`) —
    for each, L justified in the M3 sense, or removed. Per R4 the `Node`/`Capacity`
    collision is not a defect in itself; examine it only as a signal.
  - **Absences**: `Regulation`, `Alignment` — add L only where constitutive (§7.1).
  - **`Bifurcation`**: L carrier, or consumer of `Convergence`?
  - **Allocation rule for L** to write into the M2 README once the cluster is settled.

- **Open front opened 2026-12-01 (CognitiveBiases trigger) — step by step, Michel:**
  - `m2:Memory` = `∫(D−F)dτ` — **outside the grammar** (neither `∫` nor `−` belongs to a
    monoid); copied verbatim into 3 instances (ButterflyMetamorphosis, ExposureTriangle,
    CellSignalingModes — F5-like debt). Michel's readings so far: Memory is a system, not a
    function (write / read are functions — `m2:Coding` Encoding / Decoding); Memory is the
    **output or input of a Transducer** (the MIDI file between two transductions), not a
    subclass of it. **DECIDED and EXECUTED 2026-12-09: see GS-9**
    (`It × St | R + Im | Ss | T`, ⊂ Representation, contract `m2:Restorable`). Relation
    Memory → Transducer input still has no declared property (`m2:generates` covers the
    write side).
  - `m2:Processor` — Michel: D (intra-system: change of state variables) and F (inter-system:
    transfer between systems) are both needed, coupled (input F → D → output F). `| T` under
    discussion (grain of processing), not decided.
  - `m2:Transducer` — Michel: "a Processor is temporal too", so Transducer receives D (rule A
    with Processor satisfied; resolves the WS-13 L3 item "Transducer ± D"). Its core then
    equals Processor's: a distinguishing factor X ("change of form preserving a Pattern, with
    possible loss of Signature") is pending. Not executed.

---

## 9. Changelog

| Version | Date | Changes |
|---|---|---|
| **1.10.0** | 2026-12-17 | GS-10 scope (Michel, option a, after Tei Brown's review): Hysteresis = bistable two-threshold switching; continuous and minor-loop hysteresis (return-point memory) out of scope, open candidate for a distinct concept; `Piecewise` provisional; examples revised; M2 candidate filter: stays in M1, `**` marks noted as a lead for `Piecewise` (M1_CoreConcepts 2.41.1). |
| 1.9.0 | 2026-12-09 | GS-9 lot 3: instances aligned with GS-9 / GS-10 (ExposureTriangle, Thermostat, ButterflyMetamorphosis, CellSignalingModes, M1_Education; Thermostat and WellsFargo docs); residues still open listed in GS-9. |
| **1.8.0** | 2026-12-09 | GS-10 `m1:Hysteresis = Fm2(Threshold, State, Trajectory { properties: [shape: Piecewise] })` DECIDED and executed (M1_CoreConcepts 2.32.0); `shape: Piecewise` until further notice; driven loop vs `m1:Oscillator`; example shape-memory alloys. |
| **1.7.0** | 2026-12-09 | GS-9 `Memory = It × St \| R + Im \| Ss \| T` DECIDED and executed (M2 16.52.0, M1_CoreConcepts 2.31.0): Memory ⊂ Representation, perspective map; new contract `m2:Restorable` (Storage, Memory); `m2:Stateful` rewritten per WS-13 D3; family Energetic → Thermodynamic; `m1:Inertia = Fm2(Storage, Entropy)`; Entropy generativeChain fixed. Trigger: poclet CognitiveBiases; evidence PietStep. |
| **1.6.0** | 2026-12-05 | GS-8 `Workflow = St × D × F \| R + V` DECIDED and executed (M2 16.50.0): Behavior / Workflow collision resolved; R4 count 10 groups / 32 concepts. `OntologyModeling_Guidelines.md` Guideline 4 reversed to "Identical Formulas Are Debt" (1.6.0). Trigger: Case Study WellsFargo (Tei Brown's review). |
| **1.5.0** | 2026-12-01 | GS-7 `Representation = It × St \| R \| Ss` DECIDED and executed (M2 16.48.0). F9 (Ss in `×` segments: Code, Relation, Signature, Language). F10 (`m2:perspective` undefined). Open front Memory / Processor / Transducer recorded (§8), nothing decided there. Trigger: candidate poclet CognitiveBiases. |
| **1.4.0** | 2026-11-28 | GS-6 `Threshold = A × It × D \| L` DECIDED and executed (M2 16.47.0). |
| **1.3.0** | 2026-11-28 | R4 REVISED (Michel): identical formulas are debt — 13 collision groups measured at HEAD `4ace790`, 12 after GS-5. GS-5 `Observer = It × A \| O + Im \| K` DECIDED and executed (M2 16.46.0). Trigger: Case Study WellsFargo. |
| **1.2.0** | 2026-10-11 | Scope extended to the M1_Core combos (Fm2 / Fm1m2), Michel. Rule: a combo with no M1 domain is an Fm2 (Propagation, CascadeAmplification fixed). Drifted formula copies in `parentGenericConcepts` noted. |
| **1.1.0** | 2026-10-11 | L cluster opened (trigger: Digital-Logic-Sim / Component, session 2026-10-10). GS-3 `Convergence = A × F × D \| L` DECIDED; GS-4 principle "L = sense, Tropism = consumer" DECIDED (formula pending). Findings F7 (L label) and F8 (Ss label/comment). Next candidates: spatial usages of L, absences, Bifurcation, allocation rule. Gauge adopted without target (Michel, 2026-10-10): share of M2 formulas using a nominal Gs primitive. Merged from `WS-5/Next_Conversation_2026-10-11/WS-3_Addendum_GS-3_GS-4_L-Cluster.md`. |
| **1.0.0** | 2026-07-18 | Worksite opened. Baseline measured on M2 v16.17.0 (97 canonical formulas, 18 using Gs). Scope boundary with SC-2 fixed. Attested rules R1–R5 recorded. Decisions GS-1 (`State = It × D \| T`) and GS-2 (`Symmetry = St \| _0`) recorded with justification and collision checks. Findings F1–F6 flagged. |

---

## 10. Status summary

| Item | State |
|---|---|
| GS-1 `State` | DECIDED — execution pending |
| GS-2 `Symmetry` | DECIDED — execution pending |
| F5 `eagleView.formula` | **DECISION REQUIRED** (blocks/interacts with SC-2) |
| F1, F2 | M3 wording repairs — open |
| F3 `Gradient` | Repair — open |
| F4, F6 `sphinxView` | Open |
| Remaining 79 formulas | Not started |
| GS-3 `Convergence` | DECIDED — execution pending (poles question open) |
| GS-4 `Tropism` | PRINCIPLE DECIDED — formula pending |
| F7 L label, F8 Ss wording | M3 wording repairs — open |
| L work front (§8) | Open |
| M1_Core combos (Fm2 / Fm1m2) review | Open — added 2026-10-11 |
| Gauge: share of formulas using a nominal Gs primitive | ADOPTED, no target (2026-10-10) — measurement to wire |
| GS-5 `Observer` | DECIDED and EXECUTED (2026-11-28, M2 16.46.0) |
| GS-6 `Threshold` | DECIDED and EXECUTED (2026-11-28, M2 16.47.0) |
| GS-7 `Representation` | DECIDED and EXECUTED (2026-12-01, M2 16.48.0) |
| GS-8 `Workflow` | DECIDED and EXECUTED (2026-12-05, M2 16.50.0) |
| F9 Ss in `×` segments | Open |
| F10 `m2:perspective` | DECLARED (M2 16.49.0); hybrid/dual and the five `map` cases open |
| GS-9 `Memory` | DECIDED and EXECUTED (2026-12-09, M2 16.52.0); instances aligned (lot 3) — live-doc examples still open (GS-9) |
| GS-10 `Hysteresis` | DECIDED and EXECUTED (2026-12-09, M1_Core 2.32.0) — `shape: Piecewise` until further notice |
| Processor / Transducer | In discussion (§8) |
| R4 revised: formula collisions are debt | 10 groups open (2026-12-05, after GS-7 and GS-8) — one group at a time, Michel decides each formula |

**Authority reminder**: the only authority is `git show HEAD:<file>`. All figures
in this document were measured on files supplied during the 2026-07-18 session and
must be re-verified against HEAD before execution.
