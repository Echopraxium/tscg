# TSCG HandOver — 2026-12-11 (evening): M2 review — group St | L, new m2:Graph (merged)

**Date**: 2026-12-11 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4). Pointers and Michel's decisions only; every number is a
*pointer to re-measure at HEAD*, not a fact.
**Follows**: `_02_housekeeping/2026_12_11/TSCG_HandOver_2026-12-11_M2-review_groups.md` (its §3 facts,
§5 debts and §6 guardrails stay valid; its §4.1 is updated below).

**HEAD at session start**: `b7e5071` (`origin/m2-review` at `6bcbcf5`).
**HEAD at handover**: `3221e7e` — merge of `m2-review`: M2_GenericConcepts 16.58.0,
M1_CoreConcepts 2.37.0, M1_SystemicModeling 1.11.1. `origin/m2-review` is at `ad34838`, one merge
commit behind `main`: `git merge --ff-only main` before the next lot.

---

## 1. Load first — by name

- `head-over-memory`
- `tscg-m2-candidate-filter` — used in full this session (m2:Graph), as a retro-application elsewhere.
- `tscg-ontology-diagnosis-pipeline`

Then read at HEAD: `ontology/M2_GenericConcepts.jsonld` (Network, Link, Graph, Space and the
concepts of the remaining groups, §4), `ontology/M1_CoreConcepts.jsonld` (m1:Topology),
`ontology/M3_OdinsWisdom.jsonld` (node L, §3).

---

## 2. What happened (merged into main, `3221e7e`)

Mbox `TSCG_m2-review_group-StL_2026-12-11.mbox` (4 commits), applied with `git am -3`, gate run by
Michel: GATE PASS, 9 changed files PASSED by the reasoner, M0 sweep unchanged (44, 1 not PASSED:
`M0_Yggdrasil` ERROR, pre-existing). Moved counter: M2 D1 1210 → 1207 (the 3 bare keys of
Topology's eagleView, removed with the node), frozen. Normalized collision groups 4 → **3 (9 concepts)**;
GenericConcepts stay 74 (Topology out, Graph in).

### 2a. Decisions (Michel, 2026-12-11 evening)

| Concept | Before | Decision | Parent |
|---|---|---|---|
| (M3 primitive L) | — | **read as "located / situated"** in this group, as in System, Environment, Event | — |
| m2:Space | St \| L, territory | **St \| R \| L** — located, and can be mapped; perspective **dual** (a space can be virtualised); example "Monoidal category" removed | GenericConcept |
| m2:Graph | — | **new M2: St × It \| R \| L** — distinguishable elements located relative to one another, linked, representable; perspective dual, neutral, family Structural | **m2:Space** |
| m2:Topology | St \| L | **m1:Topology = Fm2(Graph, Segmentation)** — a graph divided into connected domains (network topology types, subnets / VLANs, metro zones, communities) | **m2:Pattern** |

Path of the Topology discussion (for the record): Fm2(Space, Invariant) ⊑ Invariant (first choice)
→ Michel: topology concerns a *form* in geometry, and computing speaks of *network topology*;
"Invariant has no meaning for computer networks", "a graph can delimit domains" → Fm2(Graph,
Segmentation) ⊑ Pattern (topology types are recurring, reusable motifs). The shape / continuous-
deformation sense is therefore out of m1:Topology.

Candidate filter for m2:Graph: Test 1 — Fm2(Node, Relation) rejected by Michel (R not covered;
Relation's formula ill-formed); Test 2 — 10 domains in 4 families (chemistry, biology, sociology,
transport, computing, mathematics, linguistics, narrative, Michel's additions: algorithm workflow,
finite state machines); Test 3 — new combination between Node (`St × It | L`) and Path
(`St × It × D | R | L`). Parents rejected on the way: Composition (an operation with poles),
Segmentation (a partition has no edges).

### 2b. Debts repaired in the same lot (Michel: "mettre à jour ce qui peut être facilement changé")
Space hasDominantM3 Information → Representability; texts Context / ValueSpace `vs_Space`, Pattern
`vs_Topology`; family counts re-measured from `m2:hasFamily` (Structural 22, Regulatory 9,
Informational 8, Relational 5, Thermodynamic gets 5).

---

## 3. Facts to remember

- **L reading vs M3 text**: at HEAD, `m3:odins_wisdom.typeL` defines L as convergence
  discrimination ("Converging?", Wiener/Ashby; "Origin" rejected as spatial) and its
  `m3:formula_role` says "St | L = topology". The M2 review now reads L as located (System,
  Environment, Event, Space, Graph, Path, Node…). The M3 node must be rewritten — Michel's wording,
  a separate M3 lot.
- **Michel: all M0 will have to be remodelled anyway** (2026-12-11). Consequence agreed for the rest
  of the review: in M0, repoint IRIs only (so that instances stay valid and reasoned); semantic
  misfits and copied formulas are logged as input for the M0 remodelling, not fixed one by one.
- `git am -3`: the three-way fallback only matters if the target branch moved; harmless otherwise.

---

## 4. Open — resume here

1. **Remaining collision groups (3)** — measure at HEAD before starting:
   - `St × It × F`: Network, Link — **next**. Michel's intent: **m2:Network ⊑ m2:Graph** (a graph
     on which something flows); Link to place (a concrete connection carrying flows; cf. m2:Relation).
   - `A × St`: Resilience, Hierarchy, Invariant, Stase (m1:TopologicalDefect = Fm2(Incoherence,
     Invariant) uses Invariant).
   - `St × It × A`: Cluster, Polarity, Alignment.
2. Items 2–4 of the previous HandOver's §4 (Michel's reading of drafted texts — now also m2:Graph,
   m1:Topology, Space; Agent-as-nature texts; then the other review axes).

## 5. Debts found this session (logged, not fixed)

- **M3 node L**: definition and `formula_role` against the "located" reading (§3).
- **m2:Relation = `St × Ss`**: ill-formed (× is intra-Gt, Ss is Gs).
- **Combo family** `m2:genericConceptCount` 8 while M2 holds no combo; **`m2:progress`**
  (`genericConceptsDefined` 92) stale — meaning to settle.
- **M1_CoreConcepts** copies Constraint's formula as `St | L` (HEAD: `St × A × D | O + V`), in
  Permeability `vs_Constraint` and ConstraintBalance `parentGenericConcepts`.
- **M0 usages of m1:Topology in the dropped "shape" sense**: ColorSynthesis RGB ("compact, connected,
  simply-connected"), HSL ("cylindrical topology"), Ptoe ("2D grid topology") — for the M0
  remodelling. `M1_Mythology_README.md` still cites `m2:Space (S⊗I)`.
- Idea: m2:Workflow and finite state machines read as graphs with dynamics (like Path = Graph + D):
  a possible `⊑ m2:Graph` to examine with their own review.

## 6. Guardrails (unchanged)
Michel decides wording and semantics; Claude brings inventory, impact, patches (one mbox,
`git am -3`); Claude never pushes; author Echopraxium, **no Claude trailer in commit messages**.
Re-measure golden values, never merge them; every counter that moves is shown before
`--update-golden`, with its reason. One question at a time ("un par un").
