# `m3:Application` (new ontology type) and `m3:ArtifactKind` / `m3:ArtifactStage` (new facets)

**Version**: 0.3.2
**Date**: 2026-12-08
**Author**: Echopraxium with the collaboration of Claude AI
**Project**: TSCG (Transdisciplinary System Construction Game)
**Change type**: M3 vocabulary — one new ontology type (replacing `m3:TscgTool`) and two
new facets on the existing `m3:Facet` mechanism
**Status**: PROPOSITION — no ontology file edited; pending Michel's sign-off before graving
**Read at HEAD**: `768a799` (2026-12-07) — `M3_GenesisGrammar.jsonld` v4.23.0,
`M3_GrammarFoundation.jsonld`, `check-M0/M0_Instances_Schema_shacl.ttl` v1.11

> **Changelog of this note**
> - 0.3.2 — *MolecularAlchemy* retyped `m3:Application` (Michel): its scope (organic
>   families, inorganic acids/bases/salts, glycolysis / Krebs / gluconeogenesis metabolites,
>   biopolymers) is a designed construction kit, not a minimal system. `ArtifactKind`
>   widened to also qualify an Application's own form.
> - 0.3.1 — `CanopyGraphVizProto` decided: stays a Poclet, `ArtifactStage` = Prototype
>   (Michel) — first carrier of `ArtifactStage`, which is therefore no longer deferred.
> - 0.3.0 — `m3:Application` becomes an ontology **type** (Michel); `m3:TscgTool`
>   deprecated in its favour; value `Application` removed from `ArtifactKind`;
>   "Perimeter / DogFooding" resolved without a new facet.
> - 0.2.0 — §`TscgTool` decomposition added.
> - 0.1.1 — `ArtifactMaturity` renamed `ArtifactStage` (Michel).
> - 0.1.0 — `ArtifactKind` facet proposed (Michel's first idea: a `Prototype` type).

---

## 1. Trigger

The poclet candidate *MolecularAlchemy* (an "Alchemy"-style construction game where
atoms assemble into monomers, then biopolymers, seen in 3D) is a **Poclet by its
subject** (a valence-governed assembly system) and a **game by its form**.
`m3:ontologyType` cannot say both: it is single-valued (`sh:maxCount 1` in the M0 gate)
and classifies *what is modelled*, not *what is delivered*.

Michel's first idea was a `Prototype` type with sub-facets (game, simulation,
application, PoC). Working it through separated **two relations between a model and a
piece of software**, which belong to two different axes.

## 2. The two relations (the core of this note)

| Relation | Example | Axis |
|---|---|---|
| The software **represents** the subject — the subject exists without it | the Fire Triangle simulation; the MolecularAlchemy game (subject: chemistry) | **form** → facet `m3:ArtifactKind` |
| The software **is** the subject — the M0 models the application itself, as a designed system | TscgPocletMiner, TscgOntologyExplorer; Michel's other applications | **what is modelled** → type `m3:ontologyType` = `m3:Application` |

Both can coexist on different instances; neither replaces the other.

Test case, as decided: `M0_MolecularAlchemy` = **`m3:Application`** +
`m3:artifactKind.Game` (Michel, 2026-12-08). Its scope grew into a construction kit
(organic families, inorganic acids/bases/salts, the metabolites of glycolysis, the Krebs
cycle and gluconeogenesis, biopolymers): what is modelled is the designed kit — its
assembly rules, catalogue and levels — not one minimal system. The mechanisms it
stages (valence-governed assembly, condensation polymerisation, emergence by linkage
geometry) remain separate Poclet candidates, extractable later.

## 3. New ontology type `m3:Application`

Free at HEAD (only properties such as `m0:primaryApplication`, `m3:tscgApplications`
exist; no `m3:Application` class). Sketch, mirroring the other members of
`m3:TscgOntologyTypeScheme` in `M3_GrammarFoundation`:

```json
{ "@id": "m3:Application", "@type": ["owl:Class", "skos:Concept"],
  "skos:inScheme": { "@id": "m3:TscgOntologyTypeScheme" },
  "skos:topConceptOf": { "@id": "m3:TscgOntologyTypeScheme" },
  "skos:prefLabel": "Application",
  "skos:definition": "M0 ontologies of a designed software application, modelled as a system: the software IS the subject of the model (not a representation of another subject — that relation is the m3:ArtifactKind facet). Its designer knows its internals; like any system it is characterised by ASFID and REVOI. Its field of application is given by m1:domain and its users by the m3:Audience facet.",
  "skos:scopeNote": "Open-ended set, any domain. An application whose subject is the TSCG framework itself (former m3:TscgTool) is an Application with m1:domain \"TSCG\" and Audience KitArchitect / KitCrafter. Boundary with m3:RealWorldSystem: an Application is a designed artifact modelled from the inside by its maker; a widely deployed system analysed from the outside, with its stakeholders, is a RealWorldSystem.",
  "m3:layerOrder": 4,
  "skos:related": [{ "@id": "m3:Poclet" }, { "@id": "m3:RealWorldSystem" }],
  "rdfs:subClassOf": { "@id": "m3:TscgOntologyType" } }
```

(`skos:notation`, `m3:semanticSignature`, `skos:example` to be filled at graving,
reading the conventions of the scheme at HEAD.)

### 3.1 `m3:TscgTool` deprecated

`m3:TscgTool` packs three characteristics into one type value; each already has an
axis at HEAD:

| Packed in `m3:TscgTool` | Carried by |
|---|---|
| "a software application" | type `m3:Application` (this note) |
| "its subject is TSCG itself" | `m1:domain` — all five tool instances already declare `"TSCG"` |
| "used by its own makers" (*dogfooding*, "internal use") | `m3:Audience` — KitArchitect / KitCrafter (WS-12 defaults for tools) |

So: `m3:TscgTool` gets `owl:deprecated true` and `dcterms:isReplacedBy m3:Application`
(the repo's usual retirement pattern — to be checked at graving), and is too narrow to
stay a type (Michel: "trop spécialisé").

**No `Perimeter` facet.** "DogFooding" is fully expressed by `m1:domain "TSCG"` +
Audience makers; a dedicated facet would fail the orthogonality criterion (its value
would be fixed by `m1:domain`). Naming note anyway: `m3:Scope` is unavailable —
`m2:Scope` (`St × It × A | R + V`) and `m0:scope` exist at HEAD.

`M0_TscgCanopyGraphVizProto` (a graph view of the Layer Cake, `m1:domain "TSCG"`) is
typed `m3:Poclet` and lives in `poclets/`. **Decided (Michel, 2026-12-08): it stays a
Poclet**, with `m3:hasFacetValue m3:artifactStage.Prototype`. Its `ArtifactKind`
(`Visualization` a priori) is to be confirmed at tagging.

## 4. New facet `m3:ArtifactKind`

```json
{ "@id": "m3:ArtifactKind", "@type": ["m3:Facet", "skos:ConceptScheme"],
  "rdfs:label": "Artifact Kind",
  "rdfs:comment": "ARTIFACT KIND facet: the form of a delivered artifact (read 'delivered as', not 'modelled as' — the latter is m3:ontologyType). On a Poclet or other model it qualifies the artifact that REPRESENTS the subject; on an m3:Application it qualifies the form of the application itself (a game application, a visualization tool…). Optional, multi-valued (an instance may ship several artifacts). Closed value-set." }
```

Values (`m3:artifactKind.<Value>`, each `["m3:FacetValue", "skos:Concept"]`,
`m3:valueOf m3:ArtifactKind`):

| Value | Definition (draft) |
|---|---|
| `Visualization` | Depicts the model's structure; little or no dynamics; the user looks and navigates. |
| `Simulation` | Runs the model's dynamics; the user sets parameters and observes trajectories. |
| `Game` | A simulation with **all four**: a goal, explicit rules, player agency, and a progression (discovery, levels, the *player's* score — never a score of the model). Without the four, it is a `Simulation`. |

`Application` is deliberately **not** a value: it is now a type (§3). One word, one axis.

## 5. New facet `m3:ArtifactStage`

```json
{ "@id": "m3:ArtifactStage", "@type": ["m3:Facet", "skos:ConceptScheme"],
  "rdfs:label": "Artifact Stage",
  "rdfs:comment": "ARTIFACT STAGE facet: where the delivered artifact stands in its development (not the model, not the domain). Descriptive, ordered, never a judgement of quality. Optional. Closed value-set." }
```

Values: `m3:artifactStage.ProofOfConcept`, `.Prototype`, `.Stable`.

Naming notes:
- Not `Maturity`: `m2:maturityLevel` exists (epistemic maturity of a *domain*, in M1
  Economics/Geology). "Stage" is descriptive (a position in an ordered sequence), in
  line with the no-score doctrine. No `…Stage…` term exists in `m0`–`m3` at HEAD; the
  word appears only in content (e.g. ButterflyMetamorphosis life-cycle stages), which
  the `skos:scopeNote` disambiguates.
- `ProofOfConcept` vs `m3:Poclet` (altLabel "Proof of Concept"): the value's
  `skos:scopeNote` states that it qualifies the artifact, not the ontology type.
- Not `…Shape` for any facet name: the suffix is reserved to SHACL shapes at HEAD.
- Stage also applies to an `m3:Application` (the application's own stage).

## 6. Admission test (criteria of `WS-0/_01_Facet_as_M3_Principle_ArchitectureNote.md` §3)

| Criterion | `ArtifactKind` | `ArtifactStage` |
|---|---|---|
| Orthogonal | ✅ independent of type and Audience | ✅ independent of kind |
| Controlled value-set | ✅ 3 values | ✅ 3 values |
| Classificatory | ✅ | ⚠️ ordinal, close to a *state* (cf. note's Decision B) |
| Conferred / derived | conferred | conferred (a state) |

## 7. Open points (Michel decides)

1. **Stage carrier.** `ArtifactStage` is graved in Lot 1 (first carrier:
   `CanopyGraphVizProto`, a single artifact — no ambiguity). Still open for later: an
   instance shipping two artifacts at different stages (a stable simulation + a PoC
   game) loses the pairing on the `owl:Ontology` node. Options when the case arises:
   (a) accept; (b) one node per artifact carrying both facets.
2. **`m0:status` overlap.** Free-string values at HEAD (`"VALIDATED"`, `"PLANNED"`,
   `"SPECIFICATION — implementation pending"`) describe the *model*, not the artifact.
   Route to WS-1 (vocabulary); do not merge here.
3. **Facet membership check.** The M0 gate only forbids *string* values
   (`m0:ForbidStringHasFacetValueShape`); an IRI that is not a registered
   `m3:FacetValue` passes silently — true for `Audience` today. A membership check
   (SHACL-SPARQL or advisory gauge, as in WS-12), still no presence shape (SC-3 Dec #2).
4. **Compartment.** `instances/tscg-tools/` → `instances/applications/`? (folder rename
   touches `tscg_paths.INSTANCE_DIRS`, its REQUIRED/PLANNED logic, and every path in
   the corpus.)
5. **Worksite.** Item of an existing worksite or a new WS (the migration below is a
   worksite on its own).

## 8. Graving path (once signed off)

Two lots, gate between them:

- **Lot 1 — additions only** (no instance moves): `m3:Application` in the type scheme;
  `m3:ArtifactKind` and `m3:ArtifactStage` in `M3_GenesisGrammar`;
  `m3:Application` added to the M0 gate `sh:in`. → `tscg-ontology-diagnosis-pipeline`
  (6 phases) → `run_all_layers.py` (show moved golden values before any
  `--update-golden`) → M3 changelog entries. First carriers:
  `M0_TscgCanopyGraphVizProto` (`artifactStage.Prototype`, existing instance — a
  facet-value addition only) and `M0_MolecularAlchemy` (type `m3:Application` +
  `artifactKind.Game`, when it exists — its M0 cannot pass the gate before Lot 1).
- **Lot 2 — `TscgTool` migration**: deprecate `m3:TscgTool`; retype the four tool
  instances with an M0 (`TscgOntologyAPIServer`, `TscgOntologyExplorer`,
  `TscgPocletGenerator`, `TscgPocletMiner`; `TscgLayerCakeMCPServer` has none).
  `CanopyGraphVizProto` is out of the migration (stays a Poclet). Blast radius measured at HEAD (files naming `TscgTool`):
  `M3_GrammarFoundation`, `M3_GenesisGrammar`, `M0_Common`, `M1_CoreConcepts`, the M0
  and M1 SHACL gates, `tscg_paths.py`, WS-12 `worksite.yaml`,
  `InstanceSimulations/M0_InstanceSimulation*.jsonld`, the gallery generator, the RAG
  corpus scripts (`rebuild_corpus.py` / `.js`), `check-corpus-updates.py`,
  `TrophicPyramid/sim/poclets_registry.js`, `canopy-data.js`, and
  `TscgPocletMiner/src/tscg/SystemPrompts.js`. (`migration_backups/` left untouched.)
  Re-run the grep at HEAD before starting: this list is a snapshot.
