# TSCG — Technical debt overview (master level)

**Author**: Echopraxium with the collaboration of Claude AI
**Version**: 1.24.0
**Date**: 2026-12-05
**Level**: master — above the worksites, next to `worksite.yaml` and the worksite map
(`WS-0/_00_TSCG_Worksite_Map.md`). It routes each debt to the worksite that owns it;
it does not replace the per-worksite notes.

> **Authority.** The frozen counts live in `ontology/toolchain/golden_values.json` and
> are enforced by `ontology/toolchain/run_all_layers.py` (the gate). Numbers quoted
> below are a **dated snapshot** (HEAD `ce88ccd`, 2026-10-06) given for orientation
> only — re-measure before acting (`head-over-memory`). The map is regenerated, never
> drawn by hand.

---

## 1. How the debt is identified

Since 2026-10-06 the four layers are measured by the gate (WS-5 steps 1–4). Each
defect family is a **frozen counter**: it may be non-zero, it may not move by
accident. Up = regression. Down = a deliberate repair (then `--update-golden`, with
the reason in the commit) **or** a check that stopped biting.

Two planes complement each other:

| Plane | Reads | Sees | Instrument |
|---|---|---|---|
| Document | the JSON as written | bare keys, `@vocab`, changelog form, strict expansion | `validator/tscg_validator.py --doc` (D1–D7) |
| Graph | the expanded RDF | what really reaches the triples | SHACL grammars (`--shacl`), cross-file checks (`--ext`), `check_M1`, `check_m0_instances` |

A bare JSON key is dropped on JSON-LD expansion: no SHACL shape and no reasoner can
ever see it. That is why the largest debt (bare keys) stayed invisible to every
graph-level tool, and why it only became measurable with the document plane.

## 2. The map — LayerCake Health Map

![TSCG LayerCake Health Map, snapshot 2026-10-06](LayerCakeHealthMap/TSCG_LayerCake_Health_Map_2026-10-06_ffa6206.png)

Interactive version (hover a cell or a link):
`LayerCakeHealthMap/TSCG_LayerCake_Health_Map_2026-10-06_ffa6206.svg`.
Regenerate: `python ontology/toolchain/tscg_layercake_health_map.py` (writes a new dated
snapshot into `LayerCakeHealthMap/`, named after the HEAD it measured; the series of
snapshots IS the progress record). Generate snapshots on a commit that is on `main`.

**Reading it.** The Layer Cake seen from above: M3 at the centre (abstract), M0 on
the periphery (concrete). One hexagonal cell per node; one meta-hexagon per cluster
of nodes (M3: the three Eyes on three axes — Eagle/Gt, Sphinx/Gm, Odin's Wisdom/Gs —
with Genesis between them and the apex Grammar Foundation at the heart; M2: one per
family + meta-schema + properties; M1: one per domain; M0: one cell per instance).
Holes are normal.

| Colour | Meaning |
|---|---|
| green | no finding on this node |
| bright orange | bare keys only (D1, WS-1 vocabulary): content dropped on expansion |
| magenta | other technical debt, measured and frozen (SHACL result, header gap, check_M1 / check_m0 failure, changelog vestige…) |
| red | invisible or misread by the tools, because of a FILE-level defect (`@vocab`, named graph, strict-expansion failure, no `owl:Ontology` node) |
| grey | not measured |

Links are drawn only where the data carries a relation: M0 → M1 domain files used
(CoreConcepts implied), M1 → M2 families of the concepts **mobilised**
(`m2:mobilizes`, `comboOf`, `instantiatesGenericConcept` — typing is not usage),
M2 → M3 Eyes weighted by the Gt / Gm / Gs share of the formulas. Clusters are
placed by the barycentre of their inward links. A dashed M1 outline = a domain with
no link to M2.

**What the 2026-10-06 snapshot shows.**
- The **core is red**: the apex Grammar Foundation and Bicephalous carry `@vocab: owl#`,
  so every bare key in them becomes a fake `owl:<key>` term. The worst defect sits
  where everything else rests.
- **M2 is mostly bright orange**: its debt is vocabulary (WS-1), not structure.
- **M1 is magenta-heavy**: SC-6 signatures and the M1 SHACL debt, spread over the
  domains.
- **M0 is mostly red**: 28 instances fail strict JSON-LD expansion, 2 have no
  `owl:Ontology` node.
- **13 M1 domains have no link to M2** (dashed): Biology, BusinessModeling,
  Cartography, Chemistry, Economics, Education, Electronics, EnergyGenerators,
  Geology, Optics, Photography, Physics, music. Their combos still carry monoidal
  formulas (`Fm1m2(Biology, S × I × F)`) instead of naming M2 concepts — SC-6 / DCC006
  made visible. Only CoreConcepts, SystemicModeling and Mythology mobilise M2.
- The thick M2 → M3 links almost all go to Eagle Eye (Gt): the monoidal imbalance
  that WS-3 owns (§4).

## 3. Debt by owner (snapshot 2026-10-06, HEAD `ce88ccd`)

| Layer | Defect | Snapshot | Owner |
|---|---|---|---|
| all | D1 bare keys (occurrences) | M3 619 · M2 1368 · M1 1268 · M0 6604 | **WS-1** (VOC), decision B2 |
| all | G8 phantom TSCG predicates (distinct; frozen 2026-11-01, lot K0 — §8.0g) | M3 68 · M2 168 · M1 397 · M0 1162 | **WS-1** (VOC) |
| M0 | D7 rejected by a strict JSON-LD 1.1 processor (frozen 2026-11-01, lot K0) | 28 of 42 | M0 lot / CheckM0 campaign |
| M0 | G5 standard terms not declared in the apex (frozen 2026-11-01, lot K0) | 129 | M0 lot |
| M3 | D2 `@vocab` · G6 fake `owl:` terms | 2 files · 142 | WS-1, after B2 |
| M3 | D5 legacy `metadata.changelog` | 4 | WS-6 (vestiges lot) |
| M3 | G1 no `m3:ontologyType` | 4 | small lot |
| M3 | G2 no label (`FacetValue`, `hasFacetValue`, `valueOf`) | 3 | small lot (text by Michel) |
| M2 | G2 no `rdfs:comment` | 7 | small lot (text by Michel) |
| M2 | G1 no `rdfs:label` · D5 `m2:changeLog` on `m2:Trade-off` | 1 · 1 | small lot · WS-6 |
| M1 | DCC006 monoidal operator in a signature | 126 | **SC-6** |
| M1 | SHACL DomainConceptCombo / ComboFormula | 196 / 138 | M1 SHACL debt · SC-1/SC-6 |
| M1 | DCC010 phantom domains (Music 8, SystemicModeling 7, EnergyGenerators 1) — *the 2 "Cascade" cases were not domains: fixed 2026-10-11 (Fm2)* | ~~18~~ 16 | SC-5 |
| M1 | GCC009, DCC009, DCC008, CTX001, 2 other shapes | 17 | SC-6 / B1 |
| M0 | v1.5 cluster C02/C03/C07/C09 + SHACL RequireM0CommonImport | 22 each | CheckM0 campaign, `migrate_m0_to_v1_5.py` |
| M0 | SHACL CanonicalNamespace · C12 tensor remnants · others | 30 · 24 · 12 | WS-10 · SC-9 · CheckM0 |

The gate's frozen totals per layer are in `golden_values.json` (`files`, `errors`,
`warnings`, `shacl_violations`, `by_code`). Note that M1 `shacl_violations` (688)
counts **lines** of the text report, i.e. 344 violations (§5).

## 4. Modelling debt — WS-3 (Gs monoid review)

> **2026-11-28 (Michel)**: **identical formulas are debt** (WS-3 R4 revised). Two
> GenericConcepts whose formulas are equal once normalised (R3: commutative) form a
> collision group. Measured at HEAD `4ace790`: 13 groups / 33 concepts; **12 after GS-5**
> (`Observer = It × A | O + Im | K`, M2 16.46.0); 11 after GS-7 (`Representation`, M2
> 16.48.0); **10 groups / 32 concepts after GS-8** (`Workflow = St × D × F | R + V`, M2 16.50.0). Not a gate counter yet: a candidate
> gauge (it would freeze the count so that no new concept adds a collision). Repair is
> semantic — one group at a time, formula decided by Michel. Groups still open (measured at 2026-12-05):
> `A × It × St` (Cluster, Polarity, Alignment) · `A × St` (Resilience, Hierarchy, Invariant,
> Stase) · `D × F` (Dissipation, Process) · `D × It`
> (Event, Trigger, Action) · `D × It × St` (Emergence, Segmentation, Transformation, Path,
> Step) · `F × It` (Environment, Signal) · `F × It × St` (Network, Link, Transducer) ·
> `F × St` (System, Substrate, Storage, Hub) ·
> `It × St | L` (State, Capacity, Node, Component) · `St | L` (Topology, Space).
>
> Same day, outside WS-3: `m2:triggers` / `m2:triggeredBy` are declared
> `owl:ObjectProperty` with domain and range `m2:GenericConcept`. Unused today; at their
> first use between two GenericConcepts (classes) they would type the classes as
> instances of their own domain — the `m2:producingFunction` defect. Same repair as
> `m2:implementsProcess` (annotation property, M2 16.46.0) when they are first needed.

> **2026-10-11**: WS-3 README 1.1.0 — the L cluster (GS-3 `Convergence = A × F × D | L`,
> GS-4 "L = sense, Tropism = consumer", findings F7 L label, F8 Ss wording). New
> worksite **WS-13 Structural Core** (Component, Interface, Boundary, Imbrication;
> `WS-13/WS-13_Phase0_Structural_Core.md`), priority to set — it consumes GS-3 and is
> measured by the WS-5 lot-NSRESOLVE (phantom `m2:Interface`, `m2:Boundary`) and the
> future rule A (formula inheritance, 3 failures at HEAD) and rule H (no cross-layer
> homonym: `m2:Interoperability` vs `Im`, 1) checks.

> **2026-10-10 (Michel)**: M2 formulas are under-weighted in Gs primitives and
> over-weighted in Gt/Gm. The WS-3 gauge below is **adopted, without a target** —
> its evolution is followed (§6 question 3 answered: (a)). **Dependency**: the S5-1
> gauge (no bare S / I) must exist BEFORE the WS-3 rebalancing rewrites M2
> formulas, so that the new formulas are checked as they are written.

Not a gate counter: a **semantic** debt, Michel's authority. The Stereopsis monoid
Gs was introduced after most M2 formulas were written. Measured on HEAD with the
WS-3 definition (nominal Gs primitives T, K, Ss, L): **18 of 97 formulas** use Gs —
unchanged since the WS-3 audit of 2026-07-18. Counting the poles `_^ / _$ / _0` as
well: 40 / 97. (97 = 75 single formulas + 11 nodes carrying two, one per pole.)
Per family, Adaptive, Energetic and Teleonomic are 100 % Territory (Gt); Relational
and Informational are the most mixed.

Proposed instrument: a "monoidal map of M2" (each concept placed by its Gt / Gm / Gs
composition on the three hex axes, coloured by its debt) and a WS-3 gauge in
`worksite.yaml` — the share of formulas using Gs, without a numeric target (a
concept may legitimately stay pure Territory).

## 5. Outside the gate (found, recorded, not frozen)

- **M0 strict expansion**: 28 instances rejected by pyld (18 relative IRIs in
  `@context`, e.g. `M1_extensions/biology/M1_Biology.jsonld#`; 10 CTX-5-style
  colon-named terms) → WS-10.
- **M0 invisible files**: the two copies of `M0_Triz_Examples.jsonld`
  (`systemic-frameworks/Triz/`, `tscg-tools/TscgLittleBigBrain/`) have no
  `owl:Ontology` node: every M0 shape misses them and C15 counts them as passing.
  Also a duplicate.
  *(2026-10-18: the duplicate is resolved — `TscgLittleBigBrain` deleted with its
  copy. The remaining `systemic-frameworks/Triz/M0_Triz_Examples.jsonld` still has
  no `owl:Ontology` node.)*
- **`m2:FeedbackLoop`** formula `m2:Process × m2:Alignment × m2:Homeostasis`: a
  combo of named concepts written with the monoidal operator — what SC-1 forbids;
  SC-8 (FeedbackLoop reclassification).
- **Tooling debt**:
  - *fixed 2026-10-10* — `owl_reasoning_test.py` could not reason on any file with
    `owl:imports` since WS-1 lot 1i made them real IRIs (Owlready2 downloaded raw
    JSON-LD and failed): only the apex, which imports nothing, could be tested. And a
    global inconsistency was reported as "Java not installed". 2.0.0 resolves the
    imports locally (merged graph), separates exit codes (1 inconsistent, 2 input,
    3 environment) and has a negative test on an inconsistent fixture;
  - `check_M1` counts each SHACL violation twice (lines "Message:" + "Focus Node:");
    fixing it means re-freezing 688 → 344 (a change of unit, to document);
  - `tscg_metrics.py --shacl --shacl-path <M2 grammar>` iterates M1 files only and
    keeps only "(SC-1)" messages: it never measured M2 (the engine now does);
  - `golden_values.json` → `_known_pre_existing_not_counted_here` still quotes July
    figures (502, ~256, ~77): stale;
  - ~~repository-root `CLAUDE.md` is stale (GenesisSpace, tensor formulas…)~~ — done
    2026-11-02: rewritten as a thin guide (rules and pointers to the Smart Prompt and the
    ReferenceCorpus, no framework content); old version via `git show <commit>^:CLAUDE.md`;
  - `src/tscg/ontology_tools/migration/tscg_migration.py` is a migration tool of the
    MetaConcepts era: it writes `docs/M2_MetaConcepts_README.md` (removed 2026-11-03,
    housekeeping reboot-kit lot 2), so running it would recreate a retired document.
    Not run by the gate or any pipeline; decide: retire the tool or mark it historical.
- **M0 references to M1 concepts declared nowhere** (found by the ontology/docs
  housekeeping round 2, 2026-11-01; owner: lot M0). Two patch files of February that were
  never merged held the only written definitions; they were removed from `ontology/docs`
  (Michel's decision) — the references were already dangling, so no count moves:
  - `M0_NuclearReactorsTypology.jsonld` uses `m1:CriticalityRegime`,
    `m1:SelfSustainingReaction` (and lists `ModeratorMechanism`, `DualCircuitArchitecture`,
    `PassiveSafety` as strings); `M0_PhaseTransition.jsonld` uses `m2:CriticalityRegime`.
    Former definitions: `git show e687d3b:ontology/docs/M1_CoreConcepts_NuclearUpdate.jsonld`
    (only `CascadeAmplification` of its 6 concepts reached `M1_CoreConcepts`).
  - `M0_Yggdrasil.jsonld` uses `m1:CatastrophicBifurcation` (l. 95, and
    `m0:instantiatesM1Concept` l. 757). Former definition:
    `git show e687d3b:ontology/docs/M1_CoreConcepts_updated.jsonld`; the placement analysis
    now sits next to the instance (`yggdrasil/CatastrophicBifurcation_M1_Analysis.md`).
    HEAD has `m2:Bifurcation`.
  Lot M0 decides, per concept, declare in M1 (meaning written or approved by Michel),
  repoint to an existing concept, or drop the reference. Never repaired by a token
  declaration.
- **Retired vocabulary in the narrative docs of the instances** (measured 2026-11-01, no
  owner yet, no instrument counts it). Markdown files under `instances/` that still use the
  retired notation and vocabulary (`⊗`, tensor, KnowledgeField, MetaConcept, GenesisSpace,
  Bicephalous, ORIVE; case-insensitive count): **75 of 140** tracked `.md`, **1605**
  markers, of which **1347 `⊗`** in 61 files. Includes the three analyses moved there from
  `ontology/docs` by the housekeeping round 2 (Michel's decision: an analysis of one
  instance lives next to it, outside the "authoritative ontology documentation" scope of the
  RAG and the "M3–M0 layers" tab of the Compendium): `yggdrasil/M1_Mythology_Core_Concepts.md`
  (28), `yggdrasil/CatastrophicBifurcation_M1_Analysis.md` (14),
  `vsm/M0_VSM_Prerequisites_Analysis.md` (39) = 81 markers. The move lowers no counter (none
  measured either place); it is written here so the debt stays visible. Measuring it
  (e.g. a `⊗` count over `.md` in the health map) is a possible instrumentation lot.
- **M0 OWL consistency (measured 2026-11-08, not frozen).** `owl_reasoning_test.py` run
  on the 43 M0 files (Java 25), HEAD `ce5fee5` + lots Adaptation and Hysteresis:
  17 PASSED, 18 FAILED, 8 no status (reasoner crash or timeout: ColorSynthesis ×4,
  ExposureTriangle, MtgColorWheel, TPACK, Yggdrasil). The 18 failures were exactly the
  18 instances that import `M0_Common`, which was itself inconsistent: its three
  `owl:oneOf` were plain JSON arrays (separate values, not an RDF list), read as empty
  enumerations. Fixed in `M0_Common` 1.7.0 (`{"@list": [...]}`); with that fix, 3 of the
  18 pass. Second cause found on Thermostat: scores written as JSON numbers expand to
  `xsd:double`, outside the `xsd:float` range of `M0_Common` (fixed in `M0_Thermostat`
  1.2.0 by `@context` coercion, as in `M0_FireTriangle`; 11 of the 15 still failing have
  no coercion). Remaining: 15 FAILED + 8 no status → an M0 reasoner campaign (one
  explanation per instance, `pellet explain`); measuring it in the gate is a possible
  instrumentation lot.
- **M0 reasoner campaign (2026-11-08): 41/43 PASSED.** One `pellet explain` per failing
  instance; three mechanical causes, repaired in 23 instance files (minor version bump
  and changelog entry each):
  (A) scores written as JSON numbers (xsd:double) against the xsd:float range of
  `M0_Common` → `@context` coercion to xsd:float, only for the keys holding numbers and
  only where `m0:` is bound to `M0_Common`;
  (B) `"rdf:type": "m0:Poclet"` written as a plain string (a literal; the reasoner stopped
  on it), redundant with `m3:ontologyType m3:Poclet`, `m0:Poclet` declared nowhere →
  deleted (7 nodes);
  (C) no `owl:imports` (the file was reasoned alone) → the four standard imports added
  (6 files). Gate moves, all repairs: M0 checker C09 −6 and C15 −3 (imports), C12 −1
  (a ⊗ in a changelog entry dropped by the retention rule, history, not a formula).
  **Left, not mechanical:**
  - `M0_Bmc`: the score predicates `m0:scoreA`… are reused inside
    `m0:scoringJustification` with TEXT values (justifications), against their xsd:float
    range → needs a decision (a justification property).
  - `M0_Yggdrasil`: `rdfs:range`/`rdfs:domain` written as strings with double-colon
    names (`m0:yggdrasil:World`) → S5-3.
  - **22 instances bind `m0:` to their own namespace** instead of `M0_Common` (so their
    `m0:score…` are not the `M0_Common` properties at all, and A was not applied): the
    largest item left by the campaign; a namespace lot (WS-1 / WS-10). Already measured
    by the gate: it is check_m0 C02 (`m0: = M0_Common#`), frozen at 22.
  - `m0:epistemicGap` holds an object (`formula`, `delta`, … bare keys) in 9 instances,
    whereas it is an xsd:float datatype property.
- **M0 reasoner sweep in the gate (run_all_layers 1.7.0, 2026-11-08).** `--reasoner` runs
  the OWL reasoner on every M0 file and compares with the frozen section `M0_REASONER` of
  `golden_values.json`: 43 files, 2 not PASSED (`M0_Bmc` FAILED, `M0_Yggdrasil` ERROR),
  names frozen too. Opt-in (minutes; Java >= 25): without the flag the gate says "not run";
  with it and no Java 25, "RUNNER FAILED", never "passed". Negative test: a Thermostat score
  coerced back to xsd:double → `not_passed` +1 and "Thermostat: PASSED -> FAILED".
- **Fm2 notation (2026-11-08, Michel; D11 resolved).** Grammar
  `ontology/toolchain/grammars/Fm2_notation.ebnf` (single source) → parser `fm2_notation.py`
  → generated SHACL pattern (M1 SHACL 1.9.0 SHAPE 14) + meaning checks in `check_M1` 1.9.0
  (GCC011/012/013). Guards removed from Oscillator, ButterflyEffect, LALI,
  CascadeAmplification: GCC009 5 → 1, M1 SHACL results −8 (SHAPE 9) and +1 (SHAPE 14 on
  `m1:Processor`). Left: `m1:Processor` `| V + R` (monoidal suffix, SC-6). Not yet
  measurable in RDF: the meaning checks read the raw JSON because `m2:possibleValues`
  stores each value under a bare key `value` (WS-1); a structured RDF form of the
  signature (arguments, bindings, constraints as triples, so that SHACL core can check
  everything) is the follow-up, after that WS-1 repair.

## 6. Questions for Michel

1. The 22 M2 classes without `m2:hasFamily` are all meta-schema (`GenericConcept`,
   the 10 family classes, 5 pair classes, 6 contract classes `NaryAttribute`,
   `ConceptContract`, `Triggerable`, `Observable`, `Composable`, `Stateful`).
   Confirm none of them should be a concept with a family.
2. 16 M0 instances link to no M1 domain file (only CoreConcepts or nothing): the
   colour family (CMYK/CMY/RGB/HSL_…, ColorSynthesis, MtgColorWheel),
   Counterpoint, ExposureTriangle, FourStrokeEngine, NakamotoConsensus, VSM, and
   the six tscg-tools instances. Expected (domain not yet modelled) or a gap?
3. ~~WS-3 gauge~~ — answered 2026-10-10: adopted, without target (§4).

## 7. Reduction path (by leverage)

1. **Small safe lots on M3/M2** (~25 points): 5 headers (G1), 5 changelog vestiges
   (D5), 10 labels/comments (G2 — the text is Michel's). Each lowers a counter that
   is re-frozen with a written reason.
   *Progress (2026-10-08):* lot (2a) — the 4 M3 D5 vestiges dropped (`07edaeb`,
   M3 errors 148 → 141, warnings 619 → 604; the 5th, `m2:changeLog` on
   `m2:Trade-off`, moved to the G2 text lot because it carries a rationale); lot
   (2b-M2) — `rdfs:label` on the M2 header (`39df93e`, M2 shacl 8 → 7). The 4 M3 G1
   findings need decision **(A)** first (§8.0).
2. **Decision B2 (WS-1)** — the largest lever: removing the two `@vocab` turns the
   red core green-or-orange at once (D2 2 and G6 142 drop together) and turns the
   M3 bare keys into terms to declare, which the grammar can then see. Prerequisite
   for a semantic M2 grammar (SC-11b).
3. **M0 v1.5 cluster**: a mechanical migration, tooled by `migrate_m0_to_v1_5.py`
   (likely the same 22 instances across C02/C03/C07/C09/C15 — to verify).
4. **M1 SC-6 and SHACL debt**: formula-by-formula repair, semantic, Michel's call per
   case. The dashed domains on the map are the work list.
5. **Tooling debt**: the `check_M1` double count (documented re-freeze).
6. **WS-3**: Gs remodelling of M2, followed on the monoidal map.

## 8. Worksites noted 2026-10-08 (Michel) — not yet frozen

Measured on HEAD `39df93e` (2026-10-08), archives excluded (`*backup*`,
`ontology/Ref/`). Orientation figures from ad-hoc scans, **not gate counters**:
each worksite starts by building its gauge (with a negative test), and only then
freezes a count.

### 8.0 Decision (A) — M3 ontology types (lot (A) done, 2026-10-10)

`m3:ontologyType`, `m3:TscgOntologyTypeScheme` and its 11 concepts are declared in
`M3_GenesisGrammar`, which **imports** the four other M3 files. Giving those four a
`m3:ontologyType` (G1) would make them use a term declared downstream of them — a
level crossing. Decision (Michel, 2026-10-08):

- **(A)** move these declarations up to the apex `M3_GrammarFoundation` (precedent:
  `m3:changelog` is already declared there; IRIs unchanged, the `m3:` namespace stays);
- `M3_GrammarFoundation` → `m3:Genesis`;
- **three perspectives** of Genesis — Territory (`M3_EagleEye`, Gt), Map
  (`M3_SphinxEye`, Gm), Stereopsis (`M3_BicephalousPerspective`, Gs) — all typed
  `m3:GenesisExtension`, whose definition is rewritten accordingly (it still says
  "Genesis Space" and names only the two Eyes);
- `M3_BicephalousPerspective` imports `M3_GrammarFoundation` (today it imports nothing).

### 8.0b The three perspectives and their three terminology contexts (Michel, 2026-10-10/11)

Found while preparing lot (A): the word **"bicephalous" carries two meanings on HEAD**
— (a) the pair Gt + Gm (`M3_EagleEye` "Bicephalous Grammar = Gt + Gm",
`M3_GenesisGrammar` "bicephalous structural grammar", and the Bootstrap invariant
"Bicephalous basis = ASFID + REVOI"); (b) the Stereopsis grammar Gs
(`M3_BicephalousPerspective`, prefix `m3:bicephalous:`). A founding axiom that was
not explicit. Clarified by Michel:

TSCG has **three perspectives**, named in **three coexisting terminology contexts**
(Michel, 2026-10-11: not views, not lenses — vocabularies that cohabit):

| Perspective | Monoidal | Epistemological | Metaphoric |
|---|---|---|---|
| 1 | Gt (`×`) | Territory — what a system *is* | **Eagle Eye** — the eye Odin kept, which sees the world |
| 2 | Gm (`+`) | Map — how it is *known* | **Sphinx Eye** — the eye left in Mímir's well, which sees into the source of knowledge |
| 3 | Gs (`\|`) | Stereopsis — the synergy of Territory and Map | **Odin's Wisdom** — what the two eyes produce when they fuse in Odin |
| couplings | Φ : Gt → Gm, Ψ : Gm → Gt | observation, interpretation | **Synesthesia** — one modality evoking the other, never a perfect translation |

**The metaphoric terminology context — Odin's two eyes.**

- *What the sources say* (Old Norse: *Völuspá*, *Prose Edda* / *Gylfaginning*): Odin
  gives one of his eyes as a pledge to drink from Mímir's well (*Mímisbrunnr*), the
  spring of wisdom; the eye stays hidden in the well. The sources do not name his eyes.
- *The TSCG reading* (an **interpretation**, not part of the myth; to be presented as
  such): Odin holds two eyes on two different planes. The kept eye sees the world as
  it is — the Territory (Eagle Eye). The eye in the well sees into knowledge — the Map
  (Sphinx Eye). Odin is where the two views fuse; **his wisdom**, which neither eye
  has alone, is the Stereopsis — hence the name **Odin's Wisdom** (the product of the
  fusion, not the person).
- *Why it fits*: (1) one head, two eyes, one place of fusion — true stereopsis;
  (2) as in binocular depth, the wisdom feeds on the **disparity** between the two
  eyes: the gap between Territory and Map (epistemic gap δ₁, `M3_GenesisGrammar`) is
  the source of depth, not a defect; (3) the **sacrifice / wisdom polarity** — to
  know, Odin gave up seeing the world with both eyes — echoes Korzybski: the map is
  not the territory, and knowing always costs something of direct seeing.
- *Synesthesia for Φ and Ψ*: Stereopsis fuses two views of the same sense into a new
  dimension (depth); synesthesia makes one modality **evoke** another. That is what
  Φ (Territory evokes a Map: observation) and Ψ (Map evokes a Territory:
  interpretation) do — translations that are never perfect.
- *Names considered and set aside for Gs*: "Synesthesia" (describes Φ/Ψ, not the
  fusion); "RealityMatrix" (film connotation of illusory reality, and "matrix"
  recalls the retired linear-algebra / tensor framing); "Witness" (a witness reports
  without adding, while Gs creates irreducible primitives; "observer" already names
  REVOI's O and Φ; "neutral" is the technical neutral element of each monoid). The
  witness-consciousness (*sakshi*) may join the documentary echoes.
- *Why Odin*: closer to Western culture; Eagle Eye and Sphinx Eye stay, being
  intuitive for a Western audience.
- *Documentary echoes only*, to illustrate the universality of this duality, with
  respect for each culture (symbolic references, not technical terms): **Fuxi and
  Nüwa** (Chinese — two beings whose tails intertwine into one body, often shown
  holding a set square and a compass) and **Ardhanarishvara** (Indian — Shiva and
  Shakti in one body, bound by love: the union *is* the synergy).
- *Superseded reading*: the "bicephalous cyclops" (two heads, one shared body). The
  word **"bicephalous" is retired as a metaphor**; where it survives in names
  (`M3_BicephalousPerspective`, prefix `m3:bicephalous:`), a rename is a separate
  decision (to be weighed with S5-3, which renames prefixes anyway). **Target name
  (Michel, 2026-10-10): `M3_OdinsWisdom.jsonld`**, following the rule that the
  perspective files carry the metaphoric name (`M3_EagleEye`, `M3_SphinxEye`).

**Where it must become explicit** (lot (A) and after):

- `M3_GenesisGrammar` description: M3 is the most abstract layer of the Layer Cake
  M3 → M0 (numbered as in the OMG/UML four-layer metamodel architecture); the three
  perspectives and their three terminology contexts;
- `m3:metaphoricLabel` values: Eagle Eye (`M3_EagleEye`), Sphinx Eye (`M3_SphinxEye`),
  Odin's Wisdom (`M3_BicephalousPerspective`, later `M3_OdinsWisdom`); its `rdfs:comment` points to the metaphoric
  terminology context and states that it is an interpretation;
- the texts of `m3:GenesisExtension` (three perspectives);
- the Bootstrap invariant "Bicephalous basis" → "three perspectives, three terminology contexts" (done in the rename lot R);
- the full explanation (sources, interpretation, echoes) in a rationale `.md` next to
  the M3 ontologies, with a 2–3 sentence version in the `M3_GenesisGrammar` comment.

Also noted for lot (A): `m3:expectedCount` is read by no tool (only the dead
`Ref/M3_GenesisSpace_Ref.ttl`) and duplicates the "Exactly N… Closed set" scope notes
— proposed for removal; the `M3_GenesisGrammar` description is stale ("complete
orthogonal basis… two complementary perspectives", no Gs); `M3_SphinxEye` still lists
`{R,E,V,O,I}` (bare I → S5-1).

### 8.0c Lot (A) as shipped, and the lots it spawned (Michel, 2026-10-10)

Lot (A) delivered decision (A) plus the texts of §8.0b: `m3:ontologyType`, the
scheme and its 11 concepts declared in the apex (split, option c); the five M3 files
typed (GrammarFoundation and GenesisGrammar `m3:Genesis`, the three perspectives
`m3:GenesisExtension`); `m3:metaphoricLabel` (Eagle Eye, Sphinx Eye, Odin's Wisdom);
the `M3_GenesisGrammar` header rewritten (Layer Cake, three terminology contexts); G1b reads the
scheme from the apex (`ext.py` 0.2.0). Gate: M3 G1 4 → 0, shacl_violations 7 → 3.
Found and fixed on the way:

- **"Lambek calculus" was imprecise**: Lambek's 1958 calculus is non-commutative; the
  three TSCG operators are commutative on the types of their monoid, primitive or
  derived → "**commutative Lambek calculus**" in every M3 mention. Precedence
  unchanged and confirmed: **× (Gt) > + (Gm) > | (Gs)**.
- **Gs commutativity contradiction**: `M3_BicephalousPerspective` declared Gs
  `free_monoidal` while `M3_GrammarFoundation` says "All three are associative and
  commutative" → Gs is `free_commutative_monoidal`.
- `m3:expectedCount` removed from all 11 concepts (read by no tool).
- `M3_SphinxEye` `{R,E,V,O,I}` → `{R,E,V,O,Im}` (2 texts; first S5-1 repair).

**Next lots decided** (Michel, 2026-10-10):

1. **Rename lot — `M3_BicephalousPerspective.jsonld` → `M3_OdinsWisdom.jsonld`**,
   with the prefix `m3:bicephalous:` (IRIs, imports, cross-file references, SHACL,
   checkers, Compendium) and the ~15 remaining "bicephalous" texts in M3 prose
   (e.g. `M3_EagleEye` "TSCG Bicephalous Grammar = Gt + Gm", `M3_GenesisGrammar`
   "Bicephalous Coupling"). To be planned together with S5-3, which renames prefixes.
2. **"One role, one property" lot** — `dcterms:description`, `skos:definition` and
   `rdfs:comment` are cumulated on the same nodes (header of `M3_GenesisGrammar`:
   description + comment; SKOS concepts: definition + comment, the latter forced by
   G2, which accepts `skos:prefLabel` for a label but not `skos:definition` for a
   comment). Proposed convention: an ontology file → `dcterms:description` only; a
   SKOS concept → `skos:definition` (meaning) + `skos:scopeNote` (usage), with G2
   accepting `skos:definition`; an OWL term → `rdfs:comment`. Touches the grammar
   (G2) and M3/M2.
   Already applied in lot (A) where no grammar change is needed: the header of
   `M3_GenesisGrammar` (`dcterms:description` only). Known cases for the lot:
   `m3:Genesis` (its `rdfs:comment` repeats the `skos:scopeNote`) and
   `m3:GenesisExtension` (its `rdfs:comment` repeats the `skos:definition`) — kept
   for now because G2 requires an `rdfs:comment` on every TSCG class.
   *Convention approved (Michel, 2026-10-10).* Inventory on `24ebb6e`: 50 nodes cumulate
   two of the three properties — 5 file headers, 12 SKOS nodes (the 11 ontology types +
   the scheme), 33 OWL classes / properties / individuals (31 in M3, 2 in M2). They are
   paraphrases, not copies: each pair is MERGED, node by node, reviewed by Michel.
   Batches: (1) the 5 headers — **done** (no grammar change; gate unchanged); (2) the
   12 SKOS nodes — **done** (structural grammar 0.2.0: G2 accepts `skos:definition`
   for a `skos:Concept` only; 3 new tests; gate unchanged); (3) the 33 OWL terms, in
   two or three packets.
   Batch 2 also found: 14 of 28 `skos:example` named files that do not exist
   (invented or renamed: replaced by the real files, `M0_Tarot` removed, instances
   not yet built marked "(planned)" — future worksites); stale counts in scope
   notes; a copied formula that had drifted ("Homeostasis = A×S×F", HEAD
   `A × St × F | L`). Principle kept: **no counts, alphabets or formulas copied
   into descriptive texts** — they drift. TPACK is a pedagogical method (typed
   Poclet), not a SystemicFramework (Michel, 2026-10-11). Merging also removes the hidden debt in the texts
   (bare S/I, Hilbert-era "ket notation", stale counts).

### 8.0d Rename lot R — `M3_BicephalousPerspective` → `M3_OdinsWisdom` (2026-10-11)

Done: file and README renamed; ontology IRI `m3:odins_wisdom.OdinsWisdom`; prefix
`m3:bicephalous:X` → `m3:odins_wisdom.X` (Michel: no colon inside a namespace path; a
compact IRI keeps exactly one colon, the prefix separator — `m3.odins_wisdom.typeT`
would be a relative IRI); the dangling `m3:bicephalous:Time` (M2) → `m3:odins_wisdom.typeT`;
live references (M3, M2, READMEs, reference corpus, Bootstrap, health map, explorer,
gallery, reasoner test); the "bicephalous" prose of M3 (18 texts, history kept); "lens" →
"terminology context"; the Bootstrap invariant rewritten (it still used the pre-v3.0.0
REVOI names in *-ability*). History (changelogs, dated handovers, `_02_housekeeping`,
snapshots) untouched. Left for lot **R2**: ~45 "bicephalous" adjectives in M2 (21), M1
(3) and 14 M0 instances (23).

### 8.0e Lot P — `m2:producingFunction`, Fm2 combos (2026-10-11)

Found when `owl_reasoning_test` 2.0.0 reasoned M2 with its imports for the first time:
Pellet passed, then Owlready2 failed ("a __bases__ item causes an inheritance cycle").
Cause: `m2:producingFunction` (a data property, `rdfs:domain m2:GenericConceptCombo`) is
used ON the classes `m2:GenericConceptCombo` and `m2:DomainConceptCombo` — the class
became a member of itself (OWL 2 punning). Fixed: it is an `owl:AnnotationProperty`
(documentation about a class: the signature of Fm2 / Fm1m2), no domain. The tool
(2.0.1) now reports such a case as a modelling FAIL, with a negative test.

Same lot (Michel's rule: *a combo formula with no M1 domain is an Fm2*):
`m1:Propagation` and `m1:CascadeAmplification` → `Fm2`, typed
`m2:GenericConceptCombo` (DCC010 18 → 16; 2 SHACL "knowledgeField required"
violations gone; the scalar guard of CascadeAmplification stays, relabelled DCC009 →
GCC009). Found on the way, NOT fixed here:
- **phantom `m2:Cascade`** (Cascade migrated to M1): still referenced in
  M1_Electronics, M1_BusinessModeling, M0 Bmc, TrophicPyramid, KindlebergerMinsky
  (fixed in M1_CoreConcepts) — one more case for lot-NSRESOLVE (with `m2:Interface`,
  `m2:Boundary`);
- **formula copies** in `m1:parentGenericConcepts` that drifted from their parents
  (bare S / I) — same anti-pattern as WS-3 F5; listed in the WS-3 M1_Core scope.

### 8.0f Class/instance separation — lots C1, C2 and C1b (WS-1 B2, 2026-10-11)

**Principle (Michel, 2026-10-11).** Classes and instances are clearly identified and
separated: classes live in M2/M1, instances in M0. A combo is a **derived class**
(`rdfs:subClassOf m2:GenericConceptCombo` / `m2:DomainConceptCombo`), never an instance
of the combo class (`rdf:type`). Documentation about a class is an annotation.

**Measured on HEAD `c87477e`.** 139 M1 combos are punned (`@type [owl:Class,
m2:…ConceptCombo]`): 12 in M1_CoreConcepts, 127 in 14 extensions. Every M1 combo check
selected combos by that `rdf:type` (5 SHACL shapes via `sh:targetClass`, GCC*/DCC* in
`check_M1`). Hidden behind it: in 13 extensions `rdfs:subClassOf` was written as plain
strings — JSON-LD **literals** (the property is not `@id`-coerced), so 196 superclass
links were absent from the graph, 119 of them to `m2:DomainConceptCombo`. The punning was
the only RDF link of those combos to their class; the SHACL shape "subClassOf must point
to m2:DomainConceptCombo" had been flagging it (119 results, counted twice: 238).

**Lot C1 (this lot).**
- the 122 combo-parent strings → `{"@id": …}` (119 `m2:DomainConceptCombo` + 3
  `m1:KnowledgeFieldGenericCombo`, see below); 13 extensions bumped;
- M1 SHACL 1.6.0: shapes 2, 3, 9, 10, 11 target by `rdfs:subClassOf` **or** a legacy
  `rdf:type` (`sh:SPARQLTarget`, UNION) — no focus node lost; `check_M1` 1.6.0 likewise,
  pyshacl `advanced=True`;
- gate M1 `shacl_violations` 684 → 446 (−238 = exactly the 119 repaired links, every other
  shape unchanged). Simulated lot C2 (the 139 `rdf:type` removed): 446, unchanged — the
  new targeting sees the same combos.

**Lot C2 (done, 2026-10-11).**
- `m2:…ConceptCombo` removed from the `@type` of the 139 combos (12 `m2:GenericConceptCombo`
  in M1_CoreConcepts, 127 `m2:DomainConceptCombo` in 14 extensions): `"@type": "owl:Class"`
  alone, the link to the combo class is `rdfs:subClassOf` (an IRI since C1 — in
  M1_CoreConcepts the `@context` already coerces `rdfs:subClassOf` to `@id`). 15 files
  bumped, changelogs trimmed to the 3 most recent entries.
- the punning is now **forbidden**: M1 SHACL 1.7.0 SHAPE 12 `NoComboPunningShape` (targets
  every `owl:Class` plus anything typed by a combo class, so it always has focus nodes) and
  `check_M1` 1.7.0 `CMB001` (ERROR, auto-fix `fix_combo_punning`, which replaces
  `fix_dcc_subclassof` — that fix selected its nodes by the very typing now forbidden).
  Negative tests: `validator/tests/test_m1_combo_punning.py` (7).
- SHAPE 2/3 "Pattern" comments, SPARQL README example 6 (`rdfs:subClassOf`), `check_M1`
  README and toolchain README updated; the principle is a Bootstrap invariant.
- gate unchanged (M1 149 / 1 / 446), as simulated in C1; `check_M1` output identical.
  `TscgPocletMiner/tools/rebuild_m2_corpus.py` reads M2 only: unaffected.

**Lot C1b (done, 2026-10-11).** The 74 non-combo `rdfs:subClassOf` strings (6 extensions:
Biology 22, Electronics 18, Education 11, Mythology 11, music 10, EnergyGenerators 2):
- 69 pointing to a declared parent → IRIs (`m2:GenericConcept` 26, extension-internal parents
  such as `music:Polyphony`, `mythology:MythicalCreature`, `mythology:Deity`, plus
  `m2:Signal`, `m2:Component`, `m2:Process`, `m2:Processor`…);
- the 5 phantom parents, Michel's decisions (2026-10-11):
  - `electronics:ElectronicOscillator`: `m2:Oscillator` → `m1:Oscillator` (Core);
  - `electronics:SignalChain`: `m2:Cascade` → `m1:Cascade` (Core; the known phantom, migrated
    from M2 to M1 on 2026-03-13);
  - `electronics:WaveformMode`: `subClassOf m2:Mode` removed; the N-ary mode is an attribute
    `m2:hasAttribute` typed `m2:ValueSpace` with `m2:possibleValues` [Sine, Square, Triangle,
    Sawtooth, Pulse] — the pattern of `m1:Cascade`;
  - `education:Education`: `m1:KnowledgeField` (retired) → **`m1:Domain`, now declared in
    M1_CoreConcepts** (it replaces `m1:KnowledgeField`; `m2:Domain` of M2_MetaConcepts 14.x
    left with the tensor formalism). `M1_Domains.jsonld` had typed its 22 entries `m1:Domain`
    while the class was declared nowhere;
  - `biology:CellularCommunication`: `m1:CommunicationPattern` **left as a string, pending**
    the **Protocol** candidate (below).
- gate unchanged (M1 149 / 1 / 446); `check_M1` output identical. 7 files bumped.

**Open after C1b.**
- **Protocol** (candidate, Michel 2026-10-11): an attribute of `m2:Workflow` to represent the
  Workflow's use cases in a UML swimlane, i.e. the transitions between the states of a
  statechart triggered by Events (`m2:Event` exists). Once it exists,
  `biology:CellularCommunication` is attached to it. Route: `tscg-m2-candidate-filter`
  (attribute of an existing concept rather than a new GenericConcept?), WS-3.
- **Education duplicate**: `m1:extension:education:Education` (a class, subclass of
  `m1:Domain`) and `m1:domain:Education` (an individual of `m1:Domain` in the registry) name
  the same domain — one is a class, the other an instance: to decide which one stays.
- **retired parent** of the 3 Education combos (`m1:KnowledgeFieldGenericCombo`): unchanged;
  with `m1:Domain` replacing `m1:KnowledgeField`, the natural target is
  `m2:DomainConceptCombo` (raises M1 counts: new focus nodes).

**Lot S (done, 2026-10-11) — statecharts.** `m2:State` is `rdfs:subClassOf m2:Node` (still a
GenericConcept through Node; Michel 2026-10-11): states are the nodes of a statechart, linked
by transitions triggered by `m2:Event`. Same formula as Node for now (`It` → `St × It | L`,
hence `m2:isStereopsic` true and `hasDominantM3` + Structure); family `m2:Ontological` →
`m2:Structural`. M2 16.35.0; gate unchanged. Next on this thread: **Protocol** (use cases of an
`m2:Workflow` in a UML swimlane, on a statechart), then `biology:CellularCommunication`
specialises it (an M1 class: a subclass, not an instance — instances live in M0).

**SC-5 Domain fusion — decision (Michel, 2026-10-11).** Every M1 extension domain is treated
like `education:Education`: an `owl:Class`, `rdfs:subClassOf m1:Domain` (declared in
M1_CoreConcepts since lot C1b; it replaces the obsolete `m1:KnowledgeField`). The obsolete
`m2:KnowledgeField` / `m1:KnowledgeFieldGenericCombo` were NOT migrated (SC-5 still `todo`):
- 11 domain nodes in 8 extensions are still `["owl:NamedIndividual", "m2:KnowledgeField"]`
  (8 NOUN: Biology, BusinessModeling, Economics, Electronics, EnergyGenerators, Geology,
  Music; 3 ADJECTIVE qualifiers: Strategic, Financial, Geological) — `m2:KnowledgeField` is
  declared nowhere; 7 extensions have no domain node (cartography, chemistry, mythology,
  optics, photography, physics, systemic_modeling);
- M1 SHACL SHAPE 4 targets `m2:KnowledgeField`; SHAPE 3 requires the phantom property
  `m2:knowledgeField` on every domain combo;
- the 3 Education combos subclass the obsolete `m1:KnowledgeFieldGenericCombo` → to
  `m2:DomainConceptCombo` (decided; raises M1 counts);
- `M1_Domains.jsonld`: 22 registry entries typed `m1:Domain` (individuals), names not aligned
  with the 15 extensions; `m1:domain:Education` to be removed (only
  `education:Education` kept); DCC010 reads the registry.
Open sub-decisions before the lot: the 3 ADJECTIVE qualifiers; domain classes for the 7
extensions without one; what becomes of the registry entries (with and without an extension)
and of their data (`m1:instanceCount`, `m1:instanceExamples`, `m1:subdomains`…); DCC010's
source of domain names.

**Lot SC-5 (done, 2026-10-12).** Decisions (Michel, 2026-10-12):
- the 11 `m2:KnowledgeField` individuals → `owl:Class`: 8 domains ⊑ `m1:Domain`; the 3
  ADJECTIVE qualifiers ⊑ their noun domain (Strategic ⊑ BusinessModeling, Financial ⊑
  Economics, Geological ⊑ Geology); `m2:knowledgeFieldRole` / `m2:derivedFrom` dropped
  (`m2:qualifier` text kept as `skos:definition`);
- 7 domain classes created (Chemistry, Mythology, Optics, Photography, Physics, Cartography,
  SystemicModeling); every extension now has its domain class `m1:extension:<ext>:<Name>`;
- `M1_Domains` 1.8.0: the 12 entries with an extension removed, their data moved onto the
  extension class (comment only where the extension's was a "Knowledge Field" stub; the
  richer comments of BusinessModeling, Economics, Geology kept — they still say "As a
  KnowledgeField": text for Michel); the 10 others are classes `m1:domain:<Name> ⊑ m1:Domain`
  (Blockchain, ComputerScience, Ecology, Engineering, GameTheory, MusicTheory, Neurobiology,
  Philosophy, SystemsTheory, Television); `m1:ext` dropped;
- `m1:relatedDomains` re-pointed to the extension classes, declared `owl:AnnotationProperty`
  (an object property between classes would pun them); dangling targets
  `m1:domain:Mathematics` (5), `m1:domain:Anthropology` (1);
- the 3 Education combos → `m2:DomainConceptCombo`; their `qualificationFormula`
  "Education ⊙ m2:X" (the KnowledgeField form) → signature `Fm1m2(Education, X)`;
- **no more KnowledgeField** (Michel, 2026-10-12: "il n'y a plus de KnowledgeField, c'est
  Domain"): purged from the live ontology text (M1 comments, M2 `characterizedBy` /
  `NaryAttribute` / header, M3 category-theory examples `Cat_KnowledgeField` → `Cat_Domain`,
  Fm1m2 description); `m2:KnowledgeFieldConceptNote` removed; the phantom property
  `m2:knowledgeField` on 52 M1 classes (Chemistry, Mythology, Optics, Photography, Physics) →
  **`m1:domain`**, declared `owl:AnnotationProperty` in M1_CoreConcepts (IRI of the domain
  class — the same property M0 instances will use). Kept on purpose: history (changelogs),
  `m2:DomainConceptCombo m2:supersedes m2:KnowledgeFieldConceptCombo` (record of the SC-1
  rename), the guards that hunt the old names (DCC000, SHAPE 13). Live layer READMEs reworded
  (Education, Economics, Electronics, the extension template, Core, M2, M3 GrammarFoundation,
  toolchain). Not touched: historical docs (`ontology/docs/*KnowledgeField*`, old Smart
  Prompts, published papers) and tools (`src/`, TscgPocletMiner's `knowledgeFieldCombos`
  JSON key, CanopyGraphVizProto) — follow-up;
- `check_M1` 1.8.0 DCC010 reads the whole class hierarchy under `m1:Domain` (transitive,
  several parents allowed = intersection);
- M1 SHACL 1.8.0: SHAPE 3 loses the phantom `m2:knowledgeField`; SHAPE 4 retired; SHAPE 11 →
  `DomainClassShape` (instance data optional, to be inferred); NEW SHAPE 13
  `NoDomainIndividualShape`. Negative tests: `validator/tests/test_m1_domains.py` (9).
- **Gate M1 moved** (approved by Michel before `--update-golden`): errors 149 → 133 (DCC010
  16 → 0: Music, EnergyGenerators, SystemicModeling were unregistered); warnings 1 → 1;
  shacl_violations 446 → 296 (−150 = the 75 results of the phantom `m2:knowledgeField`
  requirement of SHAPE 3, counted twice by `check_M1`; the 3 Education combos enter SHAPE 3's
  reach with a valid `Fm1m2` signature: 0 new result).

**Lot SC-5b (done, 2026-10-22).** Decision table
`WS-5/SC-5b/SC-5b_Subdomains_Decision_Table.xlsx` (28/28 decided) + Michel 2026-10-14/15/22.
- **Created 32 domain classes** (label + `rdfs:subClassOf` + `skos:closeMatch` OpenAlex when
  known; no definitions — Q7; current IRI convention — Q6): the 26 KEEP lines and the parents
  Mathematics, Game, Card Game, Vision Science (OpenAlex 2809), Condensed Matter Physics
  (3104), Electronic Music. Decision Theory ⊑ Mathematics with closeMatch OpenAlex field 18
  (Michel 2026-10-15). Finance not created (Q10). Geology gets closeMatch OpenAlex field 19.
- **Relinked**: Blockchain ⊑ ComputerScience, GameTheory ⊑ Mathematics, MusicTheory ⊑ Music,
  Optics ⊑ Physics. The 5 dangling `relatedDomains` → Mathematics now resolve.
- **Deleted**: `m1:subdomains` (22 domain classes), the extension-local lists
  `physics:subdomains` (6 combos, which stay in Physics) and `education:subfields`; the
  adjective classes `business_modeling:Strategic`, `economics:Financial`,
  `geology:Geological` (Q4); the string `m1:domain` on `optics:Optics_Domain`. No stored
  subdomain list remains in M1: subdomains are inferred from `rdfs:subClassOf`.
- **Rule (Michel, 2026-10-15): a domain and a combo never share a local name.** The domain
  carries the discipline, the combo the phenomenon or process (test: "we study <combo> in
  <domain>" must make sense). Applied: the combo `education:InstructionalDesign` becomes
  `InstructionalDesignProcess` and the IRI goes to the new domain; its signature
  `Fm1m2(Education, S × D × F)` becomes `Fm1m2(Education, Workflow, Composition)` (the two
  GenericConcepts its comment names). NS-SEP will put both in the same prefix, where a
  collision would become invisible.
- **Gate M1** 133/1/296 → 132/1/294: the one repaired formula (−1 DCC006, −1
  `ComboFormulaShape` counted twice by `check_M1`); per-shape comparison on the 14 changed
  files: nothing else moved. Tests `test_m1_domains.py` 0.2.0: fixtures moved from the
  deleted `Geological` to `biology:Endocrinology` (two hops: ⊑ Physiology ⊑ Biology).
- **Pellet reasoner**: PASSED on the 6 key files (M1_Domains, Biology, Physics, Education,
  Optics, music), run locally by Michel 2026-10-22 (needs Java 25).

**Open after SC-5b.**
- **Lot NS-SEP** (next): one prefix per defining file (`m1.domains:`, `m1.<ext>:`).
- **M0 lot** (rule, Michel 2026-10-12): an M0 instance designates its domain by the IRI of a
  domain class, never a string; `m1:domain` in 42 instances is free text today ("Optics /
  Color Science", "TSCG", …) → mapping table, then a check (M0 SHACL / check_m0) with a
  negative test; then `m1:instanceCount` / `m1:instanceExamples` and the registry header
  counts are deleted (inferred). `m1:domain` on an individual → annotation with IRI value.
- name pair to settle: `SystemsTheory` vs `systemic_modeling:SystemicModeling` (Q2: two
  roots, SystemicModeling requires SystemsTheory — SC-5c); missing `Anthropology`.

**Found while doing C2 (not fixed).** The validator engine runs pyshacl with
`advanced=False` (`validator/checks/shacl_runner.py`): the `sh:SPARQLTarget` combo targets
introduced in M1 SHACL 1.6.0 are not executed on the engine path (`tscg_validator.py
--layers M1 --shacl` reports 2 results where `check_M1 --shacl`, the gate's reference, has
446). The gate is not affected (M1 counts come from `check_M1`); the engine and the
LayerCake Health Map are, for M1. Fix = `advanced=True` (per grammar or global) — it moves
the engine's M1 numbers, so a separate lot.

**Pellet observations on M1_Chemistry + imports (2026-10-11, inferences, not failures).**
Input for part (a); class/instance mixing seen by the reasoner:
- properties also inferred as individuals (`owl:Thing`): M2 `hasPolarity`, `isStereopsic`,
  `arity`, `cardinality`, `valueRange`, `positivePole`/`negativePole`, `producingFunction` and
  `morphism_emergence` (both already annotations), `KnowledgeFieldConceptNote`; M3
  `grammar_foundation:*` (`dualityOperator`, `Fm2`, `Fm1m2`, `monoidalProduct`,
  `intersubjectiveBenchmark`, `defeasibilityStatus`);
- M3 primitive types `eagle_eye:typeA/S/F/I/D`, `sphinx_eye:typeR/E/V/O/Im` declared
  `owl:DatatypeProperty` AND inferred instances of `MonoidalType` (same mix on M3; also the
  names of the planned `typeS`/`typeI` renaming);
- the 11 M3 ontology types inferred `skos:Concept` (consistent with
  `m3:TscgOntologyTypeScheme`; they are also individuals of `TscgOntologyType` — to check,
  not necessarily a defect);
- 7 M2 concepts inferred `GenericConceptPair` (Activation, Coding, Composition, Convergence,
  FeedbackLoop, Fusion, Synergy) without being declared so — find the axiom; review with WS-3.

**Found, not fixed (follow-ups).**
- **C1b** — 74 non-combo `rdfs:subClassOf` strings in 6 extensions (same literal defect;
  parents such as `m2:GenericConcept`, `m1:extension:music:Polyphony`, and phantoms
  `m2:Cascade`, `m1:CommunicationPattern`, `m1:KnowledgeField`).
- **retired parent** — `m1:extension:education:EducationalBalance`, `EducationalTradeOff`,
  `EducationalSynergy` are `rdfs:subClassOf m1:KnowledgeFieldGenericCombo`, a class retired
  in February 2026 (now declared nowhere): they are outside every combo check.
- **(a) M2** — 1110 uses of data/object properties placed on M2 classes (`hasExample`,
  `hasDominantM3`, `hasStructuralGrammarFormula`, `hasFamily`, `hasPolarity`, `eagleView`,
  `sphinxView`, `isStereopsic`…): re-declare the documenting ones as
  `owl:AnnotationProperty`. Separate lot.

### 8.0g Lot K0 — the vocabulary debt made visible (2026-11-01)

**Why.** Michel, 2026-11-01: lower the number of bare keys *without masking the debt —
reveal more of it if needed*. D1 counts a key only when it has no `:` and is not a
`@context` term; so adding `"role": "m2:role"` to a `@context` made a D1 vanish while
`m2:role` was declared nowhere — a **phantom predicate**, counted by no tool. Measured on
HEAD `5b59b5c`: only **165 properties** are declared in the whole M3–M1 stack; among the
phantoms are central properties — `m1:structuralGrammarFormula` (15 M1 files, constrained by
several SHACL shapes), `m2:perspective`, `m2:possibleValues`, `m2:mobilizes`.
*(Correction 2026-11-01: an earlier wording of this paragraph, and the K0 commit message,
also listed `m2:eagleView` — it is declared (`owl:ObjectProperty`); only the keys INSIDE its
values are bare.)*
And M1/M0 were gated only by `check_M1` / `check_m0`, which never see the document plane:
their bare keys (and, in M0, 28 files a strict JSON-LD processor rejects) could grow unseen.

**What (no data changed).**
- **G8** in the EXT family (`checks/ext.py` 0.3.0, engine 0.5.0): a TSCG-namespace
  predicate used in a file's expanded graph but typed **as a property** in no file of the
  declaration corpus (every governed M3/M2/M1 file + `M0_Common`, whatever `--layers`
  says) nor in the file itself. ERROR; one finding per (layer, predicate), counted as
  DISTINCT predicates (one declaration repairs all uses), `triples` and owning `subjects`
  in the report. Blind (empty corpus) = ERROR. 5 negative tests, including the escape
  hatch itself (same key: bare → D1; `@context` only → G8; declared as a property → 0;
  declared as a class → still G8).
- **Gate** (`run_all_layers` 1.5.0): M3/M2 errors include G8 (141 → 209, 1 → 169). M1 and
  M0 gain a separate **`engine` section** (doc + ext, no SHACL), compared exactly — the
  historical counters keep their meaning. First capture: M1 D1 1268, G8 397, D5 2, G5 1,
  G6 1; M0 D1 6364, G8 1162, D7 28, G5 129, CTX-5 42, AXIS-2 10, D5 6, CTX-1 1, G6 1. The
  gate fails on an unfrozen section; a mutation (a `@context`-only key in M1_music) moves
  M1 engine G8 397 → 398.
- **Health Map** 0.5.0: G8 colours every node that uses a phantom predicate (nested
  objects resolved to their owning node), on all layers. Green cells: M2 52 → 26, M1 167 →
  76, M0 6 → 0 — the debt was there, it is now on the map.
- **Rule** in the Bootstrap hard invariants ("Every term used is declared").

**Repair rule from now on.** A D1 repair is valid only if G8 does not rise: delete the key,
map it to an existing property, or declare it as a property (label + type) in the file
that owns it. NS-SEP (renaming ~1,400 IRIs) is now also guarded by G8: a rename that
breaks a declaration/use pair shows up as +G8.

**Follow-up (2026-11-01, Michel: close risk n°1 now).** Declaring a key with a token
comment would silence G8 without documenting anything — the debt under another rug. The
structural grammar `grammars/M3_Structural_Schema_shacl.ttl` 0.3.0 adds to G2
(TermDocumentationShape, M3 + M2) a **hollow-comment** constraint: blank, identical to the
label, under 3 words, or a placeholder (TODO/TBD/FIXME/XXX/N/A/"…"). Measured on HEAD
`d1a7a1b` first: 0 hollow comments in M3/M2 (shortest: 3 words) — no frozen count moves; a
pure guard. 5 negative tests (test_structural_grammar 0.3.0, 28/28), including the risk
itself: a key declared with comment "TODO" → G8 unchanged, G2 +1, the gate fails.
**Not covered yet: M1 and M0** (G2 is registered for M3/M2 only): before any lot that
declares properties there (e.g. `m1:structuralGrammarFormula`), register the same guard
for those layers.

**Next (lot K1, the first reduction).** `m2:eagleView` / `m2:sphinxView`: 423 bare keys
(31 % of M2; eagleView 209, sphinxView 214) in four repeated keys — `basis` (always "ASFID" under eagleView), `status`
("IMMUTABLE" 58 of 67), `role` ("Measure observable phenomenon" 30×), `formula` — inside the values of two
DECLARED properties. Decision table per key for Michel. Then
`m2:possibleValues` (404 bare keys).

### 8.0h Scoring family retired — M0 lot (2026-11-15)

**Decision** (Michel, 2026-11-15): no scores, no epistemic gap (δ₁), no focal score (δ₂).
Epistemological reason: a model is not legitimate to evaluate itself — a mock-up no more
than the toolkit; evaluation is subjective and belongs to the user and the observers,
outside the model (`docs/CoreHypotheses/LayerCake_Models_The_Kit.md` §6). Definitions are
**deprecated** (kept, with the reason); their **uses are deleted**. Study and decisions:
`ontology/docs/_01_Worksite/WS-15/` (worksite WS-15, id chosen by Michel 2026-11-15).

**Done in this lot (M0):**
- `M0_Common` 1.8.0: 40 nodes `owl:deprecated` (the ten scores, the two means,
  `m0:epistemicGap`, spectral and focal classes and properties, scoring status,
  `m0:scoreJustification`, `m0:ScoringProperty`, `m0:FocalProperty`), each with the reason
  in `rdfs:comment`; `m0:InstanceProperty` kept as the empty generic hook.
- 42 instances + the StroboscopicYinYang UserGuide sample: 347 JSON members deleted (all
  uses of those terms, their `@context` coercions, the 9 gap objects, Bmc's emptied
  `m0:scoringJustification`). Edited as text (minimal diff), each file checked against a
  JSON-level deletion. No per-instance changelog entry was added (it would rotate the
  3-entry changelogs and move C12, as in WS-1 lot 1i): this section is the record.
- check_m0 1.8.0: C10, C11 retired with their terms; **C16** added (any use of a
  deprecated `M0_Common` term = FAIL; set read from `M0_Common`; negative tests
  `check-M0/test_check_m0_c16.py`) — at 0. M0 SHACL schema v1.9: the score shapes removed.
- Gate: M0 errors 117 → 112 (C10 −2, C11 −3); engine D1 6364 → 6273, G5 129 → 123,
  G8 1162 → 1123 — repairs by deletion, no finding rose (per-key comparison with HEAD).
  Reasoner: `M0_Bmc` FAILED → PASSED (its score justifications were strings against the
  `xsd:float` range); `M0_Common` PASSED; sweep 42/43 (Yggdrasil ERROR, pre-existing).

**Left, and how it is measured** (debt honesty: not moved out of sight):
- **Cross-layer window**: M3 and M2 still state the scoring (formulas in prose, the
  "evaluation at M0" role of the primitives, `intersubjectiveBenchmark`,
  `defeasibilityStatus`, `m2:hasEpistemicGap`, the δ₁ phantoms). Next lots, waiting for
  Michel's wording (D4, D14, D20 of the study). Measured by
  `delta1_inventory.py` sections B and F.
- **Ad hoc score encodings** that are not uses of `M0_Common` terms: `A_score`… objects,
  `asfidState`, numbers inside ASFID/REVOI analyses, local `m0.<instance>:…Score`,
  `m0:dominantASFID`, the `A_score` @context aliases (C07). Next M0 step, with a rule for
  the qualitative text that sits next to the numbers (to decide). Measured by
  `delta1_inventory.py` section F.
- Producers outside the gate: the gallery radars and δ badge, the simulation score panel
  template, the instance-pipeline and simulation skills, PocletMiner / PocletGenerator,
  `modernize_m0.py`, `migrate_m0_to_v1_5.py`.

### 8.1 S5-1 — primitives always suffixed

Rule: the ambiguous letters are always qualified by their monoid —
Gt **A St F It D**, Gm **R E V O Im**, Gs **T K Ss L** (plus the Choice options `_< _>`).
No bare `S` or `I` anywhere: formulas, alphabet listings, prose.

- Related: **SC-2** "monoid-qualification of atoms" is marked *done* in
  `worksite.yaml` (gauge NOT-1 = 0, `check_M1`). Yet a scan finds **216** bare
  `S`/`I` tokens in formula-valued keys, in **23** files (ontology 128, instances 88)
  — e.g. `M1_CoreConcepts` `S × I × A`, `M1_Electronics` `S × It × D × F` — and the
  M2 header itself still lists `{A,S,F,I,D}` and `{T}`. **NOT-1 does not bite on
  every formula key**: a check that stopped biting, to investigate first.
- Some hits are not primitives (variables `S₁…Sₙ`, colour formulas): the gauge
  must tell them apart.
- Also found (2026-10-10): IRIs `m3:eagle_eye:typeS` and `m3:eagle_eye:typeI` (the
  Gm side already has `m3:sphinx_eye:typeIm`) — a rename, with cross-file references;
  `functor_role` blocks of `M3_EagleEye` / `M3_SphinxEye` write `F_S`, `F_I`;
  `m3:typeSymbol` examples "A, S, R, V" and "A × S × F".
- **Acronyms too** (Michel, 2026-10-11): `AStFItD`, `REVOIm`, `TKSsL` in prose — S and
  I exist in several monoids. Measured 2026-10-11 (archives excluded): `ASFID` ≈ 3 260,
  `REVOI` ≈ 2 250, `TKSL` 85 occurrences. **Prose only**: identifiers are NOT renamed
  (`m0:asfidScores`, `asfidContribution`, `asfidMean`, `m2:dominantASFID`,
  `revoiAnalysis`…).
- Owner: SC-2 reopened (or a new SC id), M1/M0 repair after the gauge.

### 8.1b S5-1b — M0 primitive scores (`m0:asfidScores`, `m0:revoiScores`)

> **SUPERSEDED (2026-11-15)**: the scores are retired (§8.0h). The target format below is
> kept for the record; it will not be built.

> **Overlap (found 2026-10-11)**: WS-10 item NS-4 already plans the scores as a shared
> vocabulary (`m0:scoreA`…, M0_Common). The key names must be reconciled with the
> target below before either lot runs.

Target format (Michel, 2026-10-10): one associative array per grammar, keys suffixed —
`{"A", "St", "F", "It", "D"}` and `{"R", "E", "V", "O", "Im"}`, values in [0,1].

- Today only **9 of 43** instances carry scores, in **two formats**: `{A, S, F, I, D,
  mean}` / `{R, E, V, O, I|Im, mean}`, and `{A_score, S_score, F_score, It_score,
  D_score}` + `*_justification` / `{R_score, E_score, V_score, O_score, It_score}`.
- **Error, not only a missing suffix**: in 5 instances the Interoperability score
  (REVOI) is stored under `It_score` — the suffix of Information (ASFID).
- **Invisible to the graph**: the keys are declared in no `@context` (bare keys,
  dropped on JSON-LD expansion; part of the M0 bare-key gauge whose owner is still
  to decide) — SHACL and the reasoner cannot see the scores.
- Readers to update with the keys: `cli_tools/regenerate_simulation_gallery/
  generate_index.js`, `lib/simulation/FourLegs/transistor_sim.py`,
  `complex_chemical_synapse_sim.py`, `ontology/toolchain/check-M0/
  migrate_m0_to_v1_5.py`, `ontology/toolchain/modernize_m0.py`.
- Open: drop `mean` (derived, drifts when a score changes)? Where do the
  justifications live? Declare the keys as terms so that the graph sees the scores?
- **Status of the scores** (Michel, 2026-10-10, now in the Gt/Gm headers): provisional
  — stipulated by the TSCG Architects (KitArchitect role), not yet validated outside
  that role; credibility by accretion (`intersubjectiveBenchmark`,
  `defeasibilityStatus`); not factual measurements.
- **Notation `F_x` retired** (Michel, 2026-10-10): the "evaluation functors"
  F_A … F_Im are only the theoretical name of the score components and are
  confusable with `Fm2` / `Fm1m2` (which are not functors). Say "primitive score".
  Still to clean: the `functor_role` blocks, and the `Fm2` definition ("the word
  'functor' stays reserved for M0 dimensions").

### 8.2 S5-2 — `m1` only, no `m1core`

- In canonical M1 the `@context` side is done (CTX-4/CTX-5, 2026-10-03).
- Still **109** occurrences in **15** files: 11 M0 poclets (ColorSynthesis,
  Counterpoint, ExposureTriangle, FireTriangle, FourStrokeEngine, KindlebergerMinsky,
  MtgColorWheel, NakamotoConsensus, PlateTectonics, Transistor, TrophicPyramid),
  `M0_Common`, `M2_GenericConcepts`, `M1_Economics`, and
  `docs/M1_CoreConcepts_NuclearUpdate.jsonld`. Top term `m1core:Accretion`
  (dangling, already parked → B1).
  *(2026-11-01: `docs/M1_CoreConcepts_NuclearUpdate.jsonld` removed by the ontology/docs
  housekeeping round 2 — 14 files remain; the 109 count included it and is a dated
  snapshot, not re-measured here. The gate never read that file: no frozen count moves.)*
- Owner: WS-10 (M0 namespaces) / CheckM0 campaign; M1/M2 hits in a small lot.

### 8.3 S5-3 — no double-colon names

Target form (Michel, 2026-10-08): **`m3:eagle_eye.EagleEye`** — the prefix keeps its
colon (JSON-LD CURIE), the rest is dot-separated.

**Form confirmed (Michel, 2026-10-11)** after a contradiction was found: on 2026-10-03
(WS-5 scoping §4, HandOver 10-03) the Eye terms were to move under their own document
namespace — `m3.eagle_eye:` → `M3_EagleEye.jsonld#` (IRI = document URL, linked to lot
1k). **That form is superseded**: the target is `m3:eagle_eye.EagleEye` (prefix `m3:`,
dotted local part), and the Gs prefix is `m3:odins_wisdom.X` (rename lot R). The M0
convention `m0.<instance>:Concept` (WS-10 NS-2, Bootstrap invariant) is a different
form and is not changed by this decision.

- **2 399** occurrences in **42** files (ontology 2 187, instances 212). Largest
  families: `m1:extension:…`, `m3:eagle_eye:…`, `m0:yggdrasil:…`,
  `m3:sphinx_eye:…`, `m3:category_theory:…`, `m1:domain:…`,
  `m3:grammar_foundation:…`.
- Not covered by CTX-5 (which removed colon-named `@context` terms, not identifiers).
- The largest of the three, and it renames IRIs: it touches every cross-file
  reference, the SHACL grammars, the checkers and the Compendium. Plan per family,
  with the gate and G1b/G5 as the safety net.
- Owner: new worksite (proposed WS-1 follow-up, naming consistency).

## Changelog

- **1.24.0 (2026-12-05)** — §4: WS-3 GS-8 `Workflow = St × D × F | R + V` (M2 16.50.0) resolves
  Behavior / Workflow; the Modularity / Representation group (resolved by GS-7, 2026-12-01)
  removed from the list. Re-measured: 10 groups / 32 concepts. Guideline 4 of
  `OntologyModeling_Guidelines.md` reversed to "Identical Formulas Are Debt" (it still said
  the opposite).
- **1.23.0 (2026-11-28)** — §4: identical formulas are debt (WS-3 R4 revised, Michel);
  13 collision groups measured, 12 after GS-5 (`m2:Observer`). M2 16.46.0: `m2:produces`
  → `m2:generates` (declared), `m2:implementsProcess` annotation property; gate M2 D1 −7,
  G8 −1 (deliberate repairs). Risk recorded on `m2:triggers` / `m2:triggeredBy`.
- **1.22.1 (2026-11-15)** — §8.0h: the scoring-retirement worksite is WS-15 (folder renamed from `WS-TBD_EpistemicGap/`).
- **1.22.0 (2026-11-15)** — Gate 1.8.0: section PATH_CHECK (`path_check.py`, PC1 naming
  norm, PC2 disk vs git case, PC3 case collisions, PC4 wrong-case references). First
  capture 7 (all PC4), then repaired to 0 — among them the GitHub Pages link
  of the Vco simulation in the TrophicPyramid simulation registry (folder written in
  lowercase). The M0
  reasoner sweep now lists its files from git. Same day: 6 instance folders renamed to
  an initial capital (Kidneys, Raas, Tpack, Yggdrasil, Iching, Vsm).
- **1.21.0 (2026-11-15)** — §8.0h: scoring family retired, M0 lot (40 `M0_Common` terms
  deprecated, their uses deleted from 42 instances, C10/C11 → C16). Gate: M0 errors −5,
  engine D1 −91, G5 −6, G8 −39 (deletions). Reasoner: Bmc PASSED. §8.1b superseded.
- **1.20.0 (2026-11-08)** — §5: the M0 reasoner sweep enters the gate (`--reasoner`, frozen
  2/43); the 22 misbound `m0:` are C02 (already counted).
- **1.19.0 (2026-11-08)** — §5: Fm2 notation (argument blocks), GCC009 5 → 1; the structured
  RDF form of the signature recorded as a follow-up (needs the `possibleValues` bare keys
  repaired first).
- **1.18.0 (2026-11-08)** — §5: M0 reasoner campaign, 41/43 PASSED; three mechanical
  causes repaired (23 files); left: Bmc, Yggdrasil, 22 instances with `m0:` misbound,
  `m0:epistemicGap` as an object in 9. Gate: C09 −6, C15 −3, C12 −1 (repairs).
- **1.17.0 (2026-11-08)** — §5: M0 OWL consistency measured for the first time (17/43
  PASSED); root cause in `M0_Common` (`owl:oneOf` not written as lists) fixed in 1.7.0;
  xsd:double/xsd:float on Thermostat fixed. No gate count moved.
- **1.16.3 (2026-11-01)** — §5: retired vocabulary in the narrative docs of the instances
  measured (75/140 `.md`, 1605 markers, 1347 `⊗`), including the 3 analyses moved from
  `ontology/docs`. No count moved.
- **1.16.2 (2026-11-01)** — §5: M0 references to M1 concepts declared nowhere (found by the
  ontology/docs housekeeping round 2), routed to lot M0; §8.2: the docs copy of
  NuclearUpdate removed (14 files). No count moved.
- **1.16.1 (2026-11-01)** — §8.0g follow-up: G2 refuses hollow comments (grammar 0.3.0),
  no count moved; M1/M0 not covered yet.
- **1.16.0 (2026-11-01)** — §8.0g lot K0: G8 phantom predicates (engine + gate + Health Map),
  M1/M0 engine plane frozen (D1, D7, G5, G8…); rule "every term used is declared" in the
  Bootstrap; gate M3 errors 141 → 209, M2 1 → 169 (G8, no data changed); next: K1, NS-SEP.
- **1.15.0 (2026-10-22)** — §8.0f lot SC-5b done (32 domain classes, 4 relinks, stored
  subdomain lists and 3 adjective classes deleted; rule: a domain and a combo never share a
  local name; gate M1 133/1/296 → 132/1/294); next: NS-SEP, then the M0 lot.
- **1.14.0 (2026-10-12)** — §8.0f lot SC-5 done (domains are classes ⊑ `m1:Domain`; registry,
  DCC010, M1 SHACL 1.8.0; KnowledgeField purged, `m2:knowledgeField` → `m1:domain`; gate M1
  149/1/446 → 133/1/296); open: SC-5b, M0 domain IRIs rule, name pairs, tools/old docs.
- **1.13.0 (2026-10-11)** — §8.0f lot S done (`m2:State` ⊑ `m2:Node`, formula and family
  aligned on Node); SC-5 decision recorded (extension domains are subclasses of `m1:Domain`),
  measured scope and open sub-decisions.
- **1.12.0 (2026-10-11)** — §8.0f lot C1b done (69 strings → IRIs, phantoms
  `m2:Oscillator`/`m2:Cascade` → `m1:Oscillator`/`m1:Cascade`, `m2:Mode` → ValueSpace
  attribute, `m1:KnowledgeField` → `m1:Domain` declared in Core); Protocol candidate;
  Education duplicate; gate unchanged.
- **1.11.0 (2026-10-11)** — §8.0f lot C2 done (combo punning removed from 139 combos and
  forbidden: M1 SHACL SHAPE 12, `check_M1` CMB001; gate unchanged); engine `advanced=False`
  finding; Pellet observations on M1_Chemistry recorded as input for part (a).
- **1.10.0 (2026-10-11)** — §8.0f class/instance separation: principle (Michel), lot C1
  (combo `subClassOf` strings → IRIs, combo checks retargeted; M1 SHACL 684 → 446), lot C2
  planned, follow-ups C1b, retired parent `m1:KnowledgeFieldGenericCombo`, M2 part (a).
- **1.9.0 (2026-10-11)** — §8.0e lot P (`producingFunction` annotation, Fm2 combos,
  phantom `m2:Cascade`, drifted formula copies); DCC010 row 18 → 16.
- **1.8.0 (2026-10-11)** — rename lot R (§8.0d); "lens" → "terminology context" (§8.0b);
  S5-1 extended to acronyms (AStFItD, REVOIm, TKSsL), prose only.
- **1.7.0 (2026-10-11)** — S5-3 form confirmed (`m3:eagle_eye.X`, `m3:odins_wisdom.X`;
  the 2026-10-03 `m3.eagle_eye:` form superseded); S5-1b overlaps WS-10 NS-4; WS-3 L
  cluster and WS-13 registered (documentation lot of the 2026-10-11 HandOver).
- **1.6.0 (2026-10-11)** — "one role, one property" batch 2 done (12 SKOS nodes,
  grammar 0.2.0); WS-3 gauge adopted without target, dependency S5-1 → WS-3; §6 q3
  answered; TPACK not a SystemicFramework.
- **1.5.0 (2026-10-10)** — "one role, one property": convention approved, inventory
  (50 nodes), batch 1 (5 headers) done; §8.1 S5-1 additions; new §8.1b S5-1b M0
  primitive scores (two formats, Interoperability stored as `It_score`, invisible to
  the graph; provisional status; `F_x` notation retired).
- **1.4.0 (2026-10-10)** — §5 tooling debt: `owl_reasoning_test.py` 2.0.0 (imports
  resolved locally; inconsistency no longer disguised as a Java error).
- **1.3.0 (2026-10-10)** — §8.0c: lot (A) as shipped (commutative Lambek calculus, Gs
  commutativity contradiction fixed, `expectedCount` removed, first S5-1 repair) and
  the two lots it spawned: rename to `M3_OdinsWisdom`, "one role, one property".
- **1.2.0 (2026-10-10)** — §8.0b: the three perspectives and their three lenses
  (structural, epistemological, metaphoric). Metaphoric lens: Odin's two eyes (Eagle
  Eye = Territory, Sphinx Eye in Mímir's well = Map), Odin's Wisdom = the product of
  the fusion (Stereopsis; target file `M3_OdinsWisdom`), Synesthesia = Φ / Ψ,
  sacrifice / wisdom polarity; Chinese and Indian documentary echoes;
  "bicephalous" retired as a metaphor (double meaning found on HEAD).
- **1.1.0 (2026-10-08)** — §8 added: decision (A) on M3 ontology types and three new
  worksites noted by Michel (S5-1 suffixed primitives, S5-2 `m1core` → `m1`, S5-3
  double-colon names → `prefix:a.B`); §7.1 progress (lots 2a and 2b-M2).
- **1.0.1 (2026-10-06)** — map renamed "LayerCake Health Map" (Michel):
  `tscg_layercake_health_map.py`, snapshots in `LayerCakeHealthMap/`. The first snapshot
  carried `518df42`, a local commit that never reached `main` (the pushed equivalent
  has another SHA): replaced by a snapshot of `ce88ccd`, same counts.
- **1.0.0 (2026-10-06)** — created (decision (c): this master-level document now,
  the worksite-map resync later). Map generated by `tscg_debt_map.py` 0.3.2.
