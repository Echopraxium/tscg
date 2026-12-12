# TSCG HandOver — 2026-12-12 (evening): new extension M1_NetworkTechnology, extensionOntologies deleted

**Date**: 2026-12-12 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4). Pointers and Michel's decisions only; every number is a
*pointer to re-measure at HEAD*, not a fact.
**Follows**: `_02_housekeeping/2026_12_12/TSCG_HandOver_2026-12-12_M2-review_group-StItF.md` (its §3,
§5 and §6 stay valid; its §4.1 is updated below).

**HEAD at session start**: `c354e26`.
**Delivered**: mbox `TSCG_M1-NetworkTechnology_2026-12-12.mbox` (4 commits, this HandOver
included), to apply with `git am -3`; gate `--reasoner` PASS in the VM. Not yet pushed.

---

## 1. Load first — by name

- `head-over-memory`
- `tscg-ontology-diagnosis-pipeline`
- `tscg-m2-candidate-filter` (for m2:Link, §4)

Then read at HEAD: `ontology/M1_extensions/network_technology/M1_NetworkTechnology.jsonld` and its
README, `ontology/M1_CoreConcepts.jsonld` (m1:Topology, header), `ontology/M2_GenericConcepts.jsonld`
(Link, Relation).

---

## 2. What happened

### 2a. Decisions (Michel, 2026-12-12)

| Subject | Decision |
|---|---|
| robustness / clustering / diameter (layout) | declared as properties, **in an M1 extension, not Core** |
| Extension | **new `M1_NetworkTechnology`** (`m1:extension:network_technology:`); names network_science, Networking considered and set aside |
| Concept carrying layout | **NetworkArchitecture = `Fm1m2(NetworkTechnology, Network, ValueSpace)`**, ⊑ m2:DomainConceptCombo, m2:Network — a Network taken in the space of its possible configurations (m2:ValueSpace = the variety among which a design chooses) |
| Texts | comments of NetworkArchitecture, the domain class, the extension and the 3 properties approved by Michel |
| Property ranges | robustness `xsd:string`; clustering, diameter **`rdfs:Literal`** (qualitative or numeric — four values are numbers; with `xsd:string` the reasoner found the file inconsistent) |
| m1:Topology (Core) | loses layout; stays Fm2(Graph, Segmentation) ⊑ m2:Pattern (M1_CoreConcepts 2.39.0) |
| m1:extensionOntologies | **deleted** (option b): bare sub-keys, stale (13 for 16 extensions), derivable from the extensions themselves |

### 2b. Counters frozen (shown to Michel before `--update-golden`)
M1 files 17 → 18; M1 D1 1279 → 1191 (−24 declaration, −64 deletion); M1 G8 397 → 396.
All repairs; nothing moved.

---

## 3. Facts to remember

- An extension is registered in `check_M1.py` (`M1_FILES`); the validator and the gate find it by
  path (`ontology/M1_extensions/<domain>/M1_*.jsonld`). `TSCG_FileTree.md` is regenerated with
  `tscg_generate_filetree.py` (repo root) once the new files are tracked.
- `M1_Extensions_Summary.md` is not a registry (it summarises the NuclearReactorTypology
  contributions).
- Declaring a property can reveal a hidden defect: JSON numbers under a property of range
  `xsd:string` make the ontology inconsistent (Pellet explain gives the minimal cause).

---

## 4. Open — resume here

1. **Remaining bare keys of `layout`** (now in NetworkArchitecture): `formation` (5), `formula` (4,
   shared with other ValueSpaces), `degree`, `degree_distribution`, `modularity`, singletons; and the
   phantom `m2:network_metrics` (WS-1 VOC-valuespace). Re-measure at HEAD.
2. **m2:Link** — alone with `St × It × F`; place it (cf. m2:Relation).
3. **Remaining collision groups (2)**: `A × St` (Resilience, Hierarchy, Invariant, Stase);
   `St × It × A` (Cluster, Polarity, Alignment).
4. Items 4 of the previous HandOver's §4.

## 5. Debts found this session (logged, not fixed)

- `M1_Extension_README_TEMPLATE.md` is stale (`m2:knowledgeField`, formulas with primitives
  `Fm1m2(<Domain>, A × S × F)` against SC-1).
- **M1_Optics** has no domain class ⊑ m1:Domain.
- Many extension combo formulas still carry primitives (`Fm1m2(Optics, St × F × It | Im)`…), against
  the Fm2 notation (SC-1).
- The deleted list's "proposed" entries, kept here: **M1_Philosophy** ("Philosophy / Ethics /
  Value Systems", needed for Magic Color Wheel) and **M1_PoliticalScience**.
- Possible lead (not discussed): Cartography uses the SC-3 `m3:Facet` mechanism (skos:ConceptScheme
  value-sets) — a candidate shape for VOC-traits / closed ValueSpaces such as layout.

## 6. Guardrails (unchanged)
Michel decides wording and semantics; Claude brings inventory, impact, patches (one mbox,
`git am -3`); Claude never pushes; author Echopraxium, **no Claude trailer in commit messages**.
Re-measure golden values, never merge them; every counter that moves is shown before
`--update-golden`, with its reason. One question at a time ("un par un").
