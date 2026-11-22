## Appendix C — GenericConcepts Catalogue

*Generated from HEAD `a57e17c7` by `gen_appendix_C.py`; regenerate before publication.*

A GenericConcept is a concept described by a structural-grammar formula (§3.1). Formulas are given as they stand at HEAD, **before** the Gs review of worksite WS-3 (§3.6): many predate the Stereopsis monoid, and some distinct concepts share a formula.


### Structural (24)

| Concept | Formula |
|---|---|
| Capacity | `St × It \| L` |
| Channel | `St × F \| Ss` |
| Cluster | `St × It × A` |
| Coherence | `A × St × It \| R + O \| _^ ; A × St × It \| R + O \| _$` |
| Component | `St × It \| L` |
| Composition | `St × It × A \| _^ ; St × It × A \| _$` |
| Hierarchy | `St × A` |
| Hub | `St × F` |
| Identity | `St × It × A \| V + E` |
| Interoperability | `St × It × F \| V + E` |
| Invariant | `St × A` |
| Layer | `St × It × A \| R` |
| Modularity | `St × It` |
| Network | `St × It × F` |
| Node | `St × It \| L` |
| Path | `St × It × D` |
| Polarity | `St × It × A` |
| Segmentation | `St × It × D` |
| Stase | `St × A` |
| State | `St × It \| L` |
| Step | `St × It × D` |
| Symmetry | `St` |
| Topology | `St \| L` |
| Workflow | `St × D × F` |

### Dynamic (17)

| Concept | Formula |
|---|---|
| Action | `D × It` |
| Alignment | `It × A × St` |
| Amplification | `F × D × It \| R + O \| _^ ; F × D × It \| R + O \| _$` |
| Behavior | `St × D × F` |
| Bifurcation | `D × F \| L` |
| Convergence | `F × D \| _^ ; F × D \| _$` |
| Duplication | `St × It × F × D \| V` |
| Event | `D × It` |
| FeedbackLoop | `m2:Process × m2:Alignment × m2:Homeostasis` |
| Fusion | `St × D \| _^ ; St × D \| _$` |
| Modelisation | `D × F × It \| R + V + E` |
| Process | `D × F` |
| Processor | `St × It × F × D` |
| Synergy | `It × D \| _^ ; It × D \| _$` |
| Trajectory | `A × D × F` |
| Transformation | `D × St × It` |
| Tropism | `A × St × D × F` |

### Regulatory (10)

| Concept | Formula |
|---|---|
| Activation | `A × D \| _^ ; A × D \| _$` |
| Balance | `A × St × F \| _0` |
| Constraint | `St × A × D \| O + V` |
| Homeostasis | `A × St × F \| L` |
| Regulation | `A × St × F` |
| Scope | `St × It × A \| R + V` |
| Threshold | `A × It` |
| Trade-off | `A × It × F` |
| TriadicBalance | `A × F × D \| _0` |
| Trigger | `D × It` |

### Ontological (9)

| Concept | Formula |
|---|---|
| Context | `O + R + Im + E` |
| Environment | `F × It` |
| Gradient | `F × T  or  It × T` |
| Imbrication | `St × St` |
| Observer | `It × A` |
| Resource | `F × It \| R` |
| Space | `St \| L` |
| Substrate | `St × F` |
| System | `St × F` |

### Informational (8)

| Concept | Formula |
|---|---|
| Code | `It × Ss` |
| Coding | `It × St × D \| _^ ; It × St × D \| _$` |
| Language | `Ss × F \| K` |
| Pattern | `St × It × A \| K \| _^ ; St × It × A \| K \| _$` |
| Representation | `It × St` |
| Signal | `It × F` |
| Signature | `It × Ss \| V` |
| ValueSpace | `It \| V + O + R + Im` |

### Relational (5)

| Concept | Formula |
|---|---|
| Agent | `St × It × D \| K` |
| Link | `St × It × F` |
| Mediator | `F × It \| K` |
| Relation | `St × Ss` |
| Role | `Ss \| K` |

### Adaptive (4)

| Concept | Formula |
|---|---|
| Adaptation | `It × F × D` |
| Emergence | `It × St × D` |
| Memory | `∫(D−F)dτ` |
| Resilience | `A × St` |

### Energetic (4)

| Concept | Formula |
|---|---|
| Dissipation | `F × D` |
| Entropy | `F × It × D \| _^ ; F × It × D \| _$` |
| Storage | `St × F` |
| Transducer | `F × St × It` |

### Teleonomic (1)

| Concept | Formula |
|---|---|
| Self-Organization | `A × It × D` |

*Total: 82 atomic GenericConcepts in 9 families.*


### M1 GenericConceptCombos (13)

Named by the producing function Fm2 in `M1_CoreConcepts` (§2.6).

| Combo | Fm2 signature |
|---|---|
| ButterflyEffect | `Fm2(Amplification, Trajectory { properties: [shape: Chaotic, final: true] })` |
| Cascade | `Fm2(Process, Step, Trajectory)` |
| CascadeAmplification | `Fm2(Cascade, Amplification)` |
| ConstraintBalance | `Fm2(TriadicBalance, Constraint)` |
| Hysteresis | `Fm2(Threshold, Memory)` |
| LocalActivationLateralInhibition | `Fm2(Amplification, Regulation { constraints: [range(Amplification.F) << range(F)] })` |
| Narration | `Fm2(Transformation, Representation, Relation)` |
| Oscillator | `Fm2(Component, Process, Trajectory { properties: [shape: Circular, final: true] })` |
| Permeability | `Fm2(Channel, Interface, Gradient)` |
| Processor | `Fm2(Process, Structure, Information) \| V + R` |
| Propagation | `Fm2(Cascade, Duplication, Network)` |
| StratifiedDissipation | `Fm2(Layer, Dissipation)` |
| TopologicalDefect | `Fm2(Incoherence, Invariant)` |

### Combos still in M2 (4) — to be moved to M1

Written as monoidal formulas in an older M2 "Combo" family; recorded technical debt (Appendix G, #6).

| Combo | Formula at HEAD |
|---|---|
| AbsorbingState | `St × A × F × It × D` |
| Inertia | `St × F × It × D` |
| Potentialization | `A × D × F \| _^ ; A × D × F \| _$` |
| TopologicalDefect | `St × A × It \| R + O` |
