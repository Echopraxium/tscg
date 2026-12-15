# TSCG HandOver — consolidated state (2026-12-15, evening)

**Date**: 2026-12-15 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4), **consolidated**: one document is enough to resume.
It carries forward what is still open in `_02_housekeeping/2026_12_12/TSCG_HandOver_2026-12-12_consolidated.md`
(kept as history) and adds the session of 2026-12-15. Written at HEAD `1a44c58` (2026-12-15):
M2 16.63.0, M3_GenesisGrammar 4.24.0. Items marked *(re-measured)* were checked at `1a44c58`;
the others are carried from 2026-12-12 unchanged by this session.
Every number is a *pointer to re-measure at HEAD*, not a fact.

**Replaces as entry point**: the 2026-12-12 consolidated HandOver (and, through it, the chain
2026-12-01 → 2026-12-12 it replaced).

---

## 1. Load first — by name

- `head-over-memory`
- `tscg-ontology-diagnosis-pipeline`
- `tscg-m2-candidate-filter` (the M2 review is a retro-application of its Test 1)

Then read at HEAD: `ontology/M2_GenericConcepts.jsonld`, `ontology/M3_GenesisGrammar.jsonld`,
`ontology/M0_Common.jsonld`, `ontology/M1_CoreConcepts.jsonld`,
`ontology/toolchain/validator/checks/axis.py`, `ontology/docs/_01_Worksite/worksite.yaml`.

---

## 2. Standing rules and facts (still valid)

- **Guardrails**: Michel decides wording and semantics; Claude brings inventory, impact, patches
  (one mbox, `git am -3`); Claude never pushes; author Echopraxium, **no Claude trailer**.
  Re-measure golden values, never merge them; every counter that moves is shown before
  `--update-golden`, with its reason (debt-honesty rule). One question at a time ("un par un").
  `cmd` on Michel's machine: no heredoc (`git commit -F`).
- **Gate order is manual**: `git am -3` → `run_all_layers.py --reasoner` → push. Run `--reasoner`
  even when no instance changed. The reasoner needs Java ≥ 25 and owlready2.
- `tscg_validator.py` reads HEAD by default (`--source head`); `--source local` for a working copy.
- **Changelog retention** (`checks/doc.py`, D5): **7 entries in an M3 file, 3 elsewhere**.
- **Readings settled** (earlier sessions): L = "located / situated"; Ss = la Symbolique;
  Im = Interopérabilité; agency is a role; no multiple inheritance — use ConceptContracts;
  hierarchy is semantic, the formal check is **non-collision** of normalized formulas; an Fm2 may
  take an M1 combo as argument; M1 combo nodes keep only `m1:structuralGrammarFormula`;
  `m2:isStereopsic` is derived from the formula.
- **Settled on 2026-12-15** (Michel):
  - **Alignment** = `A × It × D | V + O | L | T`, ⊑ m2:Process: "process by which a system
    approaches an attractor, driven by the gap that it and its observers measure, who validate its
    position with respect to that attractor". A negative feedback; the loop closure is carried by
    D and T (the grammar has no cyclic operator). `_=` set aside (A carries the equilibrium aimed
    at; the gap is signed); K replaced by L (knowledge may help locate, not required — and L, per
    M3, discriminates converging / diverging: Alignment vs the Larsen counter-example).
  - **Constraint ↔ Threshold** are `m2:dualCounterpart` (first use of the property): a Constraint
    bounds a trajectory, a Threshold is crossed and changes the regime (logistic curve: asymptote /
    inflection point; a singularity is the limit case of a Sharp threshold). A separate
    `m2:Limit` was rejected as redundant with Constraint.
  - **Facet vs ConceptContract**: a role *conferred by the maquette* (it depends on the maquette,
    not on the concept) is a **facet**; a capability *of the concept*, true for all its instances,
    is a **contract**. A value conjunction of existing contracts is not a new contract (Test 1).
  - **Facet values are flat** (SC-3 Decision #3) and **non-derivable** (m3:Facet definition):
    a classification that `m0:partOf` or `m0:prototype` already gives (granularity, link vs
    structure) is read by SPARQL, not labelled. One principle of division per facet.
  - **Naming**: no facet value ending in *-able* (the mark of contracts); avoid "Generic" and
    "Component" in M0 vocabulary (GenericConcept, m2:Component).
- **M0**: all instances will be remodelled (canonical format: ScaleModelPart + `m0:prototype` +
  `m0:pole` + `m0:partOf`, `m0.<name>:` prefix, no copied formula, no self-validation, declared
  terms only). Until then, in M0 only IRIs are repointed; misfits are logged for the remodelling.
- No score may be self-evaluated, not even as text; a page keeps no copy of a GenericConcept
  formula; a polar pair is shown as an array `[f1, f2]`.

---

## 3. Done on 2026-12-15 (pushed)

- `2d921d7` **M2 16.63.0** — Alignment (above), ⊑ Process, 10 examples (DNA sequence and planetary
  alignment removed), Larsen counter-example in the comment, isStereopsic true (stereopsicInstances
  61); Constraint ↔ Threshold `m2:dualCounterpart`; FeedbackLoop: copy of Alignment's formula
  updated; Coherence: distinctFrom Alignment rewritten. Distinctions from Self-Organization,
  Coherence and Threshold were kept in the comment: as `distinctFrom` keys they raised G8
  134 → 136 (phantom predicates).
- `1a44c58` **M3 4.24.0** — scale models, increment 1: facet **m3:ScaleModelRole** (Sensor,
  Regulator, Actuator — flat, multi-valued, carried by `m0:ScaleModelPart` through
  `m3:hasFacetValue`). Actuator keeps two senses in one value: what the player handles (steering
  wheel, cruise-control stalk, set-point slider) and the organ through which the maquette acts on
  its system or environment (throttle motor, heater). `checks/axis.py` 0.2.0 loads the registered
  facet values from M3 through the validator's source (registry not loaded → AXIS-0);
  `tests/test_axis.py`. Changelog trimmed to 7 (4.17.0 dropped).
- Both: gate PASS, no counter moved; M2 and M3 reasoned PASSED.
- SPARQL feasibility shown on a throw-away car maquette (outside the repository): components of a
  cruise control at any depth (`m0:partOf+`), its Sensor / Regulator / Actuator loop, subsystems
  derived from `m0:partOf`, a cross-layer query through `m0:prototype` to `m2:implements`.

---

## 4. Open — resume here

1. **Remaining collision group (1)** *(re-measured)*: `St × It × A` → **Cluster, Polarity**
   (74 concepts with a formula). Facts presented on 2026-12-15: Cluster has no use outside M2
   (Segmentation `rdfs:seeAlso` only) and speaks of "emergence"; Polarity is the only `nary` in M2,
   cites six concepts absent at HEAD (Opposition, Spectrum, Dimension, Duality, Switch, Mode) and
   shares its name with the meta-property `m2:hasPolarity`; 8 M0 instances use Polarity.
2. **FeedbackLoop review**: its formula is written with concept names
   (`m2:Process × m2:Alignment × m2:Homeostasis`); its **positive pole cannot contain Alignment**
   (amplification moves away from the attractor); `poleMapping` uses `-k · (…)`; it still copies
   formulas in `componentGenericConcepts` / `structuralExpansion`. The Larsen effect is the ready
   example of its positive pole.
3. **Scale models** (Michel's intent: make the scale-model nature of M0 visible):
   - **M0 lot — Thermostat remodelled** with ScaleModelRole, as the first real SPARQL test. Its
     node `m0.thermostat:Instruments` (typed m2:Observer) mixes what the player reads, what the
     player writes and an environment parameter — to untangle.
   - **Increment 2 — facet `ScaleModelModularity`**, values **Modular / Dedicated** (validated).
     Modular carries the obligations of **Composable + Pluggable**; Dedicated carries none. The
     "FacetValue carries contractual obligations, SHACL-enforced" mechanism is **described in M3
     but not implemented** (no shape at HEAD): its first SHACL rule is to be written. SHACL will
     check the structure (interfaces, prototypes reaching Composable / Pluggable implementers),
     not actual reuse: Modular says "built as a module".
   - **Later — a module defined once and cited by several maquettes** (actual reuse becomes a
     queryable fact); would need `m0:prototype` to accept an M0 part, not only a GenericConcept.
   - Example models discussed: the car (steering wheel, lights, doors, horn, engine), the cruise
     control (Regulator + Modular; its prototype is Alignment), Thermostat, Sunflower
     (heliotropism — not in the repository).
4. **Michel's reading of texts Claude drafted** during the review (carried): revised M2 concepts,
   M1 combos created (Emergence, Agent, Action, Trigger, Duplication, Bifurcation, Substrate, Hub,
   Topology), contracts (Agentive, Saturable), Network, NetworkArchitecture.
5. **Agent-as-nature texts** still at HEAD (carried): m2:Scope `discoveryContext`, m2:Context
   `vs_Observer`, m2:Node example "Agent in multi-agent system".
6. **Other M2 review axes** (carried): declared vocabulary, residual self-evaluation; then M0
   instance by instance toward the canonical format.
7. **WS-1 items** (carried): VOC-traits, VOC-valuespace, VOC-signature; **new lead
   `m2:counterExample`** (a declared property; first use would be the Larsen effect of Alignment,
   now written in its `rdfs:comment`).
8. **Leads**: a **logistic-curve poclet** showing Constraint (asymptote), Threshold (inflection
   point) and Alignment together; a **parent for Threshold** was discussed and answered by the
   `dualCounterpart` link (no new concept).
9. **Outside the review** (carried; re-read their state before resuming): preprint v7 D5 lot 4 and
   Step 5; SC-9 tensor purge; CognitiveBiases poclet Step 3; PietStep.

---

## 5. Debts (logged, not fixed)

**Toolchain**
- **10 AXIS-2 on World2DProjection** *(re-measured, frozen in M0 counts)*: its M1_Cartography facet
  values are not registered — `axis.py` registers M3 values only. Registering facet values declared
  in M1 extensions would lower a frozen counter: a lot to decide.
- `test_shacl_runner.py::test_bare_S_in_formula_is_one_result` fails (pre-existing).
- rdflib fails on `GROUP_CONCAT(DISTINCT …)` over an unbound variable (use `COALESCE`).
- Idea: a gate check deriving `m2:isStereopsic` from the formula.

**M3** (carried)
- Node L: `m3:odins_wisdom.typeL` text reads L as convergence, against the "located" reading
  (Michel's wording, separate M3 lot). Alignment relies on it; the two readings meet there
  (being situated with respect to an attractor), to re-read if L is rewritten.
- Ss written "Sign?" in M3_OdinsWisdom (2 places).

**M2**
- F9 (carried): Ss used with × in Code, Signature, Language.
- Trajectory `A × D × F` has no T although "over time"; Dissipation has a lone pole `_$` (carried).
- Contracts with no implementer *(re-measured)*: **Agentive, Saturable** (Pluggable: Network).
- `m2:progress` stale *(re-measured: genericConceptsDefined 92, completionPercentage 100)*.
- Layer `eagleView.dimensionSemantics` lacks Im and L; Step `sphinxView` stale (carried).
- `m2:mobilizes` declared nowhere *(re-measured: 60 uses in instances)*.
- `m2:distinctFrom` keyed by concept IRIs = phantom predicates (G8): no new key may be added.

**M1** (carried)
- `m1:structuralGrammarFormula` declared nowhere; 8 `uniqueContribution` bare keys;
  m1:Propagation copies Cascade / Duplication in the old S / I notation; Constraint's formula copied
  as `St | L` (Permeability, ConstraintBalance); worksite SC-6b (Gatekeeper); extension combos
  still carrying primitives in `Fm1m2(…)`; `M1_Extension_README_TEMPLATE.md` stale; `layout`
  mixes connectivity statistics and shapes.

**Worksite** (carried)
- WS-13 L1 / L4 still `todo` — probably superseded by the review: to mark with Michel.

**M0 (input for the remodelling)**
- **FourStrokeEngine** cites Alignment with the old `I⊗A⊗S` *(re-measured: JSON-LD ×3, README)*.
- 4 instances cite the undeclared `m2:Boundary`, 9 cite `m2:Flow` *(re-measured, JSON-LD files)*.
- 14 instances map `m0:` to their own file; ButterflyMetamorphosis copies Memory's old
  `∫(D−F)dτ`; strings left from the review (CellSignalingModes, NuclearReactorsTypology,
  ColorSynthesis / HSL / Ptoe m1:Topology) (carried).
- Files citing `m2:Emergence` or `m2:Trigger` *(re-measured: 29 outside ontology/Ref,
  _02_housekeeping, the worksite and the backups)* —
  `git grep -l -E "m2:Emergence\b|m2:Trigger\b" -- . ':(exclude)ontology/Ref' ':(exclude)_02_housekeeping' ':(exclude)ontology/docs/_01_Worksite'`.

**Proposed extensions** (carried): M1_Philosophy (needed for Magic Color Wheel), M1_PoliticalScience.
