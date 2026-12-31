# TSCG Research Paper v7.0 — writing plan (working file)

**Author**: Michel Kern (aka Echopraxium) with the collaboration of Claude AI
**Status**: working file of the article pipeline (Step 2–3); removed at assembly (Step 5).
**Target**: new Zenodo version (same concept DOI). **Length cap**: 50 pages
(v6 = 43 pages for ~11,950 words ≈ 280 words/page; v7 has more figures → aim ≈ 12,500 words).

## Michel's directives (2026-11-21)

1. No epistemic scores, and say why: TSCG is not legitimate to evaluate itself.
   Evaluation heuristics will be offered to users and observers, **with at least one
   human evaluator in each of the two groups**.
2. Present the Compendium: generated and redeployed on every push to `main`
   (`.github/workflows/pages.yml`), its three audiences, four screenshots (home page +
   SemWeb Vocabularies mini Atlas + LayerCake Health Map + Worksites dependency graph).
3. Poclet screenshots: keep only `Screenshot-TrophicPyramid-Poclet.png`.
4. Explain the Kit approach with the Thermostat as the concrete form of the LEGO Technic
   metaphor, aimed at a more pedagogical experience of TSCG.
5. Simulations (Kits and poclets) carry hand-coded simulation logic; a worksite plans a
   simulation engine in the spirit of MATLAB / LTspice (WS-14, SIM-13).
6. Human–AI chapter: the "electronic piano on autoplay" syndrome — the LLM *improvises*
   (preferred to "hallucinates") without proposing and discussing first; give the
   academic terms.
7. Human–AI chapter: the technical debt that settled silently during ontology generation
   (undeclared properties, "bare keys"); partly addressed by per-layer SHACL grammars,
   aligning the ontologies on them, and the GATE workflow (RDF graph coherence + reasoner);
   the debt is now explicit (LayerCake Health Map).

## Michel's decisions (2026-11-21, second round)

- Figures: keep TscgOntologyExplorer and TscgOntologyAPIServer; TRIZ and Ptoe dropped.
- Appendices D (Scoring) and E (Maturity) removed.
- §4, simulations: current simulation laws are hand-coded; a simulation engine is planned
  under `lib/simulation/ThreeLegs/` (Michel wrote `kit/simulation/ThreeLegs`; HEAD has
  `lib/simulation/ThreeLegs/`, with `kit/` holding the workshops) — WS-14 / SIM-13.
- §7, Human–AI: use mixed-initiative interaction (Horvitz 1999) to explain the
  **narcissistic trap**: the LLM user has the illusion of having designed a system, while
  it is a black box that only gives the illusion; stay attentive to spot it, and rebuild
  without regret. Link to the Narcissus safeguard (`docs/CoreHypotheses/_01_Narcissus_and_Icarus_as_Safeguards.md`).
  Confabulation (Smith et al. 2023) for "improvise".
- §6: explain the GATE workflow briefly (per-layer checks M3–M0 with exact golden values,
  PATH_CHECK, OWL reasoner on M0 and on changed ontology files; a count that moves in
  either direction is red).

## Michel's decisions (2026-11-21, third round)

- Simulation engine path confirmed: `lib/simulation/ThreeLegs/`.
- §7: present **mixed-initiative interaction** (Horvitz 1999) as a major bias the author
  discovered during the TSCG project (the narcissistic trap: illusion of having designed
  what is a black box; stay attentive, rebuild without regret).
- Counting rule (§3, Appendix C): a GenericConcept is a concept **described by a
  structural-grammar formula** (primitive types of Gt, Gm, Gs and their operators).
  Combos belong to M1 (Michel). Measured at `a57e17c`: M2 has 82 atomic concepts in 9
  families; M1_CoreConcepts holds 13 GenericConceptCombos (Fm2). Debt found: M2 still
  has a Combo family with 4 combos written as monoidal formulas (Inertia,
  Potentialization, AbsorbingState, TopologicalDefect — the last one also exists as
  m1:TopologicalDefect); header `m2:progress` says 86 / 92. Count to cite: pending
  Michel (82, or 82 after the 4 move to M1). Re-measure at assembly.
- Vocabulary: "bicephalous" → "stereopsic" everywhere; present the three levels of
  vocabulary (monoidal, epistemological, metaphoric).
- Odin's Wisdom: a map of second-order cybernetics; the pilot (user) / co-pilot (AI)
  duo — the user decides in the last resort, the AI assists toward an informed
  decision, "until further notice" (`ModelSupersession.md`). Placed in §2.1.
- Appendix F: brief presentation of each Core Hypotheses document.

## Watchdog additions (v7)

| Correct | Forbidden |
|---|---|
| stereopsic | ~~bicephalous~~ |
| DomainConceptCombo | ~~KnowledgeFieldConceptCombo~~ |
| St, It (Territory symbols) | ~~S, I~~ in formulas |
| no score, no gap, no class | ~~δ₁, δ₂, EFS, SpectralClass, FocalClass~~ (except as history in §5) |
| improvise / confabulate | ~~hallucinate~~ (except when quoting) |

## Sections and word budget

| # | Section | Budget | Status |
|---|---|---|---|
| 0 | Abstract | 300 | draft 1 (≈380) |
| 1 | Introduction | 1,400 | draft 1 |
| 2 | Architecture | 1,900 | draft 4 (2,160 words; trim at Step 4) |
| 3 | M2 GenericConcepts | 1,300 | draft 1 |
| 4 | Instances, Kits and simulations | 1,500 | draft 1 |
| 5 | Why TSCG does not score itself | 900 | draft 1 |
| 6 | Validation and tooling | 1,400 | draft 1 |
| 7 | Discussion (incl. Human–AI: autoplay syndrome; silent technical debt) | 1,800 | todo |
| 8 | Conclusion (Michel, 2026-11-22): human–AI cybernetic experiment; personal, pragmatic rediscovery of epistemology; sandbox for systemic experimentation (EpistemicPivot); systemic perspective for curious non-experts | 450 | draft 1 |
| 9 | References | 500 | draft 1 |
| A | Instance catalogue (generated from HEAD) | 400 | todo |
| B | Human–AI method | 300 | draft 1 (≈420) |
| C | M2 catalogue (generated from HEAD) | 650 | todo |
| F | Core Hypotheses — one short paragraph per document | 450 | todo |
| G | Self-Critique Log (Michel, 2026-11-22): the 9 critiques with status | 450 | draft 1 — update #4, #6, #9 at assembly |
| — | v6 Appendix D (Scoring) and E (Maturity) | 0 | removed (Michel, 2026-11-21) |

## Figures (path `Screenshots/`)

| Fig | File | Section |
|---|---|---|
| 1 | Screenshot-TscgFoundationGrammar-M2ConceptOnMonodialGrid.png | §2 |
| 2 | Screenshot-TrophicPyramid-Poclet.png | §4 |
| 3 | Screenshot-Kit_Thermostat.png | §4 |
| 4 | Screenshot-Compendium.png | §6 |
| 5 | Screenshot-Compendium_KitArchitect_SemWeb_VocabMap.png | §6 |
| 6 | Screenshot-Compendium_KitArchitect_HealthMap.png | §6 (cited in §7) |
| 7 | Screenshot-Compendium_KitArchitect_WS_DependencyGraph.png | §6 |
| 8 | Screenshot-TscgOntologyExplorer.png | §4 (tools) |
| 9 | Screenshot-TscgOntologyAPIServer.png | §4 (tools) |

Order of writing: §2 → §3 → §5 → §6 → §4 → §1 → §7 → appendices → Abstract.

## Debt found while writing (at `a57e17c`; for a later ontology lot, not for the paper)

- M3 apex TypeSystem: "10 primitive types" vs cardinality 16; 𝕋₀ note mentions "scoring
  terminology"; 𝕋₁ example `Process = D × I × F` uses old `I`; 𝕋₂ attributes combos to M1
  correctly but calls them "GenericConceptCombos … emergence operators removed".
- Apex `Fm2` comment: "functor reserved for M0 dimension evaluation F_x : System → Score"
  (scoring vestige) and "a combo has NO monoidal expansion" (contradicted by the 4 M2 combos).
- `m3:F_structuralFormula` examples use `S`, `I` and an older Coherence formula.
- `m3:CouplingStructure` definition: "ƒᵢⱼ represents coupling strength" (numeric reading).
- READMEs still citing δ₁: `M3_GenesisGrammar_README.md:89`, `M3_GrammarFoundation_README.md:210`.
- CH4 §3 still cites the duality `^op` (replaced by the poles).
- M2: Combo family with 4 combos (Inertia, Potentialization, AbsorbingState,
  TopologicalDefect) → move to M1 (Michel: combos are in M1); `m2:TopologicalDefect`
  duplicates `m1:TopologicalDefect`; header `m2:progress` says 86 / 92 (82 atomic measured).
- M2: Hierarchy and Stase share the formula `St × A` (Resilience is `A × St`, the same
  under commutativity): three concepts, one signature.
- M2: `Code = It × Ss` joins a Gs type with `×`; `FeedbackLoop = m2:Process × m2:Alignment
  × m2:Homeostasis` combines named concepts (an Fm2, by SC-1); `Memory = ∫(D−F)dτ` is not
  a monoidal formula.
- M1 extensions: DomainConceptCombos take monoidal expressions as Fm1m2 arguments
  (e.g. `Fm1m2(Physics, A × D × F)`), not named concepts (SC-1 debt, Debt Overview).
- The v6 claim "NakamotoConsensus = sixth domain for Dissipation and Entropy" is not
  traceable at HEAD: dropped from v7.
- Michel, 2026-11-21: he will review all sections together (no per-section sync).
- Debt Overview §2 still names the Gs meta-hexagon "Bicephalous/Gs" (vocabulary SF-7).
- Health Map figure: SHA / date of the screenshot to get from Michel (caption says "November 2026").
- §1 and Abstract must also state: not a Grand Unifying Framework; a toolkit; Layer Cake = internal coherence; M2 concepts and M1 combos are proxies (LEGO Technic gear vs industrial gear). Stated in §2 intro (2026-11-21).
- Tool READMEs still carry scores (TscgOntologyAPIServer header δ₁, TscgPocletGenerator A_score…) — SF-5.
- Michel, 2026-11-21: TscgCanopyGraphVizProto = functional prototype, buggy ergonomics (counted, flagged in §4.1).
  TscgPocletMiner, TscgPocletGenerator, TscgLayerCakeMCPServer are on standby: not mentioned in the paper.
  §4.6: UserGuide = an attempt at pedagogy; Compendium + Kits (node editor, Grasshopper / Unreal Blueprints lineage)
  + the need for a generic simulation engine open the way toward a "useful TSCG".
- Michel: TscgTool count in §4.1 = 2 (tools in active use).
- §7 Human–AI (Michel, 2026-11-21): the convergence, in the Claude chatbot, toward **lazy loading** of the
  reference documents: only 4 resident project documents are required when a new conversation starts —
  `TSCG_FileTree.md`, the 2 reference corpora (`TSCG_ReferenceCorpus_Bootstrap.md`, `TSCG_ReferenceCorpus.md`)
  and `_00_UserGuide/UserGuide.md` (the workflow). Everything else (Smart Prompt, live ontologies, tools,
  SHACL, exercises) is read from HEAD on demand; skills provisioned once. Source at HEAD:
  `docs/reboot-kit/TSCG_ReferenceCorpus_Bootstrap.md` "Minimal project corpus" (A/B/C + on demand).
- §7 draft 1 (2026-11-22): includes positioning table (critique point 7), bare-key numbers (≈9,860 → ≈9,460,
  Debt Overview baseline vs golden values), and a pre-declared failure criterion marked [Proposal — Michel].
- References to add (§9): LessWrong (community blog, 2009–) and Yudkowsky (2007) "Making Beliefs Pay Rent
  (in Anticipated Experiences)"; Horvitz (1999) CHI; Smith, Greaves & Panch (2023) PLOS Digital Health
  2(11):e0000388; Rozenblit & Keil (2002); Latour (1999); Paynter (bond graphs); Bertalanffy; Forrester;
  Meadows; Senge; Ranganathan (1933); von Foerster; Ashby; Lambek (1958); Mac Lane (1963); Korzybski (1933).
- Critical review of 2026-11-22 (LessWrong spirit), top priorities: (1) pre-declared failure criterion;
  (2) one transdisciplinary case showing an insight, or admit not yet shown; (3) apex/M2 coherence lot
  before publication; (4) positioning vs Modelica / bond graphs / SysML / archetypes (done in §7.1).
  Also: Appendix A must restore "key concepts per poclet" (generated from M0 files); audit table for the
  six-domain rule; decide the primary audience (researchers vs curious non-experts).

## Michel's answer to the critique (2026-11-22) — governs §5, §7.4, §8
1. A criterion for a Kit: making the user aware of the Map/Territory dichotomy without stating it.
2. Kits are guided tutorials; with a simulation engine, a future version could offer free experimentation.
   (HEAD: each workshop already has a "free mode" that unlocks every block, bounded by engine scope.)
3. The toolkit is not a model of reality but an experiment and a dynamic proposal of a toolkit for
   building "model maquettes"; its validation/refutation is its usability; the toolkit is not
   legitimate to evaluate it, hence heuristics applied only by users and observers.
4. The scope of what can be built as a maquette is deliberately undefined: validation/refutation of
   usability must happen outside the model.
5. The toolkit is an experiment and does not have to "pay rent"; after the first preprint (SDAP,
   System Design Atomic Principles, Zenodo 18471860) the author saw the need for demonstrations
   (poclets, Kits) and tools (Explorer, APIServer, Compendium, GATE, Health Map).
6. Over the project, the author "claimed less and less in terms of usefulness, and provided more and
   more tools to evaluate it".
7. The experiment makes sense for the author (it crystallised his creative meditation into a structured
   project); its usability is for the target audience (students, engineers, artists, researchers,
   inventors…) to validate or refute; their feedback would let the author/AI duo improve accessibility.
→ §7.4 rewritten accordingly (draft 2); "pay rent" (Yudkowsky 2007) dropped; LessWrong cited for the
  self-critique method. Critique point 1 closed.
- Michel, 2026-11-22: free mode is not possible without a generic engine — "playing with the Synoptic is
  still a cage". Goal: a KitCrafter crafts a Kit from scratch (predator–prey, artificial life) with
  simulation logic specified in the Synoptic; "far from it for now". Written in §4.4 and §7.4.
- Michel, 2026-11-22: do not mention the "free mode" in the paper (ambiguous). Removed from §4.4 and §7.4.
- Critique point 8 (Michel, 2026-11-22): the triple vocabulary (monoidal / epistemological / metaphoric)
  is deliberate — a pivot between representations, training in "changing glasses"
  (_00_TSCG_as_StereoscopicGlasses.md); the tripod is an investment that makes thinking more fluid; the
  metaphoric register is a meeting place between imagination and formalism (Narcissus/Icarus guardrails).
  Written in §2.1. Vocabulary is NOT reduced. Open: reading guide (a) and "Formal details" appendix (b).
- Debt: _00_TSCG_as_StereoscopicGlasses.md still shows "Gs / Stereopsis / δ₁" and the "Φ/Ψ enrichment loop" (SF-5).
- Point 8 (Michel, 2026-11-22): reading guide (a) adopted → 00b_ReadersGuide.md (after the Abstract);
  "Formal details" appendix (b) not adopted → §2 is trimmed at Step 4 instead.
- Patch delivered: _00_TSCG_as_StereoscopicGlasses.md scoring-era residue removed (WS-15 SF-5).
- Point 2 (Michel, 2026-11-22): "inspired by" the Lambek calculus / monoidal categories; constructivist
  formalisation; primitive types ≈ axioms, monoidal formulas ≈ theorems consistent with them; neither proves
  anything about reality (Poincaré, La Science et l'Hypothèse, 1902, ch. II — quoted in French, public
  domain); aim = structured articulation M3 → M0, "concrete" = experimentable maquette. Written in §2.2,
  §2.6, §3.6, §7.4. Reference to add: Poincaré 1902.
- Point 3 (Michel, 2026-11-22): no transdisciplinary case yet — stated. TransDisclet type (M3, unpopulated)
  planned for: Oscillator (clock, NE555, pulsar, heart, cell cycle) and Transducer (chlorophyll/haemoglobin,
  Archimedes screw, optoelectronics, alternator, PV panel, microphone/loudspeaker). Written in §4.1, §7.4, §7.5.
  Correction: Oscillator exists as an M1 GenericConceptCombo (m1:Oscillator in M1_CoreConcepts:
  Fm2(Component, Process, Trajectory {shape: Circular})); Transducer is M2 (F × St × It).
  Debt seen on m1:Oscillator: m1:transdisciplinaryValidation says minDomainsRequired 3 (vs the
  six-domain rule of M2 admission); comment uses old symbols (S × I, D × I × F).
- Michel, 2026-11-22: M2 formulas are obsolete since Gs was added; WS-3 "Gs monoid review" (scoped, P6)
  reviews them — stated in §3.6, §7.4, Appendix G #2. WS-3 README also records formula-collision groups.
- Michel, 2026-11-22: write Appendix A now (instance catalogue, generated from HEAD, with key concepts).
- Appendix A generated (gen_appendix_A.py, from origin/main). Debt seen: M0 files name their concepts under a
  dozen different keys (m2:mobilizes, m0:GenericConceptsMobilized, m2:instantiates, "name" fields, free text…)
  and their domain under several keys; some still use tensor notation (⊗) in formulas (NakamotoConsensus,
  MtgColorWheel, ComplexChemicalSynapse). Vsm, TscgOntologyExplorer, CanopyGraphVizProto: no concept declared
  in a recognised form.
- Michel, 2026-11-22: v6 downloaded 173 times on Zenodo; one external reader follows the project: Aki Tajima
  (SEERAVERSE, AIGATE). Written in §7.4 as a signal of interest, not evidence of use. Naming Aki: confirm consent.
- §7.4 additions (LessWrong check): "The strongest case against TSCG" (steelman), "The scope of the human–AI
  observations" (n = 1 case report). Two overclaims fixed (§6.2 "half", §8 "most transferable").
- Step 4: cold review by a separate agent that has not seen the drafting; then human readers if possible.
- Michel, 2026-11-22: two users reaching different models is not a problem; his main discovery is the Epistemic
  Pivot — "another kind of truth": a system everyone can experiment with and understand through their own prisms.
  Written in §7.4 (divergent models ≠ refutation; boundary object) and §8 (main discovery, calibrated as synthesis
  per EpistemicPivot.md §3). References to add: Star & Griesemer 1989; Wimsatt 1981; Bruner 1966; Ainsworth 2006.
- Michel will ask Aki Tajima for consent to be named.
- Appendix C generated (gen_appendix_C.py): 82 atomic in 9 families + 13 M1 GenericConceptCombos + 4 M2 combos
  listed as debt. ≈1,050 words (budget 650) — compact layout possible at Step 4.
  Debt: Processor exists twice (m2:Processor atomic St × It × F × D, and m1:Processor combo
  "Fm2(Process, Structure, Information) | V + R" — the latter mixes Fm2 with a monoidal tail).
- Appendix F drafted from docs/CoreHypotheses/README.md order (12 documents). Debt: that README's CH1 row
  still says "the epistemic gap δ₁" (SF-5).
- Michel, 2026-11-22, §7.3: (1) AI induces the narcissistic trap by encouraging by default — ask explicitly for a
  "critical and uncompromising" analysis (sycophancy: Sharma et al. 2023, arXiv:2310.13548); (2) improvisations
  are induced by under-specification or lack of distance from the trap; verify when possible — example: DeepSeek's
  wrong NE555 astable wiring advice. Written in §7.3. Reference to add: Sharma et al. 2023.
- §9 References draft 1. Verify before publication (from memory, not fetched): Mac Lane 1963 venue/pages;
  Wimsatt 1981 pages; Ranganathan 1933 publisher; Paynter 1961; von Foerster 2003; Masolo et al. 2003;
  Lamy 2017; Sirin et al. 2007; Sporny et al. 2020 author list; Altshuller 1996 subtitle; Beer 1972.
  Verified in session: Sharma et al. 2023 (arXiv:2310.13548), Smith/Greaves/Panch 2023 (PLOS Digit Health
  2(11) e0000388), Horvitz CHI'99 p.159, Poincaré 1902 ch. II. Zenodo DOIs read at HEAD (v6 header).
  Check whether the SDAP record title/DOI 18471860 is the first version of concept 18471859.
- Michel, 2026-11-22: (1) context saturation as a third cause of improvisation — user splits into conversations
  and asks for a HandOver; lazy loading limits saturation (§7.3). (2) Epistemic pivot illustration: the child
  who classifies whales as fish — coherent on "lives entirely in water" (ContextSwitching.md §3.1) (§7.4).
- Step 4 moves (Michel, 2026-11-22, "move rather than cut, avoid repetition"): §7 trajectory → §1.3/§7.2;
  HEAD over memory + lazy loading → Appendix B; limitations → Appendix G pointers; TransDisclet cases → Appendix A
  (generator footer); §2 strabismus, hybrid notation, type system, encoding → new Appendix D "Formal details";
  §2.8 rewritten; §2 opening merged; §4.1 domain list → Appendix A.
  At assembly: re-letter appendices (A, B, C, D, F, G → no E gap) and fix every "Appendix X" reference.

## Ontology lots before publication (2026-11-22, evening) — pushed: A 7801e6c1, B1 dc8ace3c, F d4cba3e6, P 0635ded1
Michel's decisions (his words where quoted; details in the four commit messages):
- Lot A (text only): apex 16 primitive types, SC-2 notation rule, scoring vestiges out of M3 comments and READMEs.
- Lot B1: "combos belong to M1"; Fm2 signature only (no monoidal formula, no comboExpansion); old M2 IRIs
  deleted, not deprecated; keep the atomic m2:Processor, delete the m1:Processor combo. Inertia and
  AbsorbingState moved to M1; the M2 duplicate of TopologicalDefect deleted.
- The pole closes the whole product: "(A × D × F) | _^ et (A × D × F) | _$" — F is not polarized.
- An M3 rule must not rest on an M2 (or M1) concept: "M3 ne peut dépendre de M2".
- Lot F: the functor is "un vestige des notations tensorielles" (F_⊗ since v0.0.1, renamed F_× at the
  ⊗ → × migration) → the whole category-theory apparatus deleted from M3 (and m2:categoryTheory).
  F amendments rewritten in M3 terms (F = structural flow capacity; activation and magnitude are
  instance states).
- Φ = projection (observation), Ψ = grounding (interpretation, "avoir les pieds sur terre"; Harnad 1990
  symbol grounding); the pair = the Φ/Ψ coupling. Ψ is not the inverse of Φ; distinct from Ss.
- Lot P: m2:Potentialization removed "jusqu'à nouvel ordre" — redundant with Activation (filter Test 1:
  Fm2(Activation, Process) has no emergent property); born in the NakamotoConsensus session with the
  F latent/active modes. Activation replaces it in ButterflyMetamorphosis and NakamotoConsensus.
Consequences for the paper (to do in the next conversation):
- §2.5 calls Φ/Ψ "two natural transformations" → projection / grounding (the Φ/Ψ coupling).
- Appendix D (AD_FormalDetails.md) "morphisms (Φ, Ψ: they preserve structure and compose)" → coupling, not morphisms.
- §3 "(Inertia and AbsorbingState are being moved …)" → done; no combo left in M2 (re-measure at HEAD).
- Appendix C: regenerate (gen_appendix_C.py) — the "Combos still in M2" block must disappear.
- Appendix G #6: Open → Addressed (lots A, B1, F, P); keep the remaining debt below as pointers.
- §9: add Harnad, S. (1990). The symbol grounding problem. Physica D 42, 335–346 (verify).
Remaining debt seen on the way (not done):
- m1:Oscillator: comment in old symbols (S × I, D × I × F), minDomainsRequired 3.
- M1_CoreConcepts_README: "12 combos" and old formulas in the summary table.
- docs/CoreHypotheses/ContextSwitching.md: δ₁ still cited (SF-5).
- Stase, Hierarchy, Invariant share St × A (Resilience A × St): WS-3 collision group; Stase to pass the M2 filter.
- m3:examples: phantom predicate (G8), now used by M3_OdinsWisdom only.
- Many "S × I"-style old symbols in vs_* texts of M1/M2 (SC-2 backlog).

## Paper updates caused by the lots (2026-11-22, late) — done, measured at HEAD `78838893`
- §2.5: Φ/Ψ = coupling of two directed passages, Φ projection / Ψ grounding (Harnad 1990); "Synesthesia"
  kept (still the M3 label of the coupling); "natural transformations" removed.
- Appendix D: "morphisms (Φ, Ψ …)" → the Φ/Ψ coupling, not morphisms; Fm2/Fm1m2 not morphisms either.
- §3.2/§3.3/§3.5: SHA → `78838893`; "Combo family excluded" → M2 holds no combo since lot B1;
  Inertia/AbsorbingState "were moved". Re-measured: 82 atomic, 9 families, 35 stereopsic; M2 header
  `comboConcepts: 0`.
- Appendix C regenerated: 14 M1 GenericConceptCombos (AbsorbingState, Inertia in; m1:Processor out);
  "Combos still in M2" block gone.
- Appendix A regenerated (not on the list, but lot P touched M0): Activation in ButterflyMetamorphosis,
  Inertia now tagged (M1).
- Appendix G #6: Open → Addressed (lots A, B1, F, P), remaining debt as pointers.
- §9: Harnad 1990 added — verified (Physica D 42(1–3), 335–346, doi:10.1016/0167-2789(90)90087-6).

## Michel's decisions (2026-11-23) — Context Switching / Epistemic Pivot
- "Il y a 2 redécouvertes principales : Epistemic Pivot et Context Switching" → §8 presents both
  (Kuhn, von Uexküll added to §9 for Context Switching; von Uexküll verified: Univ. of Minnesota
  Press 2010, trans. J. D. O'Neil, orig. 1934). Appendix F #7 and #12 updated; Abstract keyword added.
- Context Switching illustrates the triple vocabulary (monoidal / epistemic / metaphoric) → §2.1
  ("pivot between representations" → "exercise in context switching", which also removes the
  ambiguity with the Epistemic Pivot).
- §7.4 whale: stays an illustration of the Epistemic Pivot only; no mention of Context Switching,
  ContextSwitching.md reference removed — "cela n'a pas de sens pour l'enfant qui n'a pas encore le
  'choix des lunettes stéréoscopiques'".

## Patch 3 (2026-11-25) — monomial reading + cold-review mechanical fixes
- Michel, 2026-11-24: "la signature M2 (formule monoïdale) pourrait être considérée comme analogue
  à un monôme" — accepted with its consequences ("ok", 2026-11-25): §3.1 retitled "A Concept Has a
  Signature"; multiset reading (Imbrication St × St = St², the only repeated factor at HEAD);
  dimensional-analysis comparison (energy / torque). Measured at HEAD 78838893: 82 concepts,
  57 distinct signatures under commutativity, 38 concepts in 13 shared groups (§3.1, §3.6).
- Cross-references fixed (§7.2, §3.4, Appendix B, Appendix D.3, §7.5, §7.3, §4.4, §6.5);
  figures renumbered in order of appearance; appendices relettered F→E, G→F (E was missing).
- §4.3: Sink and Source are Kit block names (Thermostat workshop.js), not M2 concepts — stated.
- §7.4 open points: G#6 (now F#6, Addressed) removed from the list.
- References: Howard (1980), OMG MOF 2.5.1 (2016) added and verified; in-text citations added for
  Beer, Altshuller, Osterwalder & Pigneur, Arp et al., Masolo et al., Hitzler et al., Miles &
  Bechhofer, Knublauch & Kontokostas, Sirin et al., Lamy, Sporny et al.
- Still open for Michel: Husserl (which work?); blocking points B1, B2, B4, B5 (text or ontology
  lot); placeholders [month]/[sha]/[v] and SHA alignment at assembly (Step 5).

## Blocking points, one by one (2026-11-25)
- B1 (M2 formula check) — Michel: option (a), text corrected (§2.2, §3.6, §6.3 table + "brought
  closer to their grammars", Appendix F #2). At HEAD: gate runs only the 2 G7 shapes (no bare S/I,
  no TeX) + the M3 structural grammar; no alphabet/operator check (golden_values.json M2 note).
  Debt noted, not touched: header of check-M2/M2_MonoidalFormula_Schema_shacl.ttl is stale ("run_all_
  layers does NOT execute this file" — it does, via the WS-5 validator).
- B2 (scores at M0) — Michel: "pas de scores", purge BEFORE publication (not a text-only fix).
  Instrumentation first: check_m0 1.9.0, C16 sees @context aliases (0 -> 19 files, frozen). Then the
  purge lot (WS-15/ScorePurge_2026-11-25): 38 instances + M0_INSTANCE_TEMPLATE; C16 19 -> 0, C07
  22 -> 6, D1 -684, G8 -58, G5 -4, deletions only; reasoner 37/38 PASSED + Yggdrasil frozen ERROR.
  Michel's decisions: D1 justifications -> skos:note per type, without figures ("on garde le texte sans
  le chiffre, sous une propriété qualitative existante"); D2 figures out of prose, judgement kept; D3
  changelogs untouched; D4 qualitative gap kept; D5 code reviewed separately; D6 instrument first;
  tools' scoring features kept ("Garder"); method blocks deleted ("Supprimer les blocs").
  §5.1 and §7.5 rewritten accordingly. OPEN (D5, Michel): ~30 code files still read or display scores
  (legacy Python sims in lib/simulation/FourLegs and their copies, hard-coded epistemicGap badges in
  FireTriangle/ExposureTriangle/TrophicPyramid/ButterflyMetamorphosis, gallery generator, RAG corpus
  builders, API client example, diagnose_scores.py, skill tscg-create-instance-simulation "Scores" tab).
- B4 (specialisation not readable in formulas) — Michel, 2026-12-02: option (a), text. §3.1 example now
  Tropism ⊂ Behavior (A × St × D × F ⊂ St × D × F); monomial divisibility stated as a TEST, not a rule:
  4 of the 9 subClassOf declared inside M2 pass it (Tropism ⊂ Behavior, Step ⊂ Node, Duplication ⊂
  Process, State ⊂ Node); inverse: Transducer ⊂ Processor, Bifurcation ⊂ Duplication; incomparable:
  Dissipation ⊂ Transducer, Layer ⊂ Segmentation, Context ⊂ Environment -> WS-3. §3.5: the chain is
  read in definitions, not formulas. Re-measured at HEAD 6cf6e4d1 (after WS-3 GS-5/GS-6/GS-7): 59 distinct
  signatures, 34 concepts in 11 shared groups, 38 stereopsic; Appendices A and C regenerated.
- Rebase 2026-12-02: the four unpushed commits (check-M2 header, check_m0 1.9.0, score purge, B1/B2)
  rebased on main c8eface6; golden values re-measured, same deltas as on 2026-11-25.
- B5 (gate not enforced) — Michel, 2026-12-02: text corrected (§6.4: the author's discipline, no
  automated check on GitHub, hooks check authorship only; reasoner runs by itself on changed files;
  "Only a pass is pushed"). "Pas de hook 'gate' pour l'instant mais à noter dans les pistes
  d'amélioration" -> §7.5 "Enforcing the gate". A pre-push hook was written and tested (gate
  --reasoner, refuses on FAIL / missing reasoner / tree not pushed, then `git lfs pre-push` since the
  repo uses LFS for *.gif and LFS writes its own pre-push into .githooks/) — withdrawn, not committed;
  notes kept here for when it is wanted. Gate debt found on the way: in the default mode (automatic
  reasoner on changed files) a changed instance whose ERROR is already frozen in M0_REASONER
  (Yggdrasil) fails the gate; --reasoner compares it to the frozen list and passes.
  §7.5 debt line: "the remaining combos to move to M1" (stale since lot B1) replaced by the M2
  specialisations and shared signatures under review.
- References (Michel, 2026-12-02): "Mentionner Husserl mais mettre plus en valeur Bachelard". Bachelard
  (1938, Vrin, verified) in §8 (the epistemological kernel: knowledge constructed, errors rectified
  against epistemological obstacles) and §2.1 (the metaphor guard = his "verbal obstacle"); Husserl
  (1913, Ideen I — the reference already used by M3_OdinsWisdom for K and by TerritoryMap_Dichotomy.md)
  kept in the §2.3 table for K. Both added to §9.

## D5 — no score left anywhere (Michel, 2026-12-03/04)
- "D5: plus de scores"; "Plus de scores ASFID/REVOI" -> D5 BEFORE publication (Q5, option b).
- Q1 (a): the "Scores" tab of the HTML simulations is removed (bars, δ₁ badges, numeric comparisons);
  a qualitative "Reading" tab may come later through the template and the shared shell.
- Q2 (a): old copies deleted (Ptoe ok/ src/ok src/protos DeepSeek_* Previous __test + debug session
  HTML, PlateTectonics _proto_*, Triz static/test, TscgPocletMiner previous/).
- Q3: "Si on a une simulation en js on peut supprimer celle en python" + "en rangeant les anciennes
  simulations python sous FourLegs": 9 PyGame scripts with an HTML page deleted (+ copies, launchers,
  notes, screenshots, poclet_parser.py); kept under lib/simulation/FourLegs: ComplexChemicalSynapse,
  Tpack (newer instance version, 2026-11-15), TvTestPattern (moved).
- Q4 (a): the scoring function leaves TscgPocletMiner, TscgOntologyExplorer, TscgOntologyAPIServer;
  their M0 descriptions updated with them. Open sub-question for lot 3: PocletMiner round 3 —
  deleted or turned into a qualitative reading.
- Lots: 1 deletions + FourLegs (done 2026-12-04), 2 HTML simulations, 3 tools, 4 the rest + §5.1.
- Case Study WellsFargo: NOT cited in the paper until Têi Brown, who submitted the use case, agrees
  (Michel, 2026-12-03). **Agreed by Têi Brown, architect of AEGIS, on 2026-12-31** (« comfortable
  with both references », the distinction kept: no integration, endorsement or transfer of
  rights). Cited in §4.1 and Appendix A (case-studies section added to the generator).

### D5 — decisions of 2026-12-05 (Michel)
- Lot 2 answers: 1-4 "OK" (ColorSynthesis model comparison and ΔΘ out; live score code out
  with the display; renderScores removed with its callers, no empty stub; gallery generator
  fixed, index.html regenerated); 5 "pas d'autoévaluation même sous forme de texte" — no
  self-evaluation, not even as text (badges, classes, "exceptional alignment", validation
  summaries). Lot 2 done: 3 commits (shell + template, gallery, pages).
- "PocletMiner est en standby et sera remplacé par InstanceBuilder": lot 3 = TscgOntologyExplorer
  and TscgOntologyAPIServer only (the round-3 sub-question of Q4 is void). Lot 3 done.
- "rattacher [les] 51 README d'instances au lot 4" (instance READMEs still carrying scores;
  the gallery republishes them). Lot 4 also takes the other instance documents found with δ₁
  figures (Ptoe analysis / install guide / Step3 summary, Canopy Jetpack note).
- m0:dominance (ButterflyMetamorphosis, kept by the purge): "je suppose qu'on peut le garder
  pour l'instant, c'est aussi un poclet en standby".
- CoreHypotheses: "retirer δ₁ partout"; "si δ₁ est utilisé en tant que concept (sans mesure
  scalaire) [...] on peut le laisser"; "retirer tous les gaps avec mesure et remplacer par
  l'arbitrage 'hors modèle' par au moins un observateur humain" (LayerCake_Models_The_Kit.md §6).
- Open: TriskeleToolchain specification — opcodes IF_EQ / IF_NE on "δ₁ ≈ 0" and COHERE
  "Compute δ₁": keep, rename or remove?
- Answered 2026-12-09: the opcodes exist only in the DIY design transcript (the ISA in force,
  v0.2.0 / isa.rs, reassigns 0x30 / 0x31 / 0x42); both TriskeleToolchain transcripts kept verbatim
  with a "historical" banner (Michel: "ta recommandation").
- 2026-12-09, reverses the m0:dominance item above: "plus de m0:dominance car c'est aussi une
  sorte de score scalaire arbitraire et sans légitimité" — removed from ButterflyMetamorphosis and
  IChing (instances, READMEs, Butterfly simulation).
- 2026-12-09, instance READMEs: "aucun score ne peut être auto-évalué, pas même sous forme texte" —
  degree words grading a dimension and the framework validating itself through its instances go
  with the figures (pilot: Kidneys, ButterflyMetamorphosis, RGB).

## §3 after WS-3 GS-8/9/10 and the R4 reversal (2026-12-09)
- Michel, 2026-12-09: "je confirme — une signature partagée deviendrait une dette mesurée, en voie
  de résorption par WS-3" (WS-3 R4 revised 2026-11-28, Guideline 4 "Identical Formulas Are Debt").
  §3.1: the monomial reading stays; the dimension analogy becomes a contrast (a TSCG signature is
  meant to tell its concept apart); shared signatures stated as measured debt. §3.6 likewise, with
  WS-3 under way (GS-1 … GS-10, collision groups 13 at the end of November -> 10).
- Re-measured at HEAD e06273d9: 60 distinct signatures, 32 concepts in 10 shared groups (= WS-3's
  own count after GS-8), 40 stereopsic; 10 subClassOf inside M2, 5 pass divisibility (+ Memory ⊂
  Representation). Out-of-alphabet examples now Gradient and FeedbackLoop (Memory left with GS-9).
- Stale combo examples replaced: Hysteresis is Fm2(Threshold, State, Trajectory {…}) since GS-10 ->
  §3.4 and Appendix D use AbsorbingState / CascadeAmplification; Inertia is Fm2(Storage, Entropy)
  (§3.5 chain). Appendices A and C regenerated.
- D5 status at e06273d9: lots 1-3 done (lot 2 and 3 by the conversation of 2026-12-05); lot 4 next.
