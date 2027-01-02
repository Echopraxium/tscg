## Appendix C — GenericConcepts Catalogue

*Generated from HEAD `af5b88af` by `gen_appendix_C.py`; regenerate before publication.*

A GenericConcept is a concept described by a structural-grammar formula (§3.1). Formulas are given as they stand at HEAD, while the reviews WS-3 (Gs) and WS-17 (the marks of `**`) are under way (§3.6): many were written before the Stereopsis monoid and the law of external composition.


### Structural (21)

| Concept | Formula |
|---|---|
| Channel | `St × F \| Ss` |
| Coherence | `A × St × It \| R + O \| _< ; A × St × It \| R + O \| _>` |
| Component | `St × It \| Im \| L \| K` |
| Composition | `St × It × A \| L**_< ; St × It × A \| L**_>` |
| Graph | `St × It \| R \| L` |
| Hierarchy | `A × St × D \| O + E \| L` |
| Identity | `St × It × A \| V + E` |
| Interoperability | `St × It × F \| V + E` |
| Invariant | `St × It \| V \| K \| _><` |
| Layer | `St × It × A \| R + Im \| L` |
| Modularity | `St × It \| Im` |
| Network | `St × It × F \| R \| L` |
| Node | `St × It \| L` |
| Path | `St × It × D \| R \| L` |
| Polarity | `St × It × A` |
| Segmentation | `St × It \| O \| K` |
| Stase | `St × It × A \| T \| _><` |
| State | `St × It × D \| T` |
| Step | `St × It × D \| O \| T \| L` |
| Symmetry | `St` |
| Workflow | `St × D × F \| R + V` |

### Dynamic (14)

| Concept | Formula |
|---|---|
| Alignment | `A × It × D \| V + O \| L \| T` |
| Amplification | `F × D × It \| R + O \| _< ; F × D × It \| R + O \| _>` |
| Behavior | `St × D × F` |
| Convergence | `A × F × D \| T ; A**_> × F × D \| T` |
| Event | `D × It \| L \| T` |
| FeedbackLoop | `m2:Process × m2:Alignment × m2:Homeostasis` |
| Fusion | `St × D \| _< ; St × D \| _>` |
| Modelisation | `D × F × It \| R + V + E` |
| Process | `D × F \| T` |
| Processor | `St × It × F × D \| T` |
| Synergy | `It × D \| _< ; It × D \| _>` |
| Trajectory | `A × D × F` |
| Transformation | `D × St × It \| O + V \| T` |
| Tropism | `A × St × D × F` |

### Regulatory (9)

| Concept | Formula |
|---|---|
| Activation | `A × D \| _< ; A × D \| _>` |
| Balance | `A × St × F \| _<>` |
| Constraint | `St × A × D \| O + V` |
| Homeostasis | `A × St × F \| L**_<` |
| Regulation | `A × D × F \| T \| L**_< \| K` |
| Scope | `St × It × A \| R + V` |
| Threshold | `A × It × D \| L` |
| Trade-off | `A × It × F` |
| TriadicBalance | `A × F × D \| _<>` |

### Informational (8)

| Concept | Formula |
|---|---|
| Code | `It × Ss` |
| Coding | `It × St × D \| _< ; It × St × D \| _>` |
| Language | `Ss × F \| K` |
| Pattern | `St × It × A \| K \| _< ; St × It × A \| K \| _>` |
| Representation | `It × St \| R \| Ss` |
| Signal | `It × F \| Ss \| T` |
| Signature | `It × Ss \| V` |
| ValueSpace | `It \| V + O + R + Im` |

### Ontological (8)

| Concept | Formula |
|---|---|
| Cluster | `A × It \| R + V \| K \| Ss` |
| Environment | `A × St × It × F × D \| O + Im \| T \| L` |
| Gradient | `F × T  or  It × T` |
| Imbrication | `St × St` |
| Observer | `It × A \| O + Im \| K` |
| Resource | `F × It \| R` |
| Space | `St \| R \| L` |
| System | `St × It × D \| O + Im \| T \| L` |

### Relational (5)

| Concept | Formula |
|---|---|
| Interface | `St × It \| Im \| Ss` |
| Link | `It × St \| Ss \| Im \| L` |
| Mediator | `F**_> × F**_< × It \| Ss` |
| Relation | `It × St \| Ss \| L` |
| Role | `D \| Im + O \| Ss \| K \| T` |

### Thermodynamic (5)

| Concept | Formula |
|---|---|
| Dissipation | `D × F \| T \| _>` |
| Entropy | `F × It × D \| T \| _< ; F × It × D \| T \| _>` |
| Memory | `It × St \| R + Im \| Ss \| T` |
| Storage | `St × F \| T \| _(.)` |
| Transducer | `St × It × F × D \| T**_<>` |

### Adaptive (2)

| Concept | Formula |
|---|---|
| Adaptation | `It × F × D` |
| Resilience | `St × It × A × D × F \| E \| T` |

### Teleonomic (1)

| Concept | Formula |
|---|---|
| Self-Organization | `A × St × It × F × D \| T \| _>` |

*Total: 73 atomic GenericConcepts in 9 families.*


### M1 GenericConceptCombos (25)

Named by the producing function Fm2 in `M1_CoreConcepts` (§2.6).

| Combo | Fm2 signature |
|---|---|
| AbsorbingState | `Fm2(Stase, Entropy)` |
| Action | `Fm2(Agent, State)` |
| Agent | `Fm2(System, Role)` |
| Bifurcation | `Fm2(Trajectory, Threshold, Polarity)` |
| Boundary | `Fm2(Identity, Space)` |
| ButterflyEffect | `Fm2(Amplification, Trajectory { properties: [shape: Chaotic, final: true] })` |
| Cascade | `Fm2(Process, Step, Trajectory)` |
| CascadeAmplification | `Fm2(Cascade, Amplification)` |
| ConstraintBalance | `Fm2(TriadicBalance, Constraint)` |
| Duplication | `Fm2(Process, Identity)` |
| Emergence | `Fm2(System, Environment, Synergy)` |
| Filter | `Fm2(Interface, Constraint)` |
| Hub | `Fm2(Node, Convergence)` |
| Hysteresis | `Fm2(Threshold, State, Trajectory { properties: [shape: Piecewise] })` |
| Inertia | `Fm2(Storage, Entropy)` |
| LocalActivationLateralInhibition | `Fm2(Amplification, Regulation { constraints: [range(Amplification.F) << range(F)] })` |
| Narration | `Fm2(Transformation, Representation, Relation)` |
| Oscillator | `Fm2(Component, Process, Trajectory { properties: [shape: Circular, final: true] })` |
| Permeability | `Fm2(Channel, Interface, Gradient)` |
| Propagation | `Fm2(Cascade, Duplication, Network)` |
| StratifiedDissipation | `Fm2(Layer, Dissipation)` |
| Substrate | `Fm2(Resource, Role)` |
| TopologicalDefect | `Fm2(Incoherence, Invariant)` |
| Topology | `Fm2(Graph, Segmentation)` |
| Trigger | `Fm2(Signal, Threshold, Constraint)` |
