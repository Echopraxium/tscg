# TSCG HandOver — 2026-12-10 (night): SC-9 / D5 lot 4 — dangling M2 refs, m0:prototype, Interface, Filter

**Date**: 2026-12-10 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4). Pointers and Michel's decisions only; every number is a
*pointer to re-measure at HEAD*, not a fact.
**Follows**: `TSCG_HandOver_2026-12-09_D5-lot4_SC-9.md` (still valid for its §4 "Next" and §5
guardrails). Other HandOvers in the Project (trading, volume landscape, cognitive biases / WS-3,
named constants) belong to other workstreams: untouched.

**HEAD at session start**: `2d79a1e7` (the 2026-12-09 evening HandOver commit; re-fetched at
00:46 and 14:11, unchanged).

**PATCH DELIVERED 2026-12-10 14:35** — `TSCG_D5-lot4_Interface-prototype_2026-12-10.mbox`
(7 commits, author Echopraxium, `git am -3` checked on a clean `origin/main`):
M2 16.53.0 · M1_CoreConcepts 2.33.0 · M1 extensions (Electronics 1.12.0, SystemicModeling
1.11.0) · M0_Common 1.10.0 · Kidneys 15.7.0 / Transistor 15.10.0 · ColorSynthesis (CMY, CMYK,
README, pages) · golden + worksite. GATE: PASS after `--update-golden` (all moves DOWN, each
checked per finding: M1 errors 127→126, shacl 274→272; M0 errors 94→88, shacl 19→17, D1
5588→5584, G8 1063→1061; TENSOR_CHECK 2328→2325). Reasoner (VM, Java 25): 9 changed files
PASSED, M0 sweep unchanged (44, same 1 not PASSED). **Michel's gate run (his machine): GATE: PASS,
9 PASSED, M0 sweep unchanged. PUSHED 2026-12-10 14:43 — HEAD `2a18b5b7`** (series
`62f7c4c9..2a18b5b7`, tree identical to the delivered mbox). Next: §3b (M2 inventory).

---

## 1. Load first — by name

- `head-over-memory`
- `tscg-m2-candidate-filter` — Interface admitted to M2, fiche (Step 6) still to write (§3).
- `tscg-ontology-diagnosis-pipeline` — every item below touches ontology files or the gate.
- `tscg-create-instance-simulation` — ColorSynthesis pages (CMY/CMYK repoints).

Then read at HEAD: `ontology/M0_Common.jsonld` (`m0:namespaceConvention`),
`ontology/M2_GenericConcepts.jsonld` (`m2:ConceptContract` and its contracts, `m2:implements`,
Identity, Space, Memory, Interoperability, Channel), `ontology/M3_GrammarFoundation.jsonld`
(`Fm1m2` signature, precedence), `ontology/M3_OdinsWisdom.jsonld` / `M3_SphinxEye.jsonld`
(Gs / Gm primitives), `ontology/M1_CoreConcepts.jsonld` (`m1:Permeability`).

---

## 2. Michel's decisions (2026-12-09/10)

### README pilot (HandOver 12-09 §3 Q1)
- **RGB pilot validated** (commit `50862d51`): its rules are the model for the other READMEs of the
  same shape (state vectors, score tables, "TSCG Validation" checklist).
- **Kidneys and ButterflyMetamorphosis: standby, left as they are on main** (no revert).

### Undeclared `m2:Filter` / `m2:Optimization` (HandOver 12-09 §3 Q2)
Neither was ever declared (M2 nor M1); only referenced.
- **CMYK**: `m2:Optimization` → **`m2:Convergence`, pole `_^`, read on the process (CMY → CMYK
  evolution)** — formal link. Displayed sentence (Michel's reading "b"): K completes the
  convergence toward true black that impure CMY pigments fail to reach. **No `m2:Trade-off`**.
  Files: `M0_CMYK_Subtractive.jsonld`, `M0_CMYK_Subtractive_README.md`, `sim/renderer.js`,
  `static/M0_ColorSynthesis.html`. To check at HEAD: how an M0 instance designates one pole of a
  polar pair.
- **TRIZ Principle 20** (`M1_SystemicModeling`, `m2:mobilizes`): **drop `m2:Optimization`**
  (keeps Process, Workflow). No `m1:Optimization` (Michel: "b sent l'overfitting").
- **`m2:Filter`** → **`m1:Filter`** (formula: Interface block below). Referenced in CMY JSON-LD,
  `sim/renderer.js`, static page, `M0_Kidneys.jsonld` (fix the JSON-LD even though the Kidneys
  README is on standby), PocletMiner corpus.

### `m0:m2basis` → `m0:ScaleModelPart` + `m0:prototype`
`m0:m2basis` was declared nowhere (6 uses: 5 Kidneys, 1 Transistor). Semantics settled:
**JavaScript prototype model** — a model part *delegates* to a concept (inherits, overrides,
adds its own properties; chains; mixins = list). Not `rdf:type` (class membership would clash
with closed shapes and own properties).
- **`m0:ScaleModelPart`** (class, in M0_Common, under `m0:`) — "scale model" chosen over
  fragment / mockup / maquette (Michel).
- **`m0:prototype`** (object property, in M0_Common) — value: IRI only `{"@id": …}`; **never put
  attributes inside the prototype object** (they would be asserted on the shared concept).
  Attributes stay on the part itself (form "A"). Explicit override bindings (form "B") wait until
  M2 attributes get IRIs (none has one at HEAD).
- Canonical form:
  ```json
  { "@id": "m0.kidneys:Kidneys/stage/glomerular_filtration",
    "@type": "m0:ScaleModelPart",
    "m0:prototype": { "@id": "m1:Filter" },
    "m0.kidneys:selectivity": "…" }
  ```
- The 6 uses:

| # | Part (new key / @id) | prototype |
|---|---|---|
| 1 | `m0.kidneys:Kidneys/stage/glomerular_filtration` | `m1:Filter` |
| 2 | `m0.kidneys:Kidneys/stage/tubular_reabsorption` | `[m1:Filter, m2:Resource]` |
| 3 | `m0.kidneys:Kidneys/stage/tubular_secretion` | `[m1:Filter, m2:Regulation]` |
| 4 | key `bloodConditioner`, `@id m0.kidneys:Kidneys/blood_conditioner` (was `m0:homeostasis`; drop its `"@type": "m2:Homeostasis"`) | `[m2:Regulation, m2:Homeostasis]` |
| 5 | key `bodyOrgansInterfacing`, `@id m0.kidneys:Kidneys/body_organs_interfacing` (was `m0:interoperability`) | `m2:Interoperability` |
| 6 | key `circuitComponentsInterfacing`, `@id m0.transistor:Transistor/circuit_components_interfacing` (Transistor, was `m0:interoperability`) | `m2:Interoperability` |

### Prefix fix (option "a")
`M0_Common` `m0:namespaceConvention` forbids `m0:` pointing to an instance file; local terms use
`m0.<instanceName>:`. **Fix Kidneys and Transistor in this lot** (`m0.kidneys`, `m0.transistor`;
all their `m0:` terms are instance-local — none declared in M0_Common; `m0:` back to M0_Common).
The other 14 violating instances (re-measure: `grep '"m0": *"[^"]*/instances/'`) → debt to log in
`worksite.yaml`. `/` in local ids is fine (Vco: `m0.vco:VCO/out/sine`).

### Electronics Filter
`m1:extension:electronics:Filter`: formula `Fm1m2(Electronics, S × A × I × F)` →
**`Fm1m2(Electronics, Filter)`** (M3 signature: Domain⁺, named concept⁺). Comment rewritten as
"the electronics specialization of m1:Filter (… here a frequency criterion)". Rest unchanged.

### M1 node conventions
`dcterms:contributor "Claude AI (Anthropic)"` OK. No copied parent formulas (neighbour
`m1:ConstraintBalance` copies them under a bare `formula` key, one already wrong vs M2 HEAD —
debt, not a pattern). `skos:example` instead of `m1:transdisciplinaryValidation`.

### Interface / Boundary / Filter / Pluggable (2026-12-10, 00:44–01:02)
Candidate-filter session (`tscg-m2-candidate-filter`). The ConceptContract track for Interface was
**abandoned** (Interface has a formula). Membrane: declared nowhere, kept as an example.

| Candidate | Test 1 | Test 2 | Test 3 | Placement | Formula |
|---|---|---|---|---|---|
| Interface | no clean Fm2 (Space+Polarity; Modularity+Relation(+Interoperability) tried) | 8 domains / 4 families, accessible | atomic (nearest: Memory = same dims + R, T) | **M2** | `St × It \| Im \| Ss` (Michel; "jusqu'à nouvel ordre") |
| Boundary | clean Fm2 | — | — | **M1_CoreConcepts** | `Fm2(Identity, Space)` (Michel) |
| Filter | clean Fm2 | — | — | **M1_CoreConcepts** | `Fm2(Interface, Constraint)` |
| Pluggable | contract, adds no dimension | — | — | **m2:ConceptContract** | none |

- **Interface** (M2): the place of contact between two sides, where crossing is decided.
  Gm `Im` = "The model can interface with other models and systems" (M3 at HEAD); Ss = Symbol /
  Stereopsic → Interface is stereopsic. Written with `|` separators (M3 precedence `× > + > |`;
  Michel wrote `St x It + Im | Ss`; no M2 formula mixes × and + in one segment). For
  `m2:distinctFrom`: Memory (no R, no T — keeps nothing, puts in contact), Interoperability
  (`St × It × F | V + E`: exchange by protocols, with flow), Channel (conduit). Declaring it repairs
  the dangling `m2:Interface` in `m1:Permeability`, `M1_Mythology` (parentA), `M0_Yggdrasil` with
  no change to those files.
- **Boundary** (M1): where an identity stops in space (Identity distinguishes without locating,
  Space locates without distinguishing). The 4 dangling `m2:Boundary` (Bmc ×2, PhaseTransition,
  AdaptativeImmuneResponse) → `m1:Boundary` or `m2:Interface`: per-instance decision, open.
- **Filter** (M1): `Fm2(Interface, Constraint)` replaces the earlier `Fm2(Channel, Constraint)`.
  Electronics Filter stays `Fm1m2(Electronics, Filter)`. `m1:Permeability =
  Fm2(Channel, Interface, Gradient)` unchanged.
- **Pluggable** (contract, Michel): capability to plug into / unplug from an Interface,
  interchangeable, neither side altered. Distinct from Composable (part-whole, durable). In this
  lot. Implementers to confirm one by one (candidates: Component, Agent, Mediator, Signal).
- Correction recorded: Gs `K` = Knowledge (cognitive interface), not "what may cross".

### Fiches validated (2026-12-10, 12:30–14:05) — texts are in this session's transcript; summary:
- **`m2:Interface`** (M2, family **`m2:Relational`**, polarity neutral, perspective dual,
  isStereopsic true, formula `St × It | Im | Ss`, `m3:semanticSignature` "contact_place +
  crossing_criteria + model_interfacing + sign_of_belonging"). Modelled on `m2:Memory` (newest,
  no bare sub-keys): distinctions **inside `rdfs:comment`** (Memory, Interoperability, Channel,
  m1:Boundary, m2:Pluggable); no eagleView/sphinxView. `m2:hasExample` (declared at HEAD):
  biology membrane, phase interface, API, connector/bus, border post, counter/market, pidgin,
  HMI, + brake disc and pads, optocoupler. Comment ends with the **three axes**, described in
  text only: *matching* (complementary / symmetric / shared — lingua franca, bus, standard),
  *crossing* (transmitted / converted / dissipated / diffused), *contact* (with / without).
  **Interface does NOT implement Pluggable** (water/air cannot be unplugged); a subclass or an
  instance may.
- **`m1:Boundary`** = `Fm2(Identity, Space)`: "where an identity stops in space"; comment says
  it is **what Boundable concepts are delimited by**; it does **not** implement Boundable.
  Emergent property: delimitation (Identity distinguishes without locating, Space locates
  without distinguishing; edge persists as the identity does). Examples: skin, phase boundary,
  national border, ecotone, sandbox, self/non-self.
- **`m2:Boundable`** (ConceptContract): "the implementing concept **is delimited by one or more
  Boundaries**"; capabilities: extent, edges, persistence. **Implementer in this lot:
  `m2:Channel` only** (radio channel = band between two cut-off edges). Mentions Composable as
  the next step (Composable's own comment not changed in this lot).
- **`m1:boundedBy`** (owl:ObjectProperty in M1_CoreConcepts, domain `m2:Boundable`, range
  `m1:Boundary`): links a Boundable to its Boundaries; a Boundary is usually shared by two
  Boundables (country borders, adjacent radio channels). **No inverse property** (inferred by
  query). First property tied to a contract. Note: `rdfs:domain` infers the subject as
  Boundable — accepted for a contract (no formula, no shape).
- **`m2:Pluggable`** (ConceptContract): connected through **matching Interfaces**, each side
  bringing its half (see Interface's matching axis), disconnected, swapped, neither side
  altered; capabilities: fit, reversibility, interchangeability; `m2:hasExample`: plug/socket
  and genderless connectors, ligand/receptor, plasmodesmata and gap junctions (closable),
  API client/server and P2P, lingua franca, replaceable brake pads, synth patch cables.
  No implementer yet; no `pluggedInto` property yet.
- **`m1:Filter`** = `Fm2(Interface, Constraint)`: "selective crossing"; distinct from Interface,
  Regulation, m1:Permeability (how much vs what); examples include the three kidney stages;
  implements no contract.
- **M1 combo nodes keep only `m1:structuralGrammarFormula` ("Fm2(…)")** — Michel's choice (1):
  **no `m1:comboOf`, no `m1:parentGenericConcepts`** (tools parse the Fm2 signature; single
  source of truth). Applies to m1:Filter and m1:Boundary.
- `dcterms:creator` = Echopraxium IRI, `dcterms:contributor` = "Claude AI (Anthropic)" (Michel: keep as is).
- **Interface attributes deferred** (option c) to the "M2 attribute vocabulary" lot, together
  with form "B" of `m0:prototype`.

---

## 3. Open — resume here

1. ~~Fiche texts~~ — **done** (§2 "Fiches validated"). `m1:Filter` text: last draft shown,
   Michel then settled the combo-key question (choice 1); confirm the Filter text once more if
   in doubt.
2. ~~`m2:Boundary` repoints~~ — **deferred (Michel, option b)**: PhaseTransition, Bmc and
   AdaptativeImmuneResponse are left out of this lot; each needs a full rework (see §4). For
   the record: PhaseTransition's "phase boundary lines in P-T diagram" → `m1:Boundary`;
   AIR's `InnateBoundary` ("Complement system mediates this interface") → a ScaleModelPart with
   prototype `m2:Interface`.
2b. Pluggable implementers, one by one (candidates: Component, Agent, Mediator, Signal).
3. ~~`validates*` keys~~ — done in the patch (→ `instantiates*`).
4. ~~M0_Common declarations~~ — done (`m0:ScaleModelPart`, `m0:prototype`, **`m0:pole`**:
   Michel chose the M3 pole IRIs `m3:odins_wisdom.PositivePole` / `NegativePole`, reserved for a
   part with a single prototype; first use will come when CMYK's concept list becomes
   ScaleModelParts). CMYK handled with option (a): pole named in the role text only.
4b. Small open questions raised by the patch: (i) `m1:conceptsValidated` left at 16 (a
   self-validation counter: bump, keep or retire?); (ii) Channel `m2:implements m2:Boundable`
   without the `rdfs:subClassOf` mixin (like Memory/Restorable; the `m2:implements` comment
   says the mixin carries the IS-A); (iii) stale M2 counters `m2:genericConceptsDefined 92`,
   `m2:totalComponents 155`, `completionPercentage 100` not touched; (iv) correction: Claude
   said Michel had refused the `·` in README family tables — he refused it only as a glyph
   joining a polar pair; the CMYK table keeps `·` as a list separator.
4c. Next ScaleModelPart candidates in the same two files: Kidneys/Transistor
   `processorAttributes` blocks typed `"@type": "m2:Process" / "m2:Signal" / "m2:Threshold" /
   "m2:Gradient"`; Transistor text "Transistor validates Processor in electronics";
   undeclared names left in the `instantiatesGenericConcepts` lists (m2:Flow, m2:Mode…).
5. HandOver 12-09 §3 Q3 (M2 loader on the other Concepts-tab pages + `_00_template`) — untouched.
6. `worksite.yaml` SC-9 `current: 2464` is stale (gate TENSOR_CHECK = 2328 at `2d79a1e7`) —
   update in the next patch.
7. Then: patch series (one mbox), gate, every moved counter shown before `--update-golden`.

## 3b. Direction agreed after the patch (Michel, 2026-12-10 14:20)
Keep M3 as is; **review M2** (not rebuild): axes (1) formulas conform to M3 (e.g.
`m2:FeedbackLoop` = concepts in a Gt product, `m2:Gradient` = two formulas in one string),
(2) declared vocabulary (no bare / undeclared sub-keys), (3) the candidate filter applied
retroactively (decomposable concepts go down to M1), (4) hierarchy (subclass contains the
parent's formula), (5) residual self-evaluation (`status: IMMUTABLE`, "validated domains: N").
Then M0 instance by instance toward the canonical format (ScaleModelPart + prototype + pole,
`m0.<name>:`, no copied formula, no self-validation, declared terms only), with a debt checker
in the gate (counters that can only fall); InstanceBuilder generates the canonical format.
**First step proposed: a read-only, per-concept inventory of M2 on these five axes.**

## 3c. M2 review — afternoon/evening session (2026-12-10, 14:44–19:05)
Read-only inventory delivered: `claude/TSCG_M2_Inventory_2026-12-10.md` (Project) + `m2_inventory.csv`.
**All decisions are recorded in its section "Review decisions" — read it first.** Nothing written to
the repo; everything goes on a **dedicated branch** (Michel: "si on remodèle trop de choses, le faire
dans une branche"). Key points:
- Hierarchy rule "a subclass contains its parent's formula" was adopted then **revoked** (Michel:
  over-constraint). Hierarchy is semantic; the only formal check is **non-collision** of normalized
  formulas. Combos may derive from concepts (`rdfs:subClassOf m2:X`, precedent: M1_Electronics).
- Axis 3 corrected: **10 collision groups / 32 concepts** at HEAD (string comparison had missed
  commutative duplicates). Closed: `St × F` (System, Storage stay M2; Substrate, Hub → M1) and
  `St × It | L` (Node unchanged; Component `St × It | Im | L | K`; Agent ⊑ Component; State
  `St × It × D | T`; Capacity → contract **m2:Saturable**). Also decided on the way: Processor,
  Transducer, Process, Dissipation, Duplication (→ M1), Bifurcation (→ M1, ⊑ Process, implements
  Triggerable), m1:requiresSubstrate, m0:partOf (nesting, Composable on both sides).
- Michel's corrections to remember: **Ss = la Symbolique** (not "sign"; M3 text says "Sign?" — to
  fix), **Im = Interopérabilité**; no multiple inheritance (design smell) — use contracts.
- Open: Dissipation lone pole `_$` (first in M2); contract carried by State; Saturable implementers;
  Pluggable implementers; System implements Boundable?; Trajectory has no T although "over time".
- **Idea to explore later (Michel, 19:06–19:08): ConceptContracts as facets** (faceted classification,
  Ranganathan). The IS-A hierarchy answers "what is it?" (one lineage); contracts answer "what can
  it do / undergo?" (orthogonal axes, combined freely) — which is why multiple inheritance is a
  design smell (Bifurcation: ⊑ Process + the contract Triggerable). M2 concepts already have
  non-behavioural facets (family, polarity, perspective, isStereopsic); contracts are the
  behavioural ones, each a binary facet (implemented or not) → "ConceptContract ⊑ Facet" holds in
  that reading (in Ranganathan's terms a contract could also be a *focus* of a "capabilities"
  facet). "Facet" is an organisational notion → its place would be **M3** (Michel keeps M3 intact
  for now): **decide after the M2 review**. Meanwhile use "facet" as an explanatory key for
  non-initiates (user guide, article: "a facet is like a filter in an online shop"). Echoes to check:
  XSD constraining facets (maxInclusive ≈ the capacity of a Saturable; ValueSpaces), Ranganathan's
  PMEST vs TSCG dimensions (to verify before claiming anything).
- **Next session: resume with the group `St × It × D` (Emergence, Segmentation, Transformation,
  Path, Step)**, then the 7 other groups; then build the review branch (M2 + M1 + M0_Common +
  repoints), gate, reasoner, mbox.

## 4. Debts found this session (to log, not fix now)
- CMYK: duplicate local aliases `m0.cMYK_Subtractive` / `m0.cmykSubtractive` with a wrong path
  (`poclets/CMYK_Subtractive/`); `m0:validation` block of "✅" self-checks; concept list with
  bare keys and copied tensor formulas (SC-9c).
- 7 electronics combos still carry a monoidal formula in their Fm1m2 signature (DCC006).
- `m2:mobilizes` (≈60 uses in instances) declared nowhere.
- 16 instances map `m0:` to their own file (convention violation).
- M1 combos copying parent formulas (`m1:ConstraintBalance`, `m1:Permeability`).
- `m1:structuralGrammarFormula` (~167 uses), `m1:comboOf`, `m1:parentGenericConcepts` (13 each,
  redundant) declared nowhere.
- M2 attribute sub-keys `m2:valueType`, `m2:possibleValues`, `m2:description`, `m2:default`
  declared nowhere; value entries use bare keys (`value`, `formula`, `pros`, `cons`…).
- Instances needing a full rework (one lot each, later): **PhaseTransition** (key
  `validatesMetaconcepts`: 8 of 14 names undeclared — Attractor, Switch, Equilibrium, Flow,
  Dynamics, Order, Boundary, CriticalityRegime; M2 candidate SymmetryBreaking with a tensor
  formula/TeX → SC-9c), **Bmc** (11 undeclared `m2:` names incl. M3 dimension names written as
  concepts: Information, Structure, Flow, Dynamics; `totalCount` self-score), **AdaptativeImmune
  Response** (`m2:Boundary` used as `@type`; 40+ instance-local keys under `m2:`).
- M2 subclass formulas inconsistent: Memory ⊃ Representation and Tropism ⊃ Behavior (child
  contains parent), but Transducer drops D from Processor.

## 5. Guardrails (unchanged)
Michel decides wording and semantics; Claude brings inventory, impact, patches (one mbox,
`git am -3`); Claude never pushes; author Echopraxium. Re-measure golden values, never merge them;
every counter that moves is shown before `--update-golden`, with its reason. One question at a
time ("un par un").
