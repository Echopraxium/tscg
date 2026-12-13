# TSCG HandOver — consolidated state (2026-12-12, evening)

**Date**: 2026-12-12 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4), **consolidated**: it gathers what is still open in the
chain of HandOvers of 2026-12-01 → 2026-12-12, so that one document is enough to resume.
Every item was re-checked at HEAD `097df29f` (2026-12-12); items found done are left out.
**Updated 2026-12-12 late evening**: layout bare keys done (M1_NetworkTechnology 1.1.0, M2 16.60.0
with `m2:formula`; frozen M2 D1 1003, M1 D1 1166, M1 G8 394); item VOC-signature added.
Then Link / Relation (M2 16.61.0): Relation = It × St | Ss | L (dual), Link = It × St | Ss | Im | L
⊑ Relation, Network implements Pluggable.
Then group A × St (M2 16.62.0, 2026-12-13): Invariant = St × It | V | K | _=, Stase = St × It × A | T | _=,
Resilience = St × It × A × D × F | E | T ⊑ Identity, Hierarchy = A × St × D | O + E | L.
Every number is a *pointer to re-measure at HEAD*, not a fact.

**Replaces as entry point** (all kept in the repository, history only):
`_02_housekeeping/2026_12_01/…cognitive-biases-ws3.md`,
`ontology/docs/_01_Worksite/WS-3/Next_Conversation_2026-12-09/…named-constants_WS3-processor-cluster.md`,
`_02_housekeeping/2026_12_09/…D5-lot4_SC-9.md`, `_02_housekeeping/2026_12_10/…SC-9_prototype-Filter-Interface.md`,
`…/2026_12_10/TSCG_M2_Inventory_2026-12-10.md`, `…/2026_12_10/TSCG_M2_Review_Group-StItD_2026-12-10.md`,
`…/2026_12_11/…M2-review_groups.md`, `…/2026_12_11/…M2-review_group-StL.md`,
`…/2026_12_12/…M2-review_group-StItF.md`, `…/2026_12_12/…M1-NetworkTechnology.md`.
The trading HandOvers of 2026-11-29 are in the crate `_03_SerendipCrates/3DTradeHistory/`.
Summary of what changed in M2 / M1 since 2026-12-01: `…/2026_12_12/TSCG_M2-M1_Changes_since_2026-12-01.md`.

---

## 1. Load first — by name

- `head-over-memory`
- `tscg-ontology-diagnosis-pipeline`
- `tscg-m2-candidate-filter` (the M2 review is a retro-application of its Test 1)

Then read at HEAD: `ontology/M2_GenericConcepts.jsonld`, `ontology/M1_CoreConcepts.jsonld`,
`ontology/M1_extensions/network_technology/M1_NetworkTechnology.jsonld`,
`ontology/toolchain/grammars/Fm2_notation.ebnf`, `ontology/docs/_01_Worksite/worksite.yaml`.

---

## 2. Standing rules and facts (still valid)

- **Guardrails**: Michel decides wording and semantics; Claude brings inventory, impact, patches
  (one mbox, `git am -3`); Claude never pushes; author Echopraxium, **no Claude trailer** (the
  `.githooks` refuse it on `git commit` and `git am`). Re-measure golden values, never merge them;
  every counter that moves is shown before `--update-golden`, with its reason (debt-honesty rule).
  One question at a time ("un par un"). `cmd` on Michel's machine: no heredoc (`git commit -F`).
- **Gate order is manual**: `git am -3` → `run_all_layers.py --reasoner` → push. No pre-push hook.
  Run `--reasoner` even when no instance changed (instances import M2).
- `tscg_validator.py` reads HEAD by default (`--source head`); measure a working copy with
  `--source local` (the gate does).
- **Readings settled during the review** (Michel): L = "located / situated"; Ss = la Symbolique;
  Im = Interopérabilité; agency is a role (m1:Agent = Fm2(System, Role)); no multiple inheritance —
  use ConceptContracts; hierarchy is semantic, the formal check is **non-collision** of normalized
  formulas; an Fm2 may take an M1 combo as argument; M1 combo nodes keep only
  `m1:structuralGrammarFormula` (no comboOf / parentGenericConcepts in new nodes);
  `m2:isStereopsic` is derived from the formula.
- **M0**: all instances will be remodelled (canonical format: ScaleModelPart + `m0:prototype` +
  `m0:pole`, `m0.<name>:` prefix, no copied formula, no self-validation, declared terms only). Until
  then, in M0 only IRIs are repointed; misfits are logged for the remodelling.
- No score may be self-evaluated, not even as text; a page keeps no copy of a GenericConcept
  formula (injected from HEAD); a polar pair is shown as an array `[f1, f2]`.

---

## 3. Open — resume here (in Michel's order of the last sessions)

1. **Remaining collision group (1)**: `St × It × A` (Cluster, Polarity, Alignment).
2. **Michel's reading of texts Claude drafted** during the review (all merged): revised M2
   concepts, the M1 combos created (Emergence, Agent, Action, Trigger, Duplication, Bifurcation,
   Substrate, Hub, Topology), contracts (Agentive, Saturable), Network, NetworkArchitecture.
3. **Agent-as-nature texts** still at HEAD: m2:Scope `discoveryContext` ("Autonomy as
   GenericConceptCombo(Agent, Scope)"), m2:Context `vs_Observer` ("the agent performing
   observation"), m2:Node example "Agent in multi-agent system".
4. **Other M2 review axes** (agreed 2026-12-10): declared vocabulary, residual self-evaluation;
   then M0 instance by instance toward the canonical format.
5. **WS-1 items**: VOC-traits (named traits from `m2:characteristics`, SKOS scheme, `m2:hasTrait`)
   and VOC-valuespace (declare `m2:possibleValues`, `m2:valueType`, `m2:default`,
   `m2:description`, `m2:usageGuidelines`). VOC-signature (potential, nothing changed): rename
   `m2:hasStructuralGrammarFormula` -> `m2:structuralGrammarSignature`, typed by m2:Signature. Lead not discussed yet: the SC-3
   `m3:Facet` mechanism of M1_Cartography (skos:ConceptScheme value-sets). Idea (Michel,
   2026-12-10): ConceptContracts as facets — decide after the M2 review (M3 kept intact for now).
6. **Outside the review** (re-read their state before resuming): preprint v7 D5 lot 4 and Step 5
   (`docs/papers/preprints/v7_sections/00_Plan.md`); SC-9 tensor purge (worksite `current` 2325 =
   gate TENSOR_CHECK); CognitiveBiases poclet Step 3; PietStep.

---

## 4. Debts (checked at HEAD 097df29f; logged, not fixed)

**M3**
- Node L: `m3:odins_wisdom.typeL` (convergence) and `formula_role` ("St | L = topology") against the
  "located" reading — Michel's wording, separate M3 lot.
- Ss written "Sign?" in M3_OdinsWisdom (2 places) — Michel: Ss = la Symbolique.

**M2**
- F9: Ss used with × in Code (`It × Ss`), Signature (`It × Ss | V`), Language (`Ss × F | K`)
  (Relation repaired 2026-12-12: `It × St | Ss | L`).
- Trajectory `A × D × F` has no T although "over time"; Dissipation has a lone pole `_$`.
- Contracts with no implementer: **Agentive, Saturable** (Pluggable: implemented by Network since
  2026-12-12).
- `m2:progress` stale (`genericConceptsDefined 92`, `completionPercentage 100`); Combo family
  `genericConceptCount` 8 while M2 holds no combo.
- Layer `eagleView.dimensionSemantics` lacks Im and L; Step `sphinxView` stale.
- `m2:mobilizes` (≈60 uses in instances) declared nowhere.

**M1**
- `m1:structuralGrammarFormula` declared nowhere (used by every combo).
- 8 `uniqueContribution` bare keys; m1:Propagation copies Cascade / Duplication in the old S / I
  notation; Constraint's formula copied as `St | L` (Permeability `vs_Constraint`,
  ConstraintBalance `parentGenericConcepts`).
- Worksite **SC-6b** (todo): Gatekeeper (Mythology) — bare block `m1:GenericConceptComboStructure`
  → an Fm2 signature (candidate Fm2(Filter, Agent)).
- Extension combos still carrying primitives in `Fm1m2(…)` (against SC-1; e.g. Optics, Photography,
  Electronics, Physics, Mythology).
- `M1_Extension_README_TEMPLATE.md` stale (`m2:knowledgeField`, primitive formulas).
- `layout` mixes connectivity statistics and shapes (its possible values have no bare key since
  2026-12-12 late evening: shaping, degree, m2:formula, m2:characteristics, skos:example).
- *Correction*: the 2026-12-12 evening HandOver said M1_Optics had no domain class — wrong:
  `m1:extension:optics:Optics` ⊑ `m1:extension:physics:Physics` (⊑ m1:Domain), as its changelog says.

**Worksite**
- **WS-13 L1 / L4** still `todo` (`m1:Interface = Fm2(Boundary, Mediator, Code)`, `m1:Component =
  Fm2(System, Interface, Role, Convergence)`, remove m2:Interoperability / m2:Component) — probably
  superseded by the review (Interface and Component stay M2, Boundary is M1): to mark with Michel.

**M0 (input for the remodelling)**
- 14 instances map `m0:` to their own file (convention: `m0.<name>:`).
- 4 instances cite the undeclared `m2:Boundary` (Bmc ×2, PhaseTransition, AdaptativeImmuneResponse);
  9 cite the undeclared `m2:Flow` (e.g. BloodPressureControl).
- ButterflyMetamorphosis still copies Memory's old `∫(D−F)dτ` (also `M1_Education_README.md`).
- Strings left from the review: CellSignalingModes `m2:Network` with `S⊗I⊗F`; NuclearReactorsTypology
  "m2:Network (global reactor fleet …)"; uses of m1:Topology in the dropped "shape" sense
  (ColorSynthesis RGB, HSL, Ptoe).
- 23 documents / pages / scripts still cite `m2:Emergence` or `m2:Trigger` (READMEs, generated
  `index.html`, UserGuide StroboscopicYinYang sample…) — re-measure with
  `git grep -l "m2:Emergence\b\|m2:Trigger\b"`.

**Toolchain**
- `validator/tests/test_shacl_runner.py::test_bare_S_in_formula_is_one_result` fails (already at
  `cbb58ac`).
- Idea: a gate check deriving `m2:isStereopsic` from the formula.

**Proposed extensions** (from the deleted `m1:extensionOntologies` list): M1_Philosophy
("Philosophy / Ethics / Value Systems", needed for Magic Color Wheel), M1_PoliticalScience.
