# M2 review — groups St × It × D (2026-12-10) and D × It (2026-12-11)

**Author**: Echopraxium with the collaboration of Claude AI
**Follows**: `TSCG_HandOver_2026-12-10_SC-9_prototype-Filter-Interface.md` §3c and the "Review decisions" of `TSCG_M2_Inventory_2026-12-10.md` (still valid).
**Branch**: `m2-review` (pointers, re-measure at HEAD). `origin/m2-review` = `f7a353a9` as of 2026-12-11 15:20 — **neither patch below is pushed yet**. Apply in order:
1. `TSCG_m2-review_group-StItD_2026-12-10.mbox` — 4 commits on `f7a353a9` (M2 16.55.0, M1 2.35.0).
2. `TSCG_m2-review_group-DIt_2026-12-11.mbox` — 5 commits on top of (1) (M2 16.56.0, M1 2.36.0, M1_Mythology 1.13.1, worksite SC-6b). `git am -3` checked on a clean base; GATE: PASS (`--no-reasoner`), 23 changed files reasoner PASSED, M0 sweep unchanged (Yggdrasil ERROR pre-existing at origin/main).

## Group St × It × D — decisions (Michel, 2026-12-10)

| Concept | Before | Decision | Parent |
|---|---|---|---|
| m2:Modularity | St × It | **St × It \| Im** | GenericConcept |
| m2:Emergence | It × St × D | **m1:Emergence = Fm2(System, Environment, Synergy)** | **m2:Process** |
| m2:Segmentation | St × It × D | **St × It \| O \| K** — the partition itself, no D | GenericConcept |
| m2:Transformation | D × St × It | **D × St × It \| O + V \| T** | GenericConcept, Triggerable |
| m2:Path | St × It × D | **St × It × D \| R \| L** | GenericConcept |
| m2:Step | St × It × D, dual | **St × It × D \| O \| T \| L**; polarity → neutral | m2:Node, Composable |
| m2:Layer | St × It × A \| R, territory | **St × It × A \| R + Im \| L**; perspective dual (strata are also views) | **m2:Context** |
| m2:Context | ⊑ GenericConcept + Environment | redundant parent dropped | m2:Environment |

Gate: M2 D1 1238 → 1233 (Emergence eagleView −3, Step polarityDescription −2).

## Group D × It — decisions (Michel, 2026-12-11)

| Concept | Before | Decision | Parent |
|---|---|---|---|
| m2:Event | D × It | **D × It \| L \| T** — near a triggering condition (L as in Threshold), at an instant | GenericConcept, Triggerable |
| m2:Trigger | D × It | **m1:Trigger = Fm2(Signal, Threshold, Constraint)** — what sets an Event off; both poles (activating and deactivating are triggering conditions) | **m2:Activation** |
| m2:Activation | pole `_$` "Inhibition" | pole renamed **Deactivation** (symmetric, more generic); Inhibition = skos:altLabel | GenericConcept |
| m2:Action | D × It, dual | **m1:Action = Fm2(Agent, State)** — a change of state variables (own or environment's) ascribed to an Agent; no actor → Process/Transformation; atomic as a Composable leaf | **m2:Process** |
| m2:Agent | St × It × D \| K, ⊑ Component | **m1:Agent = Fm2(System, Role)** — "a Role transmutes a System into an Agent"; agency is a role, not a nature | **m2:System** |
| m2:Role | Ss \| K, map | **D \| Im + O \| Ss \| K \| T** (Michel wrote `Im + D + O`): conferred/withdrawn (D), shared convention → contextual (Im), observation needed to exercise it (O), symbolic position (Ss), known repertoire of Triggers and Actions (K), term of office (T); may be conferred by a third party or by the system itself (homeostasis, set of rules); perspective dual | **m2:Behavior** |
| m2:Agentive | — | **new ConceptContract** "can change state variables, its own or its environment's"; active suffix (-able is passive: "Actionable" = the opposite); altLabels Acting, Operative; conferred by a Role; no implementer yet | ConceptContract |

Discussion path for Action (Michel): Fm2(Process, System, Environment) → Fm2(Process, State, Agent) → Fm2(System, State, Agent) → Fm2(System, State, Role, Agent) → "the system temporarily provides a Contract" → Role confers Agentive → Agent = Fm2(System, Role), Action = Fm2(Agent, State). Reservation raised by Claude (intrinsic agency: a bacterium, an organism) settled by Michel: the role may be self-conferred, by homeostasis or by a set of rules.

Link Role → Agentive: text only for now; target form `Role { properties: [confers: Agentive] }` (Fm2 block) needs an attribute on Role → M2 attribute-vocabulary lot. At M0: a ScaleModelPart with `m0:prototype: [m2:System, m2:Agentive]`.

Gate: M2 D1 1233 → 1210 (bare keys of Action 12, Agent 8, Trigger 3), G8 140 → 135 (m2:atomicity, m2:granularity, m2:triggerSource, m2:triggeringProperty — Action only — and the m2:Agent key of Processor's distinctFrom, removed).

Collision groups left: **5** — A × St (Resilience, Hierarchy, Invariant, Stase) · St × It × F (Network, Link) · St \| L (Topology, Space) · F × It (Environment, Signal) · St × It × A (Cluster, Polarity, Alignment).

## Done by Claude (to review before merge)
- All texts drafted: comments of the revised concepts, m1:Emergence / Agent / Action / Trigger (comment, emergentProperty, examples), m2:Agentive (comment, capabilities, examples), Role comment.
- `m2:isStereopsic` derived from the formula (| or a Gs primitive) everywhere; stereopsicInstances recomputed.

## Answered
- An Fm2 may take an M1 combo as argument (`Fm2_notation.ebnf`: "a named concept (M2 GenericConcept, M1 combo…)"); m1:Action = Fm2(Agent, State) is the first.

## Debts noted (not fixed)
- Worksite **SC-6b** (logged in the D × It patch): Gatekeeper (Mythology) bare block m1:GenericConceptComboStructure → Fm2 signature (candidate Fm2(Filter, Agent)).
- WS-13 L1/L4 (m1:Interface = Fm2(Boundary, Mediator, Code); m1:Component = Fm2(System, Interface, Role, Convergence); remove m2:Interoperability / m2:Component) are probably superseded by the review — to mark.
- m2:Agentive has no implementer; Saturable, Pluggable neither.
- Copied formulas of revised concepts in instances/pages (Layer, Agent…); copied tensor formulas (SC-9); READMEs, generated index.html, UserGuide StroboscopicYinYang workflow sample still cite m2:Emergence / m2:Trigger.
- Layer eagleView.dimensionSemantics lacks Im and L; Step sphinxView stale (attribute-vocabulary lot).
- Idea: derive m2:isStereopsic from the formula in the gate.

## Next
Michel: apply both mboxes, gate, push. Then the remaining 5 groups.
