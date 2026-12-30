# TSCG — Roadmap

**Author:** Echopraxium with the collaboration of Claude AI · **Owner:** Michel (Echopraxium)
**Started:** 2026-12-26, on the model of `ALADAS-org/layoutdesigner` `docs/ROADMAP.md`.

> **What this file is.** The single place that says where TSCG work stands and what comes
> next. It compiles the most recent HandOvers; older HandOvers and records live, verbatim,
> under `_02_housekeeping/<date>/`. It replaces `docs/reboot-kit/TO_DO.txt` (archived
> verbatim in `_02_housekeeping/2026_12_26/`).
>
> **What it is not.** Not a copy of HEAD: it holds pointers and Michel's decisions (his
> words), never counts, versions or formulas to recite — read those on HEAD
> (`head-over-memory`). The detail of each item lives in
> `ontology/docs/_01_Worksite/worksite.yaml`; the technical debt in
> `ontology/docs/_01_Worksite/TSCG_Debt_Overview.md`.

## Current status

| Work front | State | Detail |
|---|---|---|
| Preprint v7 | ⏳ **in progress** — §2 + « Claim less » (2026-12-27) and §3 (2026-12-28) delivered; **next: Michel's call** (§4–§8 inventory, or WS-17 first) | `docs/papers/preprints/v7_sections/` · inventory `_02_housekeeping/2026_12_25/TSCG_Preprint_S2_ClaimLess_Inventory_2026-12-25.md` |
| Gs operators upgrade (`**`, Choice notation) | Gs, Gs-2, Parser done · Gs-3a (M3 / M2 / M1 / toolchain / docs) and Gs-3b (M0) done, tag `preprint-v7-base` · **Gs-3c (Triskele) to do** | `worksite.yaml` item `M3_Gs_Operators_upgrade` |
| Lot B — M3 axioms made precise | to do (own lot, full pipeline) | HandOver 2026-12-24 §5 B |
| **WS-17** — M2 formulas reviewed with `**` (was the Formulas step) | started — Homeostasis, Mediator, Entropy, Regulation done; Signal unchanged; one concept per lot | `ontology/docs/_01_Worksite/WS-17/` |
| Gc — Causality (Odin's Sacrifice) | draft; dry run done | `ontology/docs/_01_Worksite/WS-3/TSCG_Gc_DryRun_2026-12-16.md` |
| M0 copies of M2 formulas | debt noted, not started | HandOver 2026-12-20 |

Order decided by Michel (stop point, 2026-12-25 00:13): notation done → back to preprint v7.
Hence: « Claim less » together with the preprint rewrite (§2 first) → lot B, Formulas
step, Gs-3c and Gc later, listed as « work in progress » in preprint §7.

## Next action & open points

**M2 relations (Michel, 2026-12-29), M2 16.70.0:** Environment and Observer are Systems;
Adaptation, Convergence, Regulation and Self-Organization are Processes; Context becomes a
contract (implemented by Environment, Layer, Scope); composition declared for System,
Environment, Graph and Network. Diagram: `ontology/docs/M2_Diagram/`. Left open:
- WS-17: Self-Organization has no `F`, though it is a Process (Regulation done on
  2026-12-30, M2 16.71.0: `A × D × F | T | L**_< | K`);
- signs, not coefficients (M3, 2026-12-30): `m2:poleMapping` / `m2:expression` still written
  with p = 0 / 1, `A^{p}`, ± or ∇ on Synergy, Activation, Convergence, Composition;
- `Modelisation`: `m2:parentConcept` says Process, `rdfs:subClassOf` says GenericConcept;
- `Dissipation`: the `m2:subClassHierarchy` notes of Processor and Transducer place it under
  Transducer, `rdfs:subClassOf` under Process;
- `FeedbackLoop`: old copies of the formulas of Process and Homeostasis;
- pages still showing `m2:Context` with its old formula: TrophicPyramid (`sim/`, `static/`),
  FireTriangle (`static/`); also `CognitiveBiases` (analysis).

*Updated at the end of each session — the first thing a new conversation reads after the
status table. Compiled from HandOvers 2026-12-20 and 2026-12-24
(`_02_housekeeping/2026_12_25/`).*

**Next action (2026-12-28): Michel's call** — the line-by-line inventory of the next preprint
sections (§4–§8, appendices), or WS-17 first (one M2 concept per lot). §3 was delivered on
2026-12-28 (inventory `_02_housekeeping/2026_12_27/TSCG_Preprint_S3_Inventory_2026-12-27.md`,
Q1–Q4 below). §2 + « Claim less » was delivered on 2026-12-27 (items A1–A18, B1–B8, C1–C16 of
`_02_housekeeping/2026_12_25/TSCG_Preprint_S2_ClaimLess_Inventory_2026-12-25.md`; §6.3 M2 row
updated to the parser on the way).

§3 inventory (2026-12-27): 21 lines, 4 questions, all decided:
- **Q1 decided (Michel, 2026-12-27):** Homeostasis is rewritten with `**`:
  `A × St × F | L**_<` (L = the inside, the regulated internal state) — done in M2
  16.66.0, first lot of the Formulas step.
- Q2 opened the review of Mediator and Signal; Michel opened **WS-17** (2026-12-28) for all
  the M2 formulas. Mediator `F**_> × F**_< × It | Ss` done (M2 16.67.0); Signal unchanged (Michel:
  no mark holds for its examples). Next: the examples of « Territory read through a Gs
  type » (Q2: Homeostasis, Mediator, Signal), then Q3–Q4 of the §3 inventory.
- **Q3 decided (Michel, 2026-12-28):** `EducationalSynergy` (`Fm1m2(Education, Synergy)`)
  replaces `LaserCoherence`; the name collision it revealed fixed
  (m1:extension:electronics:ElectronicFilter).
- **Q4 decided (Michel, 2026-12-28):** Entropy = `F × It × D | T | _<`, Negentropy =
  `F × It × D | T | _>` (M2 16.69.0, WS-17), by the **reading rule of the Choice** (Michel,
  2026-12-28): `_<` = + / amplification / origin / source, `_>` = − / attenuation / end /
  target, for the pairs that bear on a magnitude or a direction (rule replaced on 2026-12-30: signs,
  not coefficients; position or variation). §3 patch delivered
  (2026-12-28), Appendix C regenerated; the inventory is archived in
  `_02_housekeeping/2026_12_27/`.

§2 questions, all decided:
1. **Decided (Michel, 2026-12-26):** TSCG is « grammaire proto-axiomatique pour l'encodage
   des concepts génériques » — in English: « a proto-axiomatic grammar for encoding generic
   concepts ».
2. **Decided (Michel, 2026-12-26):** keep the Poincaré quotation, attached to the base text
   (its lead-in sentence, « Neither the axioms nor the theorems… », to be rewritten).
3. **Decided (Michel, 2026-12-27):** keep the key `mathematical_foundation` (vocabulary debt,
   WS-1 — see backlog), change only its values (« Inspired by: … »); token renamed
   `inspired_by_commutative_Lambek_calculus`. `operator_disclaimer` no longer mentions `⊗`:
   « × in the context of Gt is not a conventional scalar product » (Michel).
4. **Decided (Michel, 2026-12-27):** « le Choice est une paire arbitraire, pas une négation »:
   the Curry–Howard sentence and the Howard (1980) reference are dropped.

**Decided by Michel (HandOver 2026-12-24 §3), to apply in the « Claim less » texts:**
- Motto: « prétendre moins et fournir plus », without throwing the baby out with the
  bathwater (formalism, linguistic structuring and constructivism stay).
- Base text: « M2 formulas are expressions built from M3 primitives. They prove nothing
  about reality: they make the analysis of a concept explicit, in a form whose syntax can
  be checked and whose meaning can be debated. »
- Links between layers: M3→M2 compose, M2→M1 specialise, M1→M0 illustrate. Instances
  (e.g. poclets) are illustrations, not proofs.
- The OMG / UML parallel is worth mentioning, with its limits (semantics and field of
  application very different).
- `_=` is retired; `_<>` is derived (`_< | _>`), not a primitive.

**Lot B — M3 axioms made precise** (HandOver 2026-12-24 §5 B):
- `stereopsis_neutral` for x ∈ Gs only (decided 2026-12-20, not at HEAD);
- proposals, not decided: declare the equational inference rules; state that `_><` and
  `_(.)` carry no law; state « `A**_<` is written `A` » as a rewriting rule; Gs with `_*` =
  free commutative monoid with adjoined zero; short note proving consistency (typed
  multisets) and decidability (normal form).
- Background: `_02_housekeeping/2026_12_25/TSCG_Research_M3_Axiomatics_2026-12-20.md`.

**Debts noted during Gs-3a / Gs-3b (2026-12-25):**
- `T**_<>` is used in M2 with a single M2 text (governance asks for ≥ 3);
- `_(.)` admitted without the ≥ 3 M0 poclets;
- M0 copies of M2 formulas (NakamotoConsensus « Emergence » is a dead copy);
- `generate_index.js` drops the canonical URLs (the instances `index.html` was hand-edited).

## Session protocol

- **Start:** the Smart Prompt (`docs/reboot-kit/TSCG_SmartPrompt.md`), then this file on
  HEAD, before proposing work.
- **End:** update *Current status* and *Next action & open points* here, in the same lot
  (mbox) as the work. A HandOver, if one is written, goes to
  `_02_housekeeping/<YYYY_MM_DD>/`; Michel copies it from one conversation to the next if
  needed. The claude.ai Project keeps only its four resident files (TSCG_FileTree,
  TSCG_ReferenceCorpus, TSCG_ReferenceCorpus_Bootstrap, UserGuide).
- A section that grows old is rolled into a dated line, not kept as a log: the full record
  is in git and in `_02_housekeeping`.

## Backlog

*Open items carried over from `TO_DO.txt` (2026-07-14), checked against HEAD on
2026-12-26. An item leaves the backlog when Michel promotes it to a worksite item.*

**To re-measure before resuming** (the July counts are stale; the gate is the authority)
- WS-1: the key `mathematical_foundation` (and its sub-keys) in the five M3 files is declared
  nowhere (bare key, or `@vocab`): delete, map or declare it (debt-honesty rule).
- SC-6 (M1 conformance) and SC-5 (SHACL backlog) — `worksite.yaml`.
- SC-9 tensor purge `⊗` — no `sed`: in `Structural_Grammar_Foundation.md` `⊗` is both the
  refuted formalism (keep) and the old operator (stale); sort one by one.
- `owl:imports` « decorative » (each layer reasoned alone): `load_with_imports` now exists in
  `owl_reasoning_test.py` — check what it covers.
- `m1:domain:Anthropology`: referenced in `M1_Domains.jsonld`, still not declared.

**Ontology and tooling**
- Name collisions between class names (found 2026-12-28; Filter fixed: m1:extension:electronics:ElectronicFilter):
  `m2:Homeostasis` / `m1:extension:biology:Homeostasis`, `m2:FeedbackLoop` /
  `m1:extension:biology:FeedbackLoop`, `CompensatoryTriplet` and `LogarithmicScaling` (optics /
  photography). Each needs Michel's call: merge, rename, or attach the extension node to its
  namesake. Then a gate check for name collisions, so that no new one goes unseen.
- M1 Chemistry `Catalyst`: a monoidal formula written inside its Fm1m2
  (`Fm1m2(Chemistry, A × St × F × It × D | Im)`), against the rule « M1: only Fm2 / Fm1m2 »
  (2026-12-20); WS-3 M1-COMBOS.
- SC-3 — option slot for qualitative guards (`trajectoryShape=Circular`): an option is a
  facet; decide in SC-3.
- READMEs for the M1 extensions (template `M1_Extension_README_TEMPLATE.md`).
- Generator of `M2_FormulasReference` from `M2_GenericConcepts.jsonld` (replaces the archived
  v15.10.0 reference).
- SHACL bug: absolute / relative URLs in namespaces (seen in `M0_Ptoe.jsonld`); relative
  URLs for new poclets.
- `tscg-instance-pipeline`: add the update of `M1_Domains.jsonld`.
- Migration script: option for a single JSON-LD file.
- SHACL validation in the analysis / modelling / simulation pipeline.
- Check the impact of the SHACL-era migrations on READMEs and static HTML simulations.
- Ontology Pitfall Scanner (OOPS, `github.com/oeg-upm/OOPS`).
- SHACL to encode the M3 / M2 / M1 / M0 mathematical formulas.

**Instances, explorer and users**
- TscgPocletMiner: resume.
- Document a poclet-creation pipeline for a TSCG user.
- Poclet Explorer: missing prerequisites in `_Run_Poclet_Explorer.bat` (Node.js, `npm
  install`); filters by tag.
- Poclets: regenerate `.jsonld` and README after the DomainConceptCombo migration (SC-1).
- Convert the poclet simulations from Python to ElectronJS.
- `M0_Yggdrasil.jsonld`: reformulate the Worlds with Poles.
- Identify emergent systemic patterns from the poclet analyses.
- Instance of type Automaton: Game of Life.

**Docs**
- Project README update.
- In `docs/papers/inputs/`: write `TSCG_Modelling_Genesis.md`.
- English translation of the skill `tscg-article-pipeline`.

### Poclet ideas
- Cell Membrane — surface proteins, ion channels, pumps (see Refinement 7 in
  `PotentialRefinements_MonoidalOperators.md`).
- Osmosis / Reverse Osmosis (validated 2026-05-18) — Φ and Ψ as true morphisms; candidate
  for validating T.
- Validate T on 2+ poclets (adoption condition).
- PlateTectonics (exists): resume.
- VSM: simulation.
- Hyperinaccessible cardinals / John Conway.
- Rubik's Cube vs group theory.
- Quark colours.
- Neuromuscular junction (« Plaque Motrice ») — 5-pole model: command (axon initial
  segment), storage & release (presynaptic button), transmission & degradation (cleft,
  AChE), detection & conversion (nAChR), integration & propagation (muscle membrane,
  T tubules).

### Side tracks (outside the TSCG framework)
- TriskeleToolchain: bit operations (bit-field update and extraction, ROL / ROR, bit
  reversal, set-bit count, power-of-2 check, endianness, nibble operations).
- TriskeleToolchain: replace the `F_CALL` placeholder + trampoline by
  `split_const32(target)` + `L_FarCall` for known libc calls.
- Typeface « Composite Pattern ».
- « Braille Alchemist »: simulation / game.

---

<sub>Prepared with the assistance of Claude AI, used as a tool under the author's direction.</sub>
