# TSCG HandOver — 2026-12-11: M2 review — groups St × It × D, D × It, F × It (merged)

**Date**: 2026-12-11 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4). Pointers and Michel's decisions only; every number is a
*pointer to re-measure at HEAD*, not a fact.
**Follows**: `_02_housekeeping/2026_12_10/TSCG_HandOver_2026-12-10_SC-9_prototype-Filter-Interface.md`
(§3b direction, §3c afternoon decisions, §4 debts, §5 guardrails — all still valid) and the section
"Review decisions" of `_02_housekeeping/2026_12_10/TSCG_M2_Inventory_2026-12-10.md`.

**HEAD at session start**: `3156b2e3` (`m2-review` at `f7a353a9`, not merged).
**HEAD at handover**: `6bcbcf5d` — `main` holds the whole review so far: M2_GenericConcepts
16.57.0, M1_CoreConcepts 2.36.0, M0_Common 1.11.0. `origin/m2-review` was left at `370b7886`
(the D × It lot); bring it level with `main` before the next lot (`git merge --ff-only main`).

---

## 1. Load first — by name

- `head-over-memory`
- `tscg-m2-candidate-filter` — every review decision is a retro-application of its Test 1.
- `tscg-ontology-diagnosis-pipeline` — every lot touches ontology files and the gate.

Then read at HEAD: `ontology/M2_GenericConcepts.jsonld` (the concepts of the remaining groups,
§4), `ontology/M1_CoreConcepts.jsonld` (the combos created by the review),
`ontology/toolchain/grammars/Fm2_notation.ebnf` (arguments, blocks),
`ontology/M3_GrammarFoundation.jsonld` (SpecialElements: `_1`, `_0`, `_{}`, `_*`).

---

## 2. What happened (all merged into main)

Measured between `2a18b5b7` (before the review) and `6bcbcf5d`: normalized collision groups
10 (32 concepts) → **4 (11 concepts)**; GenericConcepts 83 → 74; ConceptContracts 7 → 9; 8 new
M1_CoreConcepts combos; concepts flagged stereopsic 44 → 54. Every lot: GATE PASS, reasoner on the
changed files, M0 sweep unchanged (44 files, 1 not PASSED: `M0_Yggdrasil` ERROR, pre-existing at
`origin/main`).

| Lot | M2 | Mbox (delivered) | Gate |
|---|---|---|---|
| group St × It × D | 16.55.0 | `TSCG_m2-review_group-StItD_2026-12-10.mbox` (4 commits) | M2 D1 1238 → 1233 |
| group D × It | 16.56.0 | `TSCG_m2-review_group-DIt_2026-12-11.mbox` (5 commits) | M2 D1 1233 → 1210, G8 140 → 135 |
| group F × It | 16.57.0 | `TSCG_m2-review_group-FIt_2026-12-11.mbox` (1 commit) | no counter moved |

Merges: `293297e2` (afternoon lot + St × It × D + D × It), `6bcbcf5d` (F × It).

### 2a. Group St × It × D (Michel, 2026-12-10 evening)

| Concept | Before | Decision | Parent |
|---|---|---|---|
| m2:Modularity | St × It | **St × It \| Im** | GenericConcept |
| m2:Emergence | It × St × D | **m1:Emergence = Fm2(System, Environment, Synergy)** | m2:Process |
| m2:Segmentation | St × It × D | **St × It \| O \| K** — the partition itself, no D | GenericConcept |
| m2:Transformation | D × St × It | **D × St × It \| O + V \| T** | GenericConcept, Triggerable |
| m2:Path | St × It × D | **St × It × D \| R \| L** | GenericConcept |
| m2:Step | St × It × D, dual | **St × It × D \| O \| T \| L**; polarity → neutral (the dual was a perspective) | m2:Node, Composable |
| m2:Layer | St × It × A \| R, territory | **St × It × A \| R + Im \| L**; perspective dual (strata are also views) | **m2:Context** (Michel: "Layer est une Perspective/View") |
| m2:Context | ⊑ GenericConcept + Environment | redundant parent dropped | m2:Environment |

### 2b. Group D × It (Michel, 2026-12-11)

| Concept | Before | Decision | Parent |
|---|---|---|---|
| m2:Event | D × It | **D × It \| L \| T** — near a triggering condition (L, as in Threshold), at an instant | GenericConcept, Triggerable |
| m2:Trigger | D × It | **m1:Trigger = Fm2(Signal, Threshold, Constraint)** — what sets an Event off; both poles | **m2:Activation** |
| m2:Activation | pole `_$` "Inhibition" | pole renamed **Deactivation** (symmetric, more generic); Inhibition = skos:altLabel | GenericConcept |
| m2:Action | D × It, dual | **m1:Action = Fm2(Agent, State)** — a change of state variables (own or environment's) ascribed to an Agent; without an actor, a Process / Transformation; atomic as a Composable leaf | m2:Process |
| m2:Agent | St × It × D \| K, ⊑ Component | **m1:Agent = Fm2(System, Role)** — "a Role transmutes a System into an Agent": agency is a role, not a nature | **m2:System** |
| m2:Role | Ss \| K, map | **D \| Im + O \| Ss \| K \| T** — prescribed behaviour (repertoire of Triggers and Actions), conferred / withdrawn (D), shared convention (Im), observation needed (O), term of office (T); may be conferred by a third party or by the system itself (homeostasis, set of rules); perspective dual | **m2:Behavior** |
| m2:Agentive | — | **new ConceptContract**: can change state variables, its own or its environment's; active suffix (-able is passive, "Actionable" = the opposite); altLabels Acting, Operative; conferred by a Role; no implementer yet | ConceptContract |

Path of the Action discussion (for the record): Fm2(Process, System, Environment) → Fm2(Process,
State, Agent) → Fm2(System, State, Agent) → Fm2(System, State, Role, Agent) → "the system
temporarily provides a Contract" → Role confers Agentive → Agent = Fm2(System, Role), Action =
Fm2(Agent, State). Claude's reservation (intrinsic agency: a bacterium) settled by Michel: the
role may be self-conferred, by homeostasis or by a set of rules.

### 2c. Group F × It (Michel, 2026-12-11)

| Concept | Before | Decision |
|---|---|---|
| m2:System | St × It × D × F, territory | **St × It × D \| O + Im \| T \| L** — no F (a system does not necessarily carry flows); observable, organised by shared conventions, lasting, located; perspective dual; does **not** implement Boundable (the boundary is L) |
| m2:Environment | F × It, territory | **A × St × It × F × D \| O + Im \| T \| L** — the suprasystem containing the system (m0:partOf in an instance), coupled to it by flows (F), exerting a pressure on it (A); the only concept with the five Gt primitives; perspective dual |
| m2:Signal | It × F | **It × F \| Ss \| T** — coded meaning, propagation in time |

Rejected on the way: System = `A × St × It × F × D | O | T | L` (first proposal), then
`St × It × D | O | T | L` (= Step's formula, collision); Environment with `| _*`
(StereopsisUniversalSet is the pseudo-absorbent of `|`: the whole formula would collapse to `_*`,
the degenerate Borges 1:1 limit).

---

## 3. Corrections and facts to remember

- **Commit trailers**: the repository refuses `Co-Authored-By: Claude…` / `Claude-Session:` lines
  (`CLAUDE.md`, Authorship; `.githooks` checks `git commit` and `git am`). Never add them, whatever
  the session tooling suggests. The first two mboxes of this session had to be regenerated.
- **Fm2 arguments may be M1 combos** (`Fm2_notation.ebnf`: "a named concept (M2 GenericConcept,
  M1 combo…)"). First use: `m1:Action = Fm2(Agent, State)`. This answers the open question of
  2026-12-10.
- **A block on an argument** binds properties of that argument, but `check_M1` GCC012 requires
  the property to be an `m2:hasAttribute` label of the argument with a declared value. Hence the
  formal link Role → Agentive (`Role { properties: [confers: Agentive] }`) waits for the M2
  attribute-vocabulary lot; meanwhile it is stated in text, and at M0 a ScaleModelPart may carry
  `m0:prototype: [m2:System, m2:Agentive]`.
- **`m2:isStereopsic` is now derived from the formula** (a `|` or a Gs primitive, per the
  property's own definition) on every concept, and `stereopsicInstances` is recomputed with it.
- `run_all_layers.py --reasoner` is to be run even when no instance changed: instances import M2,
  so an M2 change can break them (Michel, 2026-12-11).
- `main` is protected ("changes must be made through a pull request"); Michel's pushes bypass the
  rule as an administrator. Whether future lots go through a PR is Michel's call.

---

## 4. Open — resume here

1. **Remaining collision groups (4)** — measure at HEAD before starting:
   - `A × St`: Resilience, Hierarchy, Invariant, Stase
   - `St × It × F`: Network, Link
   - `St | L`: Topology, Space (proposed next: the smallest)
   - `St × It × A`: Cluster, Polarity, Alignment
2. **Michel's reading of the texts Claude drafted** (all merged): comments of every revised
   concept; m1:Emergence / Agent / Action / Trigger (comment, emergentProperty, examples);
   m2:Agentive; the afternoon texts of 2026-12-10 (4 combos, Saturable, parent of m1:Duplication).
3. **Agent in M2 vs Role**: m1:Agent is now a role-holding System. Texts still reading agency as a
   nature or naming Agent as an M2 concept (found at `6bcbcf5d`): m2:Scope (Autonomy as
   "GenericConceptCombo(Agent, Scope)"), m2:Context (`vs_Observer`: "the agent performing
   observation"), m2:Processor ("transformation agent"), m2:Node example "Agent in multi-agent
   system". To review with Michel; none is a formal reference.
4. Then, per §3b of the 2026-12-10 HandOver: the other review axes (declared vocabulary,
   self-evaluation markers), then M0 instance by instance toward the canonical format.

## 5. Debts found this session (logged, not fixed)

- Worksite **SC-6b** (in `worksite.yaml`): Gatekeeper (Mythology) — bare block
  `m1:GenericConceptComboStructure` (4 bare keys, a mis-encoded ⊗) → an Fm2 signature (candidate
  Fm2(Filter, Agent)).
- **WS-13 L1 / L4** (`m1:Interface = Fm2(Boundary, Mediator, Code)`, `m1:Component =
  Fm2(System, Interface, Role, Convergence)`, remove m2:Interoperability / m2:Component) are
  probably superseded by the review (Interface and Component stay M2, Boundary is M1): to mark.
- Contracts without implementer: Agentive, Saturable, Pluggable.
- Copied formulas of revised concepts left in instances and pages (Layer, Agent, Signal…) and
  copied tensor formulas (SC-9); READMEs, the generated `index.html` and the UserGuide
  StroboscopicYinYang workflow sample still cite m2:Emergence / m2:Trigger.
- Layer `eagleView.dimensionSemantics` lacks Im and L; Step `sphinxView` stale (attribute-vocabulary
  lot). Content of the removed nodes (Action's atomicity / granularity / triggerSource,
  Emergence's eagleView) not carried over — in git history at `2a18b5b7` / `293297e2^`.
- Idea: a gate check deriving `m2:isStereopsic` from the formula instead of hand entry.

## 6. Guardrails (unchanged)
Michel decides wording and semantics; Claude brings inventory, impact, patches (one mbox,
`git am -3`); Claude never pushes; author Echopraxium, **no Claude trailer in commit messages**.
Re-measure golden values, never merge them; every counter that moves is shown before
`--update-golden`, with its reason. One question at a time ("un par un").
