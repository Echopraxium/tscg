# TSCG — Reference Corpus (Complete)

**Author**: Echopraxium with the collaboration of Claude AI · **Date**: 2026-12-09 (routing tables re-verified on HEAD `eb0478db`; created 2026-08-11)

> **This file is a router, not a content store.** It maps *where authority lives*
> so that live facts are read from HEAD, never recited from the corpus. It carries
> no versions, counts, or golden values — those go dirty. For the hard invariants
> (notation, REVOI, namespaces, conventions), see the companion
> **`TSCG_ReferenceCorpus_Bootstrap.md`**.
>
> Paths below are tagged **[✓ HEAD 2026-08-11]** when confirmed live (HTTP 200 on
> the raw CDN today) or **[⚠ unconfirmed]** when known only from memory — the
> latter must be checked with `git ls-tree -r HEAD` before being trusted.

---

## How to read HEAD

- Raw CDN (unrestricted): `https://raw.githubusercontent.com/Echopraxium/tscg/main/<path>`
- Exact committed content: `git show HEAD:<path>` in a freshly-fetched clone
  (`git fetch --depth 1 origin main && git reset --hard origin/main`)
- The GitHub **API is rate-limited** — do not rely on it for tree/SHA; use the CDN or a clone.

---

## The 16 primitive types — 3 grammars, 3 source files

Verified against HEAD on 2026-08-11. `M3_GenesisGrammar.jsonld` is the **aggregator**
(`owl:imports` the three below + `M3_GrammarFoundation.jsonld`); the **truth lives in
the three specialised files**, not the aggregator.

| Grammar | Source file `[✓ HEAD]` | Op. | Primitives |
|---|---|---|---|
| **Gt** — Territory / Eagle Eye | `ontology/M3_EagleEye.jsonld` | `×` | A, St, F, It, D — ASFID (5) |
| **Gm** — Map / Sphinx Eye | `ontology/M3_SphinxEye.jsonld` | `+` | R, E, V, O, **Im** — REVOI (5) |
| **Gs** — Stereopsis | `ontology/M3_OdinsWisdom.jsonld` | `\|` | T, K, Ss, L, _<, _> (6) |

**= 5 + 5 + 6 = 16.** Notes: Gm's 5th is `Im`, never a bare `I` (the `{R,E,V,O,I}`
form was a corrected defect). Gs's 6 = 4 nominal (TKSL) + the 2 options of the **Choice** (`_<` Instinctive / `_>`
Considered — an arbitrary pair; the names are a metaphorical choice, not a reading).
`_<>` (Ambivalence, one and the other) `= _< | _>` is a **derived** element, not a primitive;
`_><` (Neutral, neither one nor the other) and `_(.)` (Oscillation, one and the other in turn) are primitive constants
of 𝕂 — with Ambivalence, the three equilibria of the Choice (2026-12-20). Alphabet:
Σ = 𝕋₀ ∪ 𝕂 (read it in `M3_GrammarFoundation.jsonld`, `TypeSystem` / `SpecialElements`).
Marks `**` (A, D, St, F, T, L): one central table, `ExternalCompositionLaw` in the same file.

---

## Layer routing — where each layer's authority lives

| Layer | Path `[✓ HEAD 2026-12-09]` |
|---|---|
| M3 aggregator | `ontology/M3_GenesisGrammar.jsonld` |
| M3 grammars | `ontology/M3_EagleEye.jsonld`, `M3_SphinxEye.jsonld`, `M3_OdinsWisdom.jsonld`, `M3_GrammarFoundation.jsonld` |
| M2 | `ontology/M2_GenericConcepts.jsonld` |
| M1 core | `ontology/M1_CoreConcepts.jsonld` |
| M1 domains | `ontology/M1_Domains.jsonld` (domain classes, SC-5) |
| M1 extensions | `ontology/M1_extensions/<domain>/M1_<Domain>.jsonld` (e.g. `M1_extensions/biology/M1_Biology.jsonld`) |
| M0 shared | `ontology/M0_Common.jsonld` (`m0:` resolves here) |

## Tooling routing

| Purpose | Path `[✓ HEAD 2026-12-09]` |
|---|---|
| Prerequisites | `ontology/toolchain/requirements.txt` (`python -m pip install -r …`) |
| Acceptance gate (M3→M0) | `ontology/toolchain/run_all_layers.py` |
| Golden values | `ontology/toolchain/golden_values.json` |
| Validation engine (one script) | `ontology/toolchain/validator/tscg_validator.py` (`--doc --ext --shacl`) |
| SHACL grammar registry | `ontology/toolchain/validator/checks/shacl_runner.py` (`GRAMMARS`) |
| Engine checks / tests | `ontology/toolchain/validator/checks/` · `ontology/toolchain/validator/tests/` |
| M3/M2 structural grammar | `ontology/toolchain/grammars/M3_Structural_Schema_shacl.ttl` (new grammars go in `grammars/`) |
| M2 SC-2 grammar | `ontology/toolchain/check-M2/M2_MonoidalFormula_Schema_shacl.ttl` |
| Metrics gauge | `ontology/toolchain/tscg_metrics.py` |
| M1 checker | `ontology/toolchain/check-M1/check_M1.py` |
| M1 SHACL | `ontology/toolchain/check-M1/M1_Schema_shacl.ttl` |
| M0 checker | `ontology/toolchain/check-M0/check_m0_instances.py` |
| M0 SHACL | `ontology/toolchain/check-M0/M0_Instances_Schema_shacl.ttl` |
| Instance compartments ↔ `m3:ontologyType` | `ontology/toolchain/tscg_paths.py` (`INSTANCE_DIRS`) |
| Path / case check (gate section PATH_CHECK) | `ontology/toolchain/path_check.py` |
| Linter · OWL reasoning | `ontology/toolchain/ontology-linter/` · `ontology/toolchain/owl_reasoning_test/` |
| LayerCake Health Map generator | `ontology/toolchain/tscg_layercake_health_map.py` |
| Compendium (incl. tab "LayerCake Health") | `cli_tools/compendium/build_compendium.py` |

*Reminder: `check_M1.py` runs from `ontology/toolchain/`, not the repo root.
Watch the separator — the **folder** is `check-M1` (hyphen), the **file** is
`check_M1.py` (underscore); mixing them gives a 404.*

## Debt & worksites routing — `[✓ HEAD 2026-12-26]`

| Purpose | Path |
|---|---|
| Project bootstrap smoke-test (paste as first message of a fresh project) | `docs/reboot-kit/TSCG_Test_HandOver.md` |
| Roadmap — where work stands, next action, open points, backlog (replaces `TO_DO.txt`) | `docs/ROADMAP.md` |
| Technical debt, master level (how measured, by owner, reduction path) | `ontology/docs/_01_Worksite/TSCG_Debt_Overview.md` |
| LayerCake Health Map snapshots (dated, named after a `main` commit) | `ontology/docs/_01_Worksite/LayerCakeHealthMap/` |
| Worksite registry | `ontology/docs/_01_Worksite/worksite.yaml` (+ `WS-n/worksite.yaml`) |
| Worksite map | `ontology/docs/_01_Worksite/WS-0/_00_TSCG_Worksite_Map.md` |
| Session HandOvers | Since 2026-12-26 the latest state is compiled in `docs/ROADMAP.md`; HandOvers are archived under `_02_housekeeping/<date>/`. Older ones: `ontology/docs/_01_Worksite/WS-n/Next_Conversation_<date>/`. |

## M0 instances routing

**Confirmed convention** `[✓ HEAD]`: `instances/<Category>/<InstanceCamelCase>/M0_<Instance>.jsonld`
— one sub-folder per instance (this differs from the flat layout in older notes).

| Category | Status | Example confirmed |
|---|---|---|
| `instances/poclets/` | `[✓ HEAD]` | `instances/poclets/FireTriangle/M0_FireTriangle.jsonld` |
| `instances/systemic-frameworks/` | `[✓ HEAD]` | `instances/systemic-frameworks/Triz/M0_Triz.jsonld` |
| `instances/tscg-tools/` | `[✓ HEAD]` | `instances/tscg-tools/TscgOntologyAPIServer/M0_TscgOntologyAPIServer.jsonld` |
| `instances/symbolic-system-grammars/` | `[✓ HEAD]` | `instances/symbolic-system-grammars/TriskeleToolchain/M0_TriskeleToolchain.jsonld` |
| `instances/case-studies/` | `[✓ HEAD]` | `instances/case-studies/WellsFargo/M0_WellsFargo.jsonld` |
| `instances/transdisclet/` | `[· absent]` | not in the tree (empty/reserved — git tracks no empty dir) |

**Instance folders start with a capital letter** (naming norm PC1, checked by
`path_check.py` in the gate since 2026-11-15) — but a folder's case need not match its
file's (`Vsm/M0_VSM.jsonld`, `Iching/M0_IChing.jsonld`): verify per instance, don't assume.

## Other key folders — `[✓ HEAD 2026-12-09]`

- `ontology/docs/_01_Worksite/` — worksite READMEs, `WS-n/` sub-folders, and dated
  session HandOvers (e.g. `WS-0/.../TSCG_Session_Handover_2026-08-11.md`). This is
  where HandOvers are archived.
- `docs/CoreHypotheses/` — core-hypothesis essays.
- `cli_tools/` at repo root — general-purpose repo tools (compendium, gallery, migration).
  Distinct from `ontology/toolchain/`, the ontology tools: gate, checkers, metrics,
  validator engine, grammars, linter, OWL reasoning test (renamed from
  `ontology/cli-tools/` on 2026-10-03; `owl_reasoning_test/` moved there from `cli_tools/`).
- `.claude/skills/` — repository source of the TSCG skills (the provisioned copies are
  re-provisioned from here).

---

## Durable corpus index (the kept `.md`)

What remains in project knowledge after cleanup — durable *rationale*, no live structure.

**Foundations & method**: `Structural_Grammar_Foundation.md` (+ its 2 READMEs),
`Functional_Grammar_Model.md`, `OntologyModeling_Guidelines.md`, `OntologicalOverfitting.md`,
`poclet_terminology.md`.

**Epistemology & philosophy**: `TerritoryMap_Dichotomy.md`, `_00_TSCG_as_StereoscopicGlasses.md`,
`_01_Narcissus_and_Icarus_as_Safeguards.md`,
`Archetypes_as_CrossCultural_Artifacts.md`, `LegoTechnic_Modularity.md`, `SystemicEsperanto.md`.

**Ontology READMEs (rationale kept — read HEAD for structure)**: `M3_GrammarFoundation_README.md`,
`M2_GenericConcepts_README.md`, `M1_CoreConcepts_README.md`, `M3_GenesisGrammar_README.md`,
`M3_EagleEye_README.md`, `M3_SphinxEye_README.md`, `M3_OdinsWisdom_README.md`,
`tscg_metrics_README.md`.

**Live design note (deferred worksite)**: `_01_Facet_as_M3_Principle_ArchitectureNote.md`.

---

*Companion: `TSCG_ReferenceCorpus_Bootstrap.md` (invariants). Governing discipline:
the `head-over-memory` skill.*
