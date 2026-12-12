# TSCG — M2 and M1 concepts changed since 2026-12-01

**Date**: 2026-12-12 · **Author**: Echopraxium with the collaboration of Claude AI
**Measured at**: HEAD `097df29f`, node-by-node comparison with `c8eface6` (last `main` commit before
2026-12-01, 2026-11-30). Dates = commits that touched each node. Ontology headers (versions,
changelogs) left out; purely mechanical changes listed apart. A *snapshot*: re-measure at HEAD.

---

## M2 — moved to M1 (9)
Action, Agent, Trigger (12-11) · Bifurcation, Duplication, Emergence, Hub, Substrate (12-10) ·
Topology (12-11, now m1:Topology = Fm2(Graph, Segmentation))

## M2 — removed (1)
- **Capacity** (12-10), replaced by the contract **Saturable**

## M2 — added
- Concepts: **Interface** (12-10) · **Graph** (12-11)
- Contracts: **Restorable** (12-09) · **Boundable**, **Pluggable**, **Saturable** (12-10) · **Agentive** (12-11)
- Family: **Thermodynamic** (12-09 → 12-11)
- Properties: `m2:perspective` (date not attributed: arrived through a merge) · `m2:characteristics` (12-12)

## M2 — changed in substance (formula, comment, parent…) — 36

| Date | Concepts |
|---|---|
| 12-05 | Workflow |
| 12-09 | Balance, Entropy, Memory, Stateful, TriadicBalance |
| 12-09 → 12-10 | Dissipation, Storage, Transducer |
| 12-10 | Channel, Composable, Layer, Modularity, Path, Segmentation, State, Transformation |
| 12-10 → 12-11 | Component, Context, Processor, Step, System |
| 12-10 + 12-12 | Process, Threshold |
| 12-11 | Activation, Environment, Event, Pattern, Role, Space, Triggerable, ValueSpace |
| 12-11 → 12-12 | Signal |
| 12-12 | Network |
| not attributed | Representation |

Plus the property `m2:isStereopsic` (`stereopsicInstances` recomputed 12-10, 12-11, 12-12).

## M2 — mechanical changes only (WS-1, 12-12: `value` → `schema:value`, `characteristics` → `m2:characteristics`)
Amplification, Convergence, Gradient, Regulation, Symmetry, Trajectory.

Family counters (`genericConceptCount` re-measured): Adaptive, Dynamic, Energetic (deprecated
12-09), Informational, Regulatory, Structural.

---

## M1_CoreConcepts — added
- From M2: the 9 moved concepts above.
- New: **Boundary**, **Filter**, `m1:boundedBy` (12-10), `m1:requiresSubstrate` (12-10).

## M1_CoreConcepts — changed

| Date | Concepts |
|---|---|
| 12-09 | ConstraintBalance, Hysteresis (= Fm2(Threshold, State, Trajectory)), Inertia |
| 12-10 + 12-12 | Oscillator (IRI repointed to m1:Bifurcation, then WS-1), Propagation |
| 12-11 → 12-12 | Topology (created, receives then loses `layout`) |
| 12-12, mechanical only | Narration, Permeability |

## M1 extensions
- **NetworkTechnology** (new, 12-12): NetworkTechnology, NetworkArchitecture, robustness, clustering, diameter.
- **Electronics**: Filter (12-10, formula and comment).
- **BusinessModeling**: CustomerSegment (12-10, comment).
- **Education**: LearnerModel (12-09), KnowledgeIntegration (12-10).
- **Mythology**: Gatekeeper (12-11).
- **SystemicModeling**: Principle_20 (12-10), Principle_14, 30, 31 (12-11) — `m2:mobilizes` IRIs
  repointed after the moves.

---

**Summary**: M2 lost 10 concepts (9 moved, 1 removed), gained 2 concepts, 5 contracts and a family;
36 M2 concepts changed in substance.
