# TSCG HandOver — 2026-12-12 (night): M2 review — group St × It × F (Network), WS-1 value / characteristics

**Date**: 2026-12-12 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4). Pointers and Michel's decisions only; every number is a
*pointer to re-measure at HEAD*, not a fact.
**Follows**: `_02_housekeeping/2026_12_11/TSCG_HandOver_2026-12-11_M2-review_group-StL.md` (its §3 facts,
§5 debts and §6 guardrails stay valid; its §4.1 is updated below).

**HEAD at session start**: `cbb58ac` (`origin/m2-review` at `ad34838`, fast-forwarded to main).
**Delivered**: mbox `TSCG_m2-review_group-StItF_2026-12-12.mbox` (6 commits on `m2-review`, this
HandOver included), to apply with `git am -3`; gate `--reasoner` PASS in the VM. Not yet merged.

---

## 1. Load first — by name

- `head-over-memory`
- `tscg-m2-candidate-filter` (retro-application on Network this session)
- `tscg-ontology-diagnosis-pipeline`

Then read at HEAD: `ontology/M2_GenericConcepts.jsonld` (Network, Graph, Link, Relation, the
`m2:characteristics` declaration, the concepts of the remaining groups, §4),
`ontology/M1_CoreConcepts.jsonld` (m1:Topology and its `layout` ValueSpace, m1:Propagation),
`ontology/docs/_01_Worksite/worksite.yaml` (WS-1 items).

---

## 2. What happened (branch `m2-review`, M2 16.59.0, M1_CoreConcepts 2.38.0)

### 2a. Decisions (Michel, 2026-12-11 night / 2026-12-12)

| Subject | Decision |
|---|---|
| m2:Network | **stays M2, ⊑ m2:Graph, formula `St × It × F \| R \| L`** — a Graph on which something circulates. Ss rejected (a metro's links carry no signs); Im rejected. Fm2(Graph, Channel) and Fm2(Graph, Resource) considered and set aside. |
| Network texts | comment with examples metro, food web, vascular, endocrine (hormones), power grid, financial market (transactions), interbank (money between banks kept), Internet; 9 `hasExample` lines "Domain — instance", neuroscience = action potentials and neurotransmitters |
| Network metadata | sphinxView removed; isStereopsic true; + Representability; semanticSignature structural_connectivity; family, perspective, polarity unchanged |
| Network's `topology` ValueSpace | **moved to m1:Topology, renamed `layout`** (option c, whole) |
| m1:Propagation | Network's role: "a graph whose relations carry a flow, It characterising what transits — here the copied entity"; It = the nature of what transits in the flow along the relations; `uniqueContribution` removed from the Network entry |
| bare key `value` (possible values) | **→ `schema:value`** in all 96 possible values (Michel: a possible value is a value the attribute takes) |
| bare key `characteristics` | **declared `m2:characteristics`** (DatatypeProperty, xsd:string, Michel's comment), 58 keys; kept as one free-text string per value |
| Named traits | **later**, WS-1 item `VOC-traits` (traits namable / groupable by keyword or tag: SKOS trait scheme, `m2:hasTrait`) |
| ValueSpace vocabulary | WS-1 item `VOC-valuespace` (6 phantom predicates) |

### 2b. Counters frozen (shown to Michel before `--update-golden`)
M2 D1 1207 → 1030, M1 D1 1262 → 1279, G8 M2 135 → 134, M1 396 → 397. Net over M1 + M2: 163 bare
keys repaired, 65 **moved** (the layout ValueSpace) with the phantom `m2:network_metrics`.
Collision groups 3 → **2 (7 concepts)**.

---

## 3. Facts to remember

- **`tscg_validator.py` reads HEAD by default** (`--source head`); the gate passes `--source local`.
  To measure a working-copy change, use `--source local` (an early measurement this session was
  wrong for that reason; the "D1 blind spot on m2:hasAttribute" it suggested does not exist).
- `check_M1` 1.9.1 reads possible values from `schema:value` (GCC012 / DCC012): a possible value
  written with the bare key `value` is no longer recognised.
- The numeric `value` of an `m2:specialCase` (M2) is not a possible value and was left as is.

---

## 4. Open — resume here

1. **Remaining bare keys of `layout`** (m1:Topology) — one by one, Michel decides each meaning.
   Re-measure at HEAD; next proposed: `robustness`, `clustering`, `diameter` (network metrics,
   only in layout), then `formation`, `formula` (shared with other ValueSpaces), `degree`,
   `degree_distribution`, `modularity`, and the singletons.
2. **m2:Link** — alone with `St × It × F` (no longer a collision); place it (cf. m2:Relation).
3. **Remaining collision groups (2)** — measure at HEAD:
   - `A × St`: Resilience, Hierarchy, Invariant, Stase.
   - `St × It × A`: Cluster, Polarity, Alignment.
4. Items 2–4 of the 2026-12-11 HandOver's §4 (Michel's reading of drafted texts, now also Network;
   Agent-as-nature texts; the other review axes).

## 5. Debts found this session (logged, not fixed)

- **8 `uniqueContribution`** bare keys left in M1_CoreConcepts `parentGenericConcepts` (one removed).
- m1:Propagation copies **Cascade `S × I × A × D × F`** and **Duplication `S × I × F × D | V`**
  (old S / I notation) in its `parentGenericConcepts`.
- **`m2:Flow`** cited by M0_BloodPressureControl but absent from M2.
- M0 strings for the M0 remodelling: CellSignalingModes `m2:Network` with `S⊗I⊗F`;
  NuclearReactorsTypology "m2:Network (global reactor fleet …)".
- The `layout` ValueSpace mixes connectivity statistics (scale-free, small-world, random) with
  shapes (star, ring, lattice…), while m1:Topology is defined as "a graph divided into connected
  domains" — Michel chose to move it whole; to revisit with VOC-traits / the layout keys.
- `validator/tests/test_shacl_runner.py::test_bare_S_in_formula_is_one_result` fails, identically
  at `cbb58ac` (pre-existing).

## 6. Guardrails (unchanged)
Michel decides wording and semantics; Claude brings inventory, impact, patches (one mbox,
`git am -3`); Claude never pushes; author Echopraxium, **no Claude trailer in commit messages**.
Re-measure golden values, never merge them; every counter that moves is shown before
`--update-golden`, with its reason. One question at a time ("un par un").
