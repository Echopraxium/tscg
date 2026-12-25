# TSCG — Research thread: an axiomatics for M3 (entailment `⊢`, implication `⊸`, toward a language)

**Date**: 2026-12-20 · **Author**: Echopraxium with the collaboration of Claude AI
**Base**: HEAD `b009614` (read 2026-12-20). Every HEAD fact below was read in the files named; anything
else is marked **[hypothesis]**.
**Status**: research note — **no ontology file is changed by it**. Decisions taken on the way are recorded in
`claude/TSCG_Gs3_Item_EmptyStereopsis_2026-12-20.md` (ontology items) and
`claude/TSCG_M2_FormulaParser_Inventory_2026-12-17.md` (parser). Candidate home in the repo, if Michel wants it:
a crate in `_03_SerendipCrates/`.

---

## 0. Reframing — Gc already exists (added 2026-12-20 14:10, read first)

This thread was conducted **without reading** `claude/TSCG_Gc_DryRun_2026-12-16.md` and HandOver 2026-12-16
evening §4.4 (Claude's omission). Gc (Causality / Odin's Sacrifice, candidate 4th monoid, priority: cybernetics)
is the object-level arrow this note was looking for, built the TSCG way (an alphabet + a monoid):
`->` causality, associative, **non-commutative**, terms = whole formulas of Gt / Gm / Gs; `_%` neutral (direct
wire), `_@` absorbent (sink); `_!` end of chain; `_?` variable; axiom « the cause is not after the effect »
(first law between two operators; order derived); input / output carried by `F**_$` / `F**_^`; Gc's own
domain = **loops** and **causal chains**; loop sign independent of A's polarity.

Already found in the dry run, re-found here independently (convergence, not novelty): the 4th reading of the poles
(passage / return: Coding, Fusion, Composition — §11b result 3); `_{}` is a primitive constant (§4); the Gradient
`× T` debt; « trop de jeu » of the atoms.

**Consequences for this note**
- Read `⊸` below as a **logical analysis of Gc's `->`**, not as a proposal for a second arrow (Michel: no labelled
  or duplicate arrows).
- **Q-A1 is largely answered by Gc**: « X ⊢ Y » as *transformation* ≈ `X -> Y` as causation, but internalised as a
  monoid operator rather than a meta-level judgment.
- **The precise difference** between a free monoid `->` and `⊸` / cut: concatenating two chains
  `(a -> b)` and `(c -> d)` always succeeds and *asserts* a new link `b -> c`; **plugging** (cut) instead requires the
  output of one to match the input of the other and identifies them. Matching is a *partial* operation
  (category-like — an apparatus TSCG already removed once). The « branchement » test (§11b, last paragraph) is
  therefore a test **of Gc**: does cybernetics need plugging with matching (sensor output = regulator input), or is
  asserting links enough?
- **Cybernetics test bed**: facet `m3:ScaleModelRole` (Sensor / Regulator / Actuator) = the typed steps of a closed
  Gc loop: `Sensor -> Regulator -> Actuator -> system -> Sensor`. Maquettes carrying this facet are natural
  candidates for the Gc governance count and for the branchement test.
- Fm2 stays outside `->` (cause ≠ emergence), as §8 says for `⊸`.

## 0 bis. Decision — plugging with matching (Michel, 2026-12-20 14:13)

Two chains are joined **with correspondence**: the output of one must match the input of the other.

Consequences **[to confirm one by one]**:
1. **Gc is no longer a monoid in the strict sense.** Composition becomes *partial* (defined only when ends
   match): algebraically a **category** (free category of paths on a graph), not a free monoid. The rule « one
   grammar = one monoidal product » would need a stated exception, or Gc another status. Note: the category
   apparatus removed in preprint v7 lot F targeted Fm2 / Φ / Ψ mislabelled as morphisms (emergence does not
   compose); causal plugging does compose — a different, legitimate use.
2. **Constants per port type**: the neutral `_%` (direct wire) becomes an identity *for each* port type; the
   absorbent `_@` (sink) likewise per pair of ends.
3. **Loop closure becomes checkable** (dry-run open point (a)): a loop is well-formed iff its last output matches
   its first input. A check that can fail — the criterion of §11b.
4. **Logic**: matching composition is the **cut** rule. Q-A1 answered: `⊢` = transformation, with cut.
5. **Candidate matching rule**: complementary F marks (output mark of one step ↔ input mark of the next), as the
   HEAD contract `m2:Pluggable` says (« each side bringing its half of the junction »).

**Open — Q-B1, the granularity of a port type** (what must match):
(a) F direction only (weak: any output plugs into any input);
(b) F with the Gt factors that travel with it (`It × F` information flow vs `F` matter / energy);
(c) the M2 concept carried (Signal, Resource…).

→ Michel chose (c) (14:15), then **noticed the layer inversion** himself (14:17): an M3 matching rule naming M2
concepts is a D6 ERROR (`validator/checks/doc.py`: a lower-layer term used as key or IRI value; prose mentions do
not count). His proposal: **match on contracts / facets, defined in M3**.

Checked at HEAD (`b009614`):
- **Facets** are already M3 (`m3:Facet`, `m3:ScaleModelRole` = Sensor / Regulator / Actuator) → usable, no D6.
  No M0 part carries a `scaleModelRole` value yet.
- **Contracts** are M2 (9 subclasses of `m2:ConceptContract`, properties `m2:contractCapabilities`,
  `m2:hasExample`). Their nodes hold **no IRI reference to a lower layer** (prose only) → movable to M3 without
  D6; implementers would subclass upward (allowed). Coverage is thin: 18 implementers in all (Observable 5,
  Triggerable 3, Composable 3, Stateful 2, Restorable 2, Boundable 2, Pluggable 1, Agentive 0, Saturable 0).
- **(c) fails on the Thermostat poclet**: its two information wires, `TemperatureSignal` (sensor → thermostat)
  and `CommandSignal` (thermostat → heater), are **both typed `m2:Signal`** — concept matching could not tell a
  measurement from a command; plugging the temperature into the heater would pass.

Proposal (to decide — Q-B2): **two levels**
- **contracts = port types** (local compatibility at each junction: what a block *requires* at its input, what
  it *provides* at its output — e.g. a sensor requires an Observable, a switched heater is Triggerable);
- **facets = shape of the loop** (global order of roles: Sensor → Regulator → Actuator → system → Sensor), which
  is what separates measurement from command in the Thermostat. Facets are « conferred by the maquette »: a Signal
  is a measurement *in this loop*, which is the right status for a port.
Cost: an M3 lot moving the contracts (and their two properties), and contracts with no implementer today.

→ **Decided (Michel, 2026-12-20 14:19)**: two levels kept; facets and contracts are « more abstract », which
justifies contracts moving to M3 (facets already there).
**Abstraction test proposed for the move** (one contract at a time, Michel decides): a contract belongs in M3 if
its definition can be **rewritten with M3 vocabulary only** (ASFID, REVOI, Gs, `**`, Gc). At HEAD several
definitions lean on lower concepts in prose (Triggerable: `m1:Trigger`, `m2:Threshold`; Observable:
`m2:Observer`; Composable: `m2:Composition`, `m2:System`, `m2:Network`) — not a D6 error, but a dependency of
meaning. A contract that cannot be said without M2 stays in M2 (and cannot type a port). Candidate rewrites to
test, e.g. Observable ≈ « admits a projection Φ », Triggerable ≈ « changes when crossing a threshold (`A**_$`) ».
Lot type: Scenario 2 (architectural, M3), full pipeline; after the parser and Gs-3.

**Guard against « protoconcepts » (Michel's word, 14:24)**: what moves to M3 must be able to **lose its name
without losing its meaning** (its definition in the alphabet suffices); what needs its name is a concept and stays
in M2. Warning: `m3:ScaleModelRole` values already shadow M2 concepts (Sensor ~ `m2:Observer`, Regulator ~
`m2:Regulation`; Actuator has no M2 counterpart) — saved only if reducible to a port **signature**. `m3:Audience`
is artefact metadata, neither grammar nor concept. Forms of characterisation: concept = formula (what it is);
contract = **condition** on formulas / ports (what it must satisfy); facet = **signature** (input → output),
conferred by the maquette.

**Test of Michel's hypothesis « contracts = allowed combinations between subsets of the monoids » (14:26)** —
for each contract, the generators common to all its implementers' formulas (necessary core), and how many
non-implementers also contain that core (HEAD `b009614`; polar arrays: first pole; Gradient: first alternative):

| Contract | Impl. with formula | Common core | Non-implementers with the core |
|---|---|---|---|
| Triggerable | 3 (Transformation, Process, Event) | D, T | 10 / 70 |
| Composable | 3 (Node, Component, Step) | It, L, St | 8 / 70 |
| Restorable | 2 (Memory, Storage) | St, T | 9 / 71 |
| Stateful | 2 (Homeostasis, State) | St | 43 / 71 — too wide |
| Boundable | 2 (Channel, Cluster) | Ss | 10 / 71 — weak |
| Observable | 5 | **∅** | — fails |
| Pluggable | 1 (Network) | — | no evidence (n = 1) |
| Saturable, Agentive | 0 | — | no evidence |

Reading: the hypothesis **holds for some contracts** (Triggerable « changes in time », Composable « located,
distinguishable structure », Restorable « structure that lasts ») and **fails for Observable** (no common core: it
is about an arrow — « admits Φ » — not about content). Two kinds of contracts appear: **combination contracts**
(content: subsets of the alphabets — linguistically, selectional restrictions) and **arrow contracts** (what can be
done with it: Observable, Pluggable — valency / ports). Caveats: tiny samples; implementer declarations may be
incomplete (the non-implementers with the core may be undeclared implementers — to check); this tests a
*necessary* core, not the *allowed* combinations themselves.
**Provisional by construction (Michel, 14:28)**: no M2 formula uses `**` yet, and Gc is neither validated nor used
in M2. The test sees only the bare alphabets; arrow contracts (Observable, Pluggable) cannot show up before Gc,
and marks may give Stateful / Boundable the core they lack (e.g. `T**`, `St**`, `L**_=`). **Re-run this test after
the « Formulas » step (`**` in M2) and after Gc is used in M2** — not before; no contract decision on the present
numbers.

---

## 1. Starting question

Can a programming language be built on M3, and is it worth it? Three readings were separated:

| Reading | What M3 would be | Verdict |
|---|---|---|
| 1. Instruction set | opcode categories (TriskeleToolchain, Base16 nibble) | exists; the M3 link is mnemonic, not a constraint |
| 2. Type system of a modeling language | well-formedness of models (program = M0 model) | directly useful for novices |
| 3. Logic of an executable language (Curry–Howard) | the deductive core | **chosen by Michel** — research |

## 2. What M3 is today (HEAD)

- Alphabet Σ: 16 generators 𝕋₀ + constants 𝕂 (`M3_GrammarFoundation` README: 21 symbols).
- Three monoids, declared in `operator_grammar_types`:

| Operator | Domain | Codomain | Kind |
|---|---|---|---|
| `×` | Gt × Gt | Gt | intra-grammar, closed |
| `+` | Gm × Gm | Gm | intra-grammar, closed |
| `\|` | (Gt ∪ Gm ∪ Gs)² | Gs | inter-grammar, open; commutative (axiom `stereopsis_commutativity`) |

- `**`: partial external law (marks table), binds tightest; precedence `** > × > + > |`.
- Axioms are **equations only** (associativity, commutativity, neutrals, `_*` pseudo-absorbent, `no_metric`).
- Cited formalism: commutative Lambek calculus — but **no residual, no implication, no entailment**
  (0 occurrences of `residu*` / `implication` in GF).
- Free monoids, no idempotence (`|` explicitly not idempotent) → **resource-sensitive**: compatible with linear
  logic, not with intuitionistic logic.
- Arrows exist only **above** formulas: signatures `Fm2 : GenericConcept²⁺ → GenericConceptCombo`,
  `Fm1m2 : Domain⁺, GenericConcept⁺ → DomainConceptCombo`, couplings `Φ : Gt → Gm`, `Ψ : Gm → Gt`
  (Ψ is not the inverse of Φ). `Fm2`/`Fm1m2` « do not compose » (emergence; SC-1).

## 3. Where M3 stands as an axiomatic system

| Floor | M3 at HEAD |
|---|---|
| 1. Alphabet | ✅ Σ |
| 2. Formation rules | ⚠️ written (precedence, typing, marks table) but not executable → the **M2 formula parser** (brought forward, Michel 2026-12-20) |
| 3. Axioms | ✅ equational |
| 4. Inference rules | ⚠️ implicit: those of equational logic, not declared (corrected 2026-12-23, §13); no `⊢` / `⊸` |

M3 is an **equational theory**. Floor 4 would make it a **logic**: theorems, consistency, decidability,
models. The parser is the precondition (floor 2 executable).

## 4. Decisions taken in this thread (Michel, 2026-12-20)

- `_{}` is a primitive neutral of `|` with **no reading in other constants** (`_1 | _0` is an ordinary fusion).
- `|` is commutative; the README « asymmetric left/right » is stale.
- **Typing of `|` = (b) restriction**: `x | _{} = x` for x ∈ Gs only; fusing a Gt / Gm expression with `_{}` is a
  **framing** ι(x) into Gs, ι(x) ≠ x (« to look with one eye is already something other than the thing »).
- `×` takes Gt only, `+` Gm only, `|` takes any (re-confirmed; already settled 2026-12-18 as parser code MF002).
- Five M2 rewrites approved (Code, Language, Gradient, Signature, FeedbackLoop) → « Formulas » step.
- Parser brought forward, before the rest of Gs-3.

## 5. The core missing piece: entailment `⊢`

`⊸` is not freely addable: it is **defined** by adjunction with `⊢`:

```
C × A ⊢ B   ⟺   C ⊢ A ⊸ B
```

So the first decision is the meaning of `X ⊢ Y` in TSCG. **[open — Q-A1]**
- *inclusion* (« X contains Y »): gives weakening, leaves linearity — little interest;
- **transformation** (« X can become Y »): free commutative monoid + rewriting = Petri nets
  (Meseguer & Montanari, *Petri nets are monoids*, 1990); its logic is linear logic; its execution model the
  chemical abstract machine (Berry & Boudol 1992; Gamma, Banâtre & Le Métayer) — a program runs by rewriting
  multisets. Links with the Alchemy game project. Code and Gradient (§7) point to this reading.

Because `|` is commutative there is **one** residual `⊸` (non-commutative Lambek has two, `/` and `\`).

## 6. `⊸` is an operator of another nature

| | `×`, `+`, `\|` | `⊸` |
|---|---|---|
| builds | a system (a combination) | a transformation between systems |
| laws | associative, commutative, neutral | none of these |
| origin | posed by equations (algebra) | defined from `⊢` (logic) |

Candidate types **[hypothesis]**: `Gt ⊸ Gt` dynamics · `Gm ⊸ Gm` inference / model revision ·
`Gt ⊸ Gm` Φ internalised (instrument) · `Gm ⊸ Gt` Ψ internalised (effector) ·
`Ψ ∘ Φ : Gt ⊸ Gt` a regulation loop, `≠ id` (Korzybski becomes a property of the type).
Open: under (b), whether `Gt ⊸ Gm` needs explicit framing ι on both sides.

## 7. Evidence that an arrow is missing (HEAD)

1. **Ill-typed M2 formulas** (parser inventory MF002 + MF001): `Code` `It × Ss`, `Language` `Ss × F | K`,
   `Signature` `It × Ss | V`, `Gradient` `F × T or It × T`. The comments of **Code** (« rules for systematic
   *transformation* between domains ») and **Gradient** (« variation *creating driving force* for flows ») describe
   an action, not a state: `×` was used to say « acts on ». **[hypothesis]** Code ≈ `Gt ⊸ Gs`, Gradient ≈ an
   `F ⊸ F` dynamic indexed by `T`; the approved rewrite `It | Ss` lists ingredients, not the action.
2. **FeedbackLoop** `Process × Alignment × Homeostasis`: `×` used for the comma that the language lacks (§8).
3. **Facet `m3:ScaleModelRole`** (M3_GenesisGrammar) = Sensor / Regulator / Actuator — exactly
   `Gt ⊸ Gm` / `Gm ⊸ Gm` / `Gm ⊸ Gt`, composed into the loop the maquette reproduces. Typed arrows already modelled
   as a facet.
4. WS-15 decision record already states « Curry-Howard: Poclet = proof term ».

Governance: 𝕋₀'s governed extension (filter + ≥ 3 M0 poclets) targets **generators**; whether it also governs an
operator / a judgment is **[open — Q-A2]**. The ScaleModelRole maquettes are natural candidates for the ≥ 3 poclets.

## 8. Fm2 / Fm1m2 in the axiomatics

- **Fm2 = a posed, non-derivable sequent** (a non-logical axiom):
  `Process, Alignment, Homeostasis ⊢ FeedbackLoop`. Emergence = « posed, not proved »; nothing inside is
  computed; the result is usable afterwards.
- **The sequent comma** is the combination of the signature `Fm2(a, b, c)` — neither `×`, `+` nor `|`. Its absence
  explains the FeedbackLoop notation defect.
- **Fm1m2 = a turnstile indexed by the domain**, `Γ ⊢_D C`: a **domain is a theory** extending the generic one.
- **Danger — currying**: `Γ, A ⊢ C ⟺ Γ ⊢ A ⊸ C` would create intermediate stages of an emergence
  (« Process and Alignment, waiting for Homeostasis »), which the doctrine denies. Two guards **[open — Q-A3]**:
  (i) no currying on Fm2 axioms (insecable blocks); (ii) `⊸` reserved to transformations (Code, Gradient, Φ, Ψ),
  Fm2 outside its scope.

## 9. Facets and contracts

- **Facet** (HEAD: « conferred by the maquette, not by the concept », Map-perspective role): not an axiom of the
  theory but a **typing judgment inside a given proof** (M0). The thermometer is `Gt ⊸ Gm` *in this maquette*.
- **ConceptContract** (HEAD: capability, OOP-interface analogue, « Implies » lists in prose): a **schema of
  axioms** a concept must satisfy **[hypothesis]**:
  Restorable ≈ store / restore with `Ψ ∘ Φ ≠ id` (lossy restitution) · Pluggable ≈ **cut** (port of type A plugged
  into its dual; Girard's proof nets read as circuits) · Saturable ≈ bounded linear logic (Girard, Scedrov,
  Scott 1992) · Composable ≈ comma / product. Formalising means rewriting each « Implies » as sequents, contract by
  contract.

## 10. Emerging picture [hypothesis]

| Layer | In the axiomatics |
|---|---|
| M3 | the logic: `⊢`, comma, `⊸`, rules (identity, cut, ⊸-intro / elim) |
| M2 | the base theory: Fm2 as posed axioms, contracts as axiom schemas |
| M1 domains | theory extensions (`⊢_D`) |
| M0 | proofs: maquettes, facets as typing judgments |

What stays outside on purpose: **emergence** (naming, Fm2), consistent with the doctrine « the machine checks the
grammar, the human brings the emergence ».

## 11. Open questions (one at a time)

- **Q-A1** Meaning of `⊢`: transformation (proposal) or justification?
- **Q-A2** Does the governed-extension rule cover a new operator / judgment? Which ≥ 3 poclets?
- **Q-A3** Currying guard: (i) or (ii)?
- **Q-A4** Copy modality: information copies, matter / energy do not — a `!`-like modality for `It` / `Im`?
  (`**` cannot play it: its domain excludes It.)
- **Q-A5** Nature of `|` in the logic: multiplicative (tensor-like) or additive? Its pseudo-absorbent `_*` recalls
  the additive constant 0 of linear logic.
- **Q-A6** Models to check the rules against: Petri nets / multiset rewriting (proposal).

## 11b. Test « nouns vs verbs » (valency) — run 2026-12-20, HEAD `b009614`

**Why**: to tell « digging up » from « importing ». An arrow is earned only if the corpus already separates
transitive concepts and if that separation explains something. Classification by Claude, **to be validated by
Michel** (semantic judge).

**Criteria fixed before classifying** (valency of the defining predicate of `rdfs:comment`, Tesnière):
- **N** — avalent: an entity, structure, configuration, property, measure, place, frame.
- **I** — intransitive activity: the system changes / moves / regulates **itself**; no distinct object.
- **T** — transitive: the definition applies a change to a **distinct object** or maps an input to an output
  (« transforms X », « between domains », « X-ing of Y », « channels a flow toward », « enabling Y »).
- `?` = borderline.

**Population**: the 74 M2 nodes carrying `m2:hasStructuralGrammarFormula` (10 of them polar arrays).

| Class | Concepts |
|---|---|
| **T** (16) | Regulation, Code, Coding, Observer, Gradient, Fusion, Activation, Convergence, Storage, Mediator, Composition, Amplification, Modelisation, Dissipation, Processor, Transducer |
| **T?** (4) | Representation (« mapping between domains » / « information-bearing structure »), Channel (conduit), Trade-off (exchange), Memory (lossy encoding that allows restoring) |
| **I** (9) | Homeostasis, Adaptation, Transformation (« change in system state »), Process, Self-Organization, FeedbackLoop, Resilience, Tropism, Alignment |
| **N?** (3) | Interoperability (capacity), Environment (« exerts a pressure on » a system — agent), Signal (carrier) |
| **N** (42) | Resource, Interface, Constraint, Scope, Hierarchy, Symmetry, Modularity, Segmentation (« the partition itself, not the act »), Language, Pattern, Trajectory, Event, Threshold, System, State, Invariant, Signature, Synergy, Node, Relation, Path, Cluster, Component, Space, Balance, Polarity, Imbrication, Identity, Behavior, Workflow, ValueSpace, Entropy, Stase, Coherence, TriadicBalance, Layer, Context, Network, Role, Link, Graph, Step |

**Results**
1. **Verbs exist**: T = 16–20 / 74 (22–27 %), I = 9. M2 is not a vocabulary of nouns only.
2. **Prediction « ill-typed formulas are verbs » — NOT supported.** Of the 5 defective formulas: Code T,
   Gradient T, Language N, Signature N, FeedbackLoop I → 2/5, near the base rate. **3 of the 4 typing errors
   involve `Ss`** (Code, Language, Signature): `Ss` (« Represents? ») used as a Territory substance. That is a
   problem of the **status of Ss**, not of a missing arrow. The hypothesis of §7.1 is weakened.
3. **Polar pairs over-represent verbs**: 6 / 10 polar concepts are T (Coding, Fusion, Activation, Convergence,
   Composition, Amplification) vs ~22–27 % overall. For 3 of them the two poles are **converse operations**
   (encode / decode, fuse / split, assemble / disassemble): the Choice `_^ / _$` already carries the **direction**
   of a transformation.
4. **Direction is already written with the Gs alphabet**: Transducer, decided 2026-12-18 (HandOver §6.2),
   `St × It × F**_> × F**_< × D | T` — input and output as marks.

**Reading**: the corpus needs direction (results 1, 3, 4) and has **met that need with its own alphabets**
(Choice, marks), without `⊸`. Either `⊸` is redundant, or the marks are proto-arrows that `⊸` would make
composable. Test still to run: take two transitive concepts written with marks and ask whether composing them (an
output plugged into an input) can be expressed — if not, that is the first thing `⊸` would add.

## 12. Sequence agreed so far

1. M2 formula parser (floor 2 executable) — open: Q5 names / placement, Q6 perimeter.
2. Rest of Gs-3, then the « Formulas » step (approved rewrites).
3. This thread: Q-A1 first, then a small calculus on paper, tested on the ScaleModelRole maquettes.
   **Updated 2026-12-20**: Q-A1 answered (transformation, with cut = plugging with matching); next for this
   thread: the abstraction test of the 9 contracts (rewrite in M3 vocabulary), then an M3 lot « contracts →
   M3 » and the Gc matching rule (contracts = port types, facets = loop shape), tested on the Thermostat.

## 13. Is M3 a complete axiomatics? (2026-12-23, HEAD `e5efeff`)

Michel's question: can Gt, Gm, Gs be a complete axiomatics, whatever the arbitrary choice of the primitives?
**Yes for deduction**: an equational theory is sound and complete for equational logic (Birkhoff). Not maximal
(`a | a = a` is independent), which keeps it extensible. Expressive sufficiency of 𝕋₀ cannot be proved, only
supported by poclets. `⊢`, `⊸` and Gc are not needed for this completeness.

**Symbols (Gs-3a notation, delivered 2026-12-21, not on `main` at `e5efeff`)** — 22 primitives, derived excluded:
- Gt (6): A, St, D, F, It, `_1` · Gm (6): R, E, V, O, Im, `_0`
- Gs (10): T, K, Ss, L, `_<`, `_>`, `_><`, `_(.)`, `_{}`, `_*`
- `_<>` is **derived** (`_< | _>`), not counted (Michel, 2026-12-23). `_=` is **retired** (Michel, confirmed 2026-12-23).
- Domain limit of `_<>`: bears on its use after `**` (marks table: A, D, F, T, L; `St**_<>` invalid). After `|` it is
  an abbreviation (Balance, TriadicBalance). Put to Michel 2026-12-23, answered « oui effectivement ».

**Remaining work [proposal by Claude, not decided]**
1. Write `stereopsis_neutral` for x ∈ Gs only (decided 2026-12-20, not at HEAD): at HEAD a Gt term equals a Gs term.
2. Declare the inference rules (reflexivity, symmetry, transitivity, substitution, congruence).
3. `_><` and `_(.)` carry no law: algebraically they behave as free generators, though classed in 𝕂 — state it.
4. « A marked `_<` is written A » is an equation, while M3 says marks add none — state it as a rewriting rule or axiom.
5. With `_*`, Gs is a free commutative monoid **with adjoined zero**, not a free monoid.
6. Write the proof: model (typed multisets) for consistency, normal form for decidability.
7. « Lambek » / « Curry-Howard »: without `⊢` / `⊸`, add them or drop the mentions.

**Check run**: all 28 633 terms of ≤ 4 symbols over a reduced alphabet (A, F, R, K and `_1`, `_0`, `_{}`, `_*`; no `**`).
With the restricted neutral law, provable equality = equality of normal forms (388 classes, 0 mismatch). With the
law of HEAD, 14 classes mix Gs with Gt / Gm terms. Evidence on small terms, not the general proof.

## 14. How to qualify the structural grammar (2026-12-23)

**Motto (Michel)**: « prétendre moins et fournir plus » — avoid pseudo-mathematical claims while valuing the real
formal part. **Guard (Michel)**: do not throw the baby out with the bathwater — formalism, linguistic structuring and
constructivism are undeniable; TSCG stands between axiomatics and linguistics.

**Base text retained (Michel, 2026-12-23)** for a text-only lot « Claim less »:
> M2 formulas are expressions built from M3 primitives. They prove nothing about reality: they make the analysis of a
> concept explicit, in a form whose syntax can be checked and whose meaning can be debated.

Two floors: (1) the calculus on formulas has a modest equational axiomatics (which writings are the same formula);
(2) the link formula → concept is an analysis (proposed, argued, revisable), not a theorem.

**Proposals by Claude, not decided**: cite a mathematical theory only if a tool or a result of TSCG depends on it,
otherwise say « inspired by »; qualifier « semi-formal » rather than « proto- » / « pseudo- »; « epistemological
constructivism » (not the mathematical one). Places to review at HEAD `e5efeff`: README l. 62, 103, 122, 332 (Lambek);
GF `dualityOperator` (Choice = negation via Curry-Howard), GF `TypeSystem` M0 (« prove », « proof term »),
`mathematical_foundation` / `formalism` keys of the M3 files, M2 l. 353; preprint v7 §2, §4, App. D, App. G item 2
(« formulas as theorems »). Lot to place **after** Gs-3a (same files); line-by-line inventory not done.

**Links between layers (Michel, 2026-12-23: agreed)**: M3→M2 **compose**, M2→M1 **specialise**, M1→M0 **illustrate**.
Instances in the sense of the TSCG Layer Cake, e.g. poclets, are **illustrations, not proofs** (Michel).

**Parallel with the OMG / UML four layers (Michel: worth mentioning, but semantics and field of application are very
different)**. At HEAD it is in `M3_GenesisGrammar` (`dcterms:description`) and preprint v7 §2, not in the README; both say
M3 is « the level that every other layer instantiates », which contradicts the three verbs → to correct in the lot.
Proposed text (Claude):
> TSCG borrows the numbering of the OMG four-layer architecture (M3 to M0), from the most abstract to the most concrete.
> The parallel stops there: M2 formulas are composed from M3 primitives rather than instances of them, M0 holds scale
> models rather than running objects, and the purpose is to compare systems across disciplines, not to specify software.
