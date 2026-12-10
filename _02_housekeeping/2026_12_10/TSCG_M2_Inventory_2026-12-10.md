# M2 inventory — five review axes (read-only)

**Date**: 2026-12-10 · **HEAD**: `2a18b5b7` (M2 16.53.0) · **Author**: Echopraxium with the collaboration of Claude AI

Script: `m2_inventory.py` (session tool, not in the repo). Alphabet read from M3 at HEAD: Gt A, D, F, It, St · Gm E, Im, O, R, V · Gs K, L, Ss, T, _$, _=, _^. Signals, not verdicts: every decision is Michel's.

## Summary

| Axis | Signal | Concepts |
|---|---|---|
| 1 Formula vs M3 | grammar/consistency issue | 15 / 83 |
| 2 Vocabulary | node with an undeclared m2:/m3: key | 45 |
| 2 Vocabulary | nested bare sub-keys (total) | 1316 in 79 nodes |
| 3 Retro-filter | same formula as another concept, or 'combination' in comment | 27 |
| 4 Hierarchy | subclass whose formula lacks parent primitives | 6 / 10 subclasses |
| 5 Self-evaluation | IMMUTABLE / PROPOSITION / validated / counts | 75 |

## Axis 1 — formulas vs the M3 grammar

- `m2:Code` `It × Ss` — × mixes non-Gt in "It × Ss"
- `m2:Language` `Ss × F | K` — × mixes non-Gt in "Ss × F"
- `m2:Gradient` `F × T  or  It × T` — two formulas in one string ("or"); unknown token(s) T  or  It
- `m2:Signature` `It × Ss | V` — × mixes non-Gt in "It × Ss"
- `m2:Relation` `St × Ss` — × mixes non-Gt in "St × Ss"
- `m2:Balance` `A × St × F | _=` — hasPolarity dual but single formula
- `m2:Imbrication` `St × St` — hasPolarity dual but single formula; repeated primitive in "St × St"
- `m2:Identity` `St × It × A | V + E` — hasPolarity dual but single formula
- `m2:Behavior` `St × D × F` — hasPolarity dual but single formula
- `m2:Tropism` `A × St × D × F` — hasPolarity dual but single formula
- `m2:Workflow` `St × D × F | R + V` — hasPolarity dual but single formula
- `m2:Step` `St × It × D` — hasPolarity dual but single formula
- `m2:Action` `D × It` — hasPolarity dual but single formula
- `m2:Amplification` `["F × D × It | R + O | _^", "F × D × It | R + O | _$"]` — polar formula but hasPolarity hybrid
- `m2:FeedbackLoop` `m2:Process × m2:Alignment × m2:Homeostasis` — hasPolarity dual but single formula; unknown token(s) m2:Alignment, m2:Homeostasis, m2:Process

## Axis 3 — identical formulas (indistinguishable at the grammar level)

- `St × A` — m2:Hierarchy, m2:Invariant, m2:Stase
- `St × It × F` — m2:Network, m2:Link
- `St | L` — m2:Topology, m2:Space
- `St × It × D` — m2:Segmentation, m2:Path, m2:Step
- `D × It` — m2:Event, m2:Trigger, m2:Action
- `St × F` — m2:System, m2:Substrate, m2:Storage, m2:Hub
- `St × It | L` — m2:State, m2:Capacity, m2:Node, m2:Component
- `St × It × A` — m2:Cluster, m2:Polarity

Comment speaks of a combination: m2:Interoperability, m2:Duplication, m2:Pattern, m2:Synergy, m2:Stase

## Axis 4 — hierarchy

- `m2:Layer` — subclass of m2:Segmentation: lacks D
- `m2:Context` — subclass of m2:Environment: lacks F, It
- `m2:Dissipation` — subclass of m2:Transducer: lacks It, St
- `m2:Memory` — subclass of m2:Representation: contains parent
- `m2:Bifurcation` — subclass of m2:Duplication: lacks It, St, V
- `m2:Duplication` — subclass of m2:Process: contains parent
- `m2:State` — subclass of m2:Node: contains parent
- `m2:Tropism` — subclass of m2:Behavior: contains parent
- `m2:Step` — subclass of m2:Node: lacks L
- `m2:Transducer` — subclass of m2:Processor: lacks D

## Axis 2 — undeclared keys used on M2 nodes (key: nodes)

- `m2:distinctionFromRelated`: 22
- `m2:transdisciplinaryValidation`: 19
- `m2:discoveryContext`: 17
- `m2:polarityDescription`: 10
- `m2:distinctFrom`: 9
- `m2:contractCapabilities`: 7
- `m2:ontologicalNature`: 3
- `m2:mathematicalProperties`: 3
- `m2:dimensionSemantics`: 2
- `m2:distinctionNote`: 2
- `m2:pairType`: 2
- `m2:distinction`: 2
- `m2:inheritedFrom`: 2
- `m2:specialization`: 2
- `m2:hybridView`: 2
- `m2:subClassHierarchy`: 2
- `m2:reconciliationNote`: 2
- `m2:formulaSemantics`: 2
- `m2:morphicRole`: 1
- `m2:fidelitySpectrum`: 1
- `m2:specializationOf`: 1
- `m2:properties`: 1
- `m2:relationToSynergy`: 1
- `m2:couplingExplanation`: 1
- `m2:hasStructuralFormulaExpanded`: 1
- `m2:hasStructuralFormulaNote`: 1
- `m2:versionHistory`: 1
- `m2:revisionNote`: 1
- `m2:changeLog`: 1
- `m2:hasOntologicalNature`: 1
- `m2:formalDefinition`: 1
- `m2:historicalNote`: 1
- `m2:philosophicalImplication`: 1
- `m2:structuralProperties`: 1
- `m2:vsmContext`: 1
- `m2:decompositionProperty`: 1
- `m2:gradientProperty`: 1
- `m2:implementationProperty`: 1
- `m2:containerProperty`: 1
- `m2:triggerProperty`: 1
- `m2:atomicity`: 1
- `m2:triggeringProperty`: 1
- `m2:ashbyPrinciple`: 1
- `m2:valueSpaceTypes`: 1
- `m2:ashbyRelevance`: 1
- `m2:architecturalNote`: 1
- `m2:componentGenericConcepts`: 1
- `m2:feedback_polarity`: 1
- `m2:structuralExpansion`: 1
- `m2:structuralNote`: 1
- `m2:feynmanNote`: 1
- `m2:generativeChain`: 1
- `m2:m3Note`: 1
- `m2:quaternaryRegimes`: 1
- `m2:korzybskiConnection`: 1
- `m2:ontologicalOverfittingRisk`: 1
- `m2:parentConcept`: 1
- `m2:stereopsicNote`: 1
- `m2:stereopsicType`: 1
- `m2:openQuestion`: 1
- `m2:triadicStructure`: 1

Note: `m2:contractCapabilities` is undeclared at HEAD; the 2026-12-10 lot reused it for Boundable and Pluggable (G8 did not move: it counts distinct predicates).

## Axis 5 — self-evaluation markers

In concept nodes: `IMMUTABLE` 58, `PROPOSITION` 35 (eagleView / sphinxView status), `validatedDomains` / `validated` / `VALIDATED` 10, `"count": N` 9, '10 domains' 1 — 73 concepts carry at least one.

## Per concept

See `m2_inventory.csv` (one row per concept and contract, the five axes as columns).

---

## Review decisions — Michel, 2026-12-10 afternoon (to apply on a dedicated branch, not on main)

**Correction of axis 3 (Claude):** the first pass compared formulas as strings; × and | are
commutative, so normalized formulas give **10 collision groups / 32 concepts** at HEAD (not 8 / 26):
A × St (Resilience, Hierarchy, Invariant, Stase) · St × It × D (Emergence, Segmentation,
Transformation, Path, Step) · D × F (Dissipation, Process) · St × It × F (Network, Link, Transducer) ·
St | L (Topology, Space) · D × It (Event, Trigger, Action) · St × F (System, Substrate, Storage, Hub) ·
F × It (Environment, Signal) · St × It | L (State, Capacity, Node, Component) · St × It × A (Cluster,
Polarity, Alignment).

**Hierarchy rule:** briefly adopted ("a subclass contains its parent's formula"), then **revoked by
Michel (17:03): an over-constraint of the model.** The M2 hierarchy is semantic (IS-A, Michel's
call); formulas characterize each concept on its own; the formal check that stays is
**non-collision** (no two concepts with the same normalized formula). Axis 4 is no longer a defect
criterion. A combo may derive from a concept (`rdfs:subClassOf m2:X`), as 6 M1_Electronics combos
already do at HEAD (FrequencyModulation ⊑ Process, AudioSignal ⊑ Signal…).

| Concept | Before (HEAD 2a18b5b7) | Decision | Parent |
|---|---|---|---|
| m2:System | St × F | **St × It × D × F** (implements Boundable: pending) | GenericConcept |
| m2:Processor | St × It × F × D | **St × It × F × D \| T** | **m2:System** (new) |
| m2:Transducer | F × St × It | **St × It × F × D \| T \| _=** (equilibrium regime; reverting would collide with Network, Link) | m2:Processor |
| m2:Process | D × F | **D × F \| T** | GenericConcept |
| m2:Dissipation | F × D (under Transducer) | **D × F \| T \| _$** (degrading pole; first lone pole in M2, Michel's choice) | **m2:Process** (moved) |
| m2:Duplication | St × It × F × D \| V (⊑ Process) | **moves to M1: m1:Duplication = Fm2(Process, Identity)** — a process that reproduces an identity (2 uses: M1_CoreConcepts, KindlebergerMinsky) | M1 combo |
| m2:Bifurcation | D × F \| L (under Duplication) | **moves to M1: m1:Bifurcation = Fm2(Trajectory, Threshold, Polarity)**, `rdfs:subClassOf m2:Process` (cf. Unix *fork*: a process that splits) **and `m2:implements m2:Triggerable`** — Michel: no multiple inheritance (Event + Process), a symptom of a design problem; the event side is carried by the Triggerable contract. Instances all use it in the event sense (Minsky moment, combustion transition, 2016 break); 8 instances + M1 comments repoint m2:→m1: (WellsFargo uses it as @type) | m2:Process |

No collision among the reviewed concepts (checked, normalized).
Possible future concept (no instance needs it yet): a branching point, Fm2(Node, Polarity) — the *place* where branches split (delta, tree fork).
| m2:Storage | St × F | **St × F \| T \| _=** — retain then restore (T); `_=` = `_^ \| _$`: charge and discharge held by the same device; implements Restorable (parallel to Memory) | GenericConcept |
| m2:Substrate | St × F, "Material or informational support enabling system existence" (0 uses) | **redefined and moved to M1: m1:Substrate = Fm2(Resource, Role)**, `rdfs:subClassOf m2:Resource` — the *matter of work*: a resource designated as what an agent operates on (transforms, converts, binds, carries). Michel's examples: meat/mincer, wheat/mill, silicon wafer/chip etching, script/film, light + CO₂/chlorophyll, O₂/hemoglobin (biochemistry would say *ligand* there) | m2:Resource |

New property (M1_CoreConcepts): **m1:requiresSubstrate** — owl:ObjectProperty, `rdfs:domain m2:Processor`, `rdfs:range m1:Substrate`, values as an unordered array (chlorophyll: light and CO₂). Michel: haemoglobin is a **Transducer** (couples O₂ partial pressure to binding state; `_=` = binding/release equilibrium), so every example is a Processor.

| m2:Hub | St × F (0 uses) | **moves to M1: m1:Hub = Fm2(Node, Convergence)**, `rdfs:subClassOf m2:Node` — Convergence taken as the **whole polar pair** (flows converge `_^` then disperse `_$`: redistribution, no copy); "without active processing" distinguishes it from Processor. Michel: a Hub is a component of a Network — part-of, so Network is not an ingredient of the combo (Node already says "point in a network structure"); membership of a given network is a composition relation in the instance. Broadcast/copy hubs (Ethernet repeater) would be another concept, not needed yet. | m2:Node |

**Group St × It | L (Node, State, Capacity, Component):**

| Concept | Before | Decision | Parent |
|---|---|---|---|
| m2:Component | St × It \| L | **St × It \| Im \| L \| K** (Michel wrote `St × It + Im \| L \| K`; canonical with `\|`) — Im = **Interopérabilité** (compatible/exchangeable through shared conventions: pinout, standard, protocol), L = located in the whole, K = its function is known ("meaningful function"). Nearest: Interface (St × It \| Im \| Ss) = the place of contact; Component = the part that connects through it. Stays M2 (12 uses), implements Composable | GenericConcept |
| m2:Agent | St × It × D \| K (no parent, no subclass at HEAD) | formula unchanged; **becomes `rdfs:subClassOf m2:Component`** (Michel) — an agent is a functional part of a whole; inherits Composable through Component | **m2:Component** |

Component `m2:hasExample` additions (HEAD examples kept): Cell biology — ribosome (reads any mRNA through the universal genetic code), mitochondrion (ATP/ADP exchange); Physiology — nephron (kidney), cardiac valve; Manufacturing — workstation on an assembly line, standard part (ISO M6 screw, 6204 bearing); Economics — agents as components of an economy: household, broker, firm, bank, State (interoperable through money, contracts, standards, payment systems); Software — function (signature/ABI), class (public API), module (imports/exports). Astronomy rejected (Im would only mean shared physical laws).

Nesting (Michel's circuit-editor problem, components made of components): **m0:partOf** in M0_Common — owl:ObjectProperty + owl:TransitiveProperty between m0:ScaleModelPart; well-formed only if the prototypes of **both** sides implement **m2:Composable** (composite pattern: a leaf is a Composable with no parts). Composable's comment gets the downward sense ("…and may itself be an assembly of Composables"). m2:componentOf / decomposedInto stay concept-level; m2:Imbrication keeps its self-similar sense (VSM, fractals); Boundable keeps "delimited".

| m2:State | St × It \| L, ⊑ Node, implements Observable + Stateful (6 uses) | **St × It × D \| T** (Michel) — configuration + current dynamics (phase-space sense: positions and velocities), read at an instant (T = the instant, not the history: Markovian, consistent with Stateful). **Stays a GenericConcept**, used as the type of the attribute `state` of m2:Node; carries the attribute **`stateValue`: a list of values, each in an m2:ValueSpace** (the state vector — SR latch [Q ∈ {0,1}], neuron [membrane potential, slope], reservoir [level]). No "No Value" concept: unknown = attribute omitted (open world); not applicable = no state contract; meaningful emptiness = a value of the variable's ValueSpace ({0,1,Z}, empty square, None); empty list `{"@list": []}` = no state variables. Attributes realised in the attribute-vocabulary lot. **Open: the contract carried by State.** | m2:GenericConcept (no longer ⊑ Node) |

| m2:Capacity | St × It \| L, "Upper structural limit or maximal potential of system" (0 uses) | **retired as a concept; becomes the ConceptContract `m2:Saturable`** (rdfs:label "Saturable", skos:altLabel ["Loadable", "Capacitated"]; Michel chose the generic name as identifier — a contract is behavioural and the shared behaviour is saturation; intuitiveness comes from the labels and examples) (Michel's intuition, validated together against the contract criteria: adds no dimension, shared by heterogeneous concepts, describes a behaviour — saturation). "Load" covers stocks and flows (loading a store, network load, CPU load, load-bearing capacity, electrical load). Names discussed: Loadable (kept as altLabel), Fillable (stocks only), Chargeable ("billable" in English), Workload (a noun, work only), Sizeable ("fairly large" in English). Distinct from Boundable: Boundable = limit in extent (inside/outside); Saturable = limit in quantity (how much it can hold, carry or process). The maximum itself is an attribute (e.g. `capacityValue` in a ValueSpace), realised in the attribute-vocabulary lot, like `stateValue`. Implementers to confirm one by one (candidates: Storage, Channel, Processor, Network, Environment, Interface). | m2:ConceptContract |
| m2:Node | St × It \| L | **unchanged** — no collision left (State and Capacity moved, Component reformulated) | GenericConcept |

**Group St × It | L closed.**

**St × F group closed** (System, Storage stay M2 with new formulas; Substrate, Hub move to M1).
Also noted: Trajectory = A × D × F but its definition says "over time" (T?) — to review.
Also noted: M3_OdinsWisdom describes Ss as "Sign?" / "sign-relation" — Michel: **Ss = la Symbolique** (M3 text to fix).
