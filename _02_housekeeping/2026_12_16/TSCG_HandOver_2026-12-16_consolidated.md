# TSCG HandOver — consolidated state (2026-12-16, night)

**Date**: 2026-12-16 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4), **consolidated**: one document is enough to resume.
It carries forward what is still open in `_02_housekeeping/2026_12_15/TSCG_HandOver_2026-12-15_consolidated.md`
(kept as history) and adds the session of 2026-12-15 evening → 2026-12-16 night.
Written against HEAD `7a2346b` + patch `0001-M2-16.64.0-Cluster.patch` (delivered, **to apply and push by
Michel**). Items marked *(re-measured)* were checked in this session; the others are carried unchanged.
Every number is a *pointer to re-measure at HEAD*, not a fact.

**Replaces as entry point**: the 2026-12-15 consolidated HandOver (and, through it, the earlier chain).

---

## 1. Load first — by name

- `head-over-memory`
- `tscg-ontology-diagnosis-pipeline`
- `tscg-m2-candidate-filter` (the M2 review is a retro-application of its Test 1)

Then read at HEAD: `ontology/M2_GenericConcepts.jsonld`, `ontology/M3_GenesisGrammar.jsonld`,
`ontology/M3_GrammarFoundation.jsonld`, `ontology/M3_OdinsWisdom.jsonld`, `ontology/M0_Common.jsonld`,
`ontology/M1_CoreConcepts.jsonld`, `ontology/toolchain/validator/checks/axis.py`,
`ontology/docs/_01_Worksite/worksite.yaml`.

**First action**: check whether the Cluster patch is on HEAD (`owl:versionInfo` of M2 = 16.64.0). If not,
Michel applies it (`git am -3`) → `run_all_layers.py --reasoner` → push.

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
  hierarchy is semantic, the formal check is **non-collision** of normalized formulas (sort the factors of
  `×`, the terms of `+` and the qualifiers after `|`; polar pairs as tuples); an Fm2 may take an M1 combo as
  argument; M1 combo nodes keep only `m1:structuralGrammarFormula`; `m2:isStereopsic` is derived from the
  formula.
- **Settled on 2026-12-15** (Michel): Alignment = `A × It × D | V + O | L | T` ⊑ m2:Process (negative
  feedback; loop closure carried by D and T); Constraint ↔ Threshold `m2:dualCounterpart`; facet vs
  ConceptContract (a role conferred by the maquette is a facet, a capability of the concept is a contract);
  facet values flat and non-derivable; no facet value ending in *-able*; avoid "Generic" and "Component"
  in M0 vocabulary.
- **Settled on 2026-12-15/16** (Michel, this session):
  - **Cluster** = `A × It | R + V | K | Ss`, `m2:implements m2:Boundable` — "a coherent group according to a
    proximity criterion that is not necessarily location": proximity on a chosen subset of the state
    variables (K), membership testable (V), representable (R), designated by a sign — label, number, name,
    colour (Ss). Not exhaustive (some elements belong to no cluster) → Segmentation is not a parent; the
    edge is carried by the **contract Boundable, not by St** (elements close, not linked; St-as-boundary
    would also make Cluster = Scope + K + Ss). A = a centre or a density mode; chain-like clusters
    (single-linkage, DBSCAN) are a limit case. D (would make it a process: clustering), T (not general),
    O (doubles V) set aside. Parent m2:GenericConcept (a parent would restrict its meaning); family
    **Ontological, single** (two families rejected: a partition must stay a partition; the informational
    side is read in the formula); perspective dual.
  - **A class is not a cluster**: a family defined by an exact condition (polyhedra families, botanical
    "fruit") has no proximity and no centre; a prototype category (culinary "fruit", Rosch) is a cluster.
- **M0**: all instances will be remodelled (canonical format: ScaleModelPart + `m0:prototype` +
  `m0:pole` + `m0:partOf`, `m0.<name>:` prefix, no copied formula, no self-validation, declared
  terms only). Until then, in M0 only IRIs are repointed; misfits are logged for the remodelling.
- No score may be self-evaluated, not even as text; a page keeps no copy of a GenericConcept
  formula; a polar pair is shown as an array `[f1, f2]`.

---

## 3. Done in this session

- **Patch `0001-M2-16.64.0-Cluster.patch`** (commit `f032032` in Claude's clone, author Echopraxium) —
  **delivered, not yet on HEAD**. M2 16.64.0: Cluster as above; family Structural → Ontological
  (`genericConceptCount` Structural 22 → 21, Ontological 8 → 9); isStereopsic true (stereopsicInstances
  61 → 62); hasDominantM3 loses Structure; comment, 9 examples (astronomy, genetics, marketing,
  epidemiology, linguistics, machine learning, graph theory, Bourdieu's social space, culinary vs botanical
  "fruit") and semanticSignature rewritten; Boundable comment lists Cluster; changelog 16.64.0 added,
  16.61.0 dropped. **Collision groups 1 → 0** (74 formulas; Polarity alone keeps `St × It × A`).
  Gate PASS, no counter moved; M2 reasoned PASSED; `--reasoner` M0 sweep = M0_REASONER (44 files,
  1 not passed, frozen). **To re-read by Michel**: the semanticSignature
  (`proximity_grouping + attractor_centre + testable_membership + chosen_criterion + designation`) and the
  Boundable sentence ("m2:Cluster — a group delimited from the elements that belong to no cluster") were
  drafted by Claude.

---

## 4. Open — resume here

1. **Exploration "Gc" — a fourth monoid for succession / circular causality** (nothing written in the
   repository; decided as a direction, not as a lot). Origin: FeedbackLoop (item 2). Findings:
   - M3 has **no loop atom and no sequential operator**: `×`, `+`, `|` are free **commutative** monoids,
     one operator per grammar (`grammar_foundation:monoidalProduct`). They say what is *together*, never what
     comes *before / after*. In categorical terms TSCG has three parallel compositions (⊗) and no serial one
     (∘). A loop is a connection (output → input), not an ingredient: a 17th atom (Base16 is a hard limit)
     was set aside; a categorical trace would need arrows with inputs/outputs, which commutative formulas do
     not have.
   - **The only feedback carrier in M3 today is the text of L** (`odins_wisdom.typeL`: "cybernetic interface
     — converging or diverging", Wiener / Ashby), which is the known L debt (Michel's reading:
     "located / situated"). Rewriting L would remove it — Gc would take over that role.
   - **Origin**: Gc emerged by **serendipity** (Michel, 2026-12-16) — from a question on FeedbackLoop, not from
     a search for a new grammar; the dry run (below) is what turns it from a find into a decision.
   - **Draft agreed with Michel (2026-12-16)**:

     | Item | Symbol | Role | Law |
     |---|---|---|---|
     | Grammar (monoidal) | **Gc** | 4th monoid, **non-commutative**; its generators are whole formulas of Gt, Gm, Gs (no primitive of its own: Base16 unchanged) | — |
     | Epistemological name | **Causality** | `a -> b` reads "a produces / acts on b", **not** "a comes before b" (mere order stays with T) | — |
     | Metaphoric name | **Odin's Sacrifice** | Hávamál 138–139: Odin hanging on Yggdrasil, "myself to myself" → circular causality yielding the runes (signs). The comment must say: the hanging, **not** the eye given to Mímir (that is Odin's Wisdom, Gs); a *fruitful* sacrifice, not a loss | — |
     | Operator | **`->`** | succession / transmission between stages (whole formulas) | associative, not commutative |
     | Neutral | **`_%`** | the direct wire — "100 % is transmitted" (renamed from `_-`, which could be read as a subtraction; Michel, 2026-12-16) | `x -> _% = _% -> x = x` |
     | Absorbent | **`_@`** | the sink, "/dev/null" | `x -> _@ = _@` |
     | End of circuit | **`_!`** | the chain stops; upstream keeps its meaning | a **formation rule**, not an equation: nothing may follow `_!` |
     | Free port | **`_?`** | "à valuer" — a hole: an end to be connected, or a stage to be specified | a **syntactic variable**, not an element (see below) |

     A loop would read `_? -> f1 -> f2 -> f3 -> _?`, closed by connecting the output `_?` to the input `_?`.
   - **Symbols checked free at HEAD**: `->` (only in prose and two SHACL comments), `_%` (only inside `strftime` formats in Python scripts — a coincidence), `_@`, `_!`, `_?`,
     `Gc`, "Causality" (one prose mention in M1). **Rejected with reason**: `_>`, `_)`, `_]` (`_`-prefix marks
     elements; `)` and `]` break the parentheses of `->` chains, polar pairs `[f1, f2]` and Fm2 blocks
     `{ properties: [...] }`); `=>` (reads as logical implication); `_-` (reads as a subtraction); other neutral candidates examined and set aside (Michel retained `_%`, 2026-12-16): `_~` (logical negation / "approximately" — clashes with the poles `_^` / `_$`), `_<->` (contains `->`; and a two-way link is a loop, not a neutral), `_...` (reads as "to be completed" = `_?`, or "and so on" = a loop; three characters), `_//` (comment opener in JS / C++, floor division in Python, "parallel" in geometry — the opposite of serial composition; "channel" = m2:Channel), `_>>` (visual noise next to `->`; oriented, while the neutral is transparent on both sides); `_:` / `_:=` (RDF blank-node prefix);
     `_#` (superseded by `_?`); names "Context" (m2:Context, `@context`, CTX checks, "terminology
     contexts"), "Prism" (already the observer's point of view in `docs/CoreHypotheses/EpistemicPivot.md`),
     "Layout" / Gl (overlaps St and reads as "grammar of L"), Gp.
   - **Lead, not decided**: a **derived operator `<->`** (no `_`: not an element) for **mutual causality**, the
     smallest loop — `a <-> b := a -> b -> a` with the output joined to the input (built from `->` and `_?`,
     adding nothing to the algebra, as `_=` is defined by `_^ | _$`). Examples: predator / prey, coupled
     oscillators, supply / demand. A test for the dry run.
   - **Classes settled (2026-12-16)**: of the four items only `_%` (neutral) and `_@` (absorbent) are
     *elements* defined by a law; `_!` is a **formation rule** ("nothing follows"); `_?` is a **syntactic
     variable** — every axiomatics has variables, and they are not elements (so no new kind of "lawless
     special element" is needed).
   - **Open points**: (a) how a loop is closed (convention "output `_?` joined to input `_?`" vs an explicit
     closure); (b) the **interchange law** with `|` — e.g. `(a -> b) | (c -> d) = (a | c) -> (b | d)` (two
     chains fused stage by stage = the chain of the fusions; the law that links the two compositions of a
     monoidal category). It would be the **first axiom linking two grammars**; whether it is *true* for TSCG
     is Michel's decision, not a given; (c) precedence of `->` relative to `× > + > |`; (d) the L reading
     must be settled together with Gc.
   - **Criteria for adopting Gc (Michel, 2026-12-16)**: (1) **naming coherent across the three
     vocabularies** (monoidal / epistemological / metaphoric) — a positive indicator, strongest when the
     metaphor matches the *structure* (Odin "myself to myself" = output fed back to input, yielding signs),
     but an indicator, not a proof; (2) **does it bring TSCG closer to a genuine axiomatics?** Grid measured at
     HEAD (`m3:grammar_foundation:axioms` in `M3_GrammarFoundation`):

     | Requirement | State at HEAD |
     |---|---|
     | primitive terms listed | yes — Base16 |
     | laws of each operator | partial — `×`, `+`: associativity, commutativity, neutral; `\|`: associativity and neutral only (commutativity — confirmed by Michel — missing from the list, see §5); pseudo-absorbent law of `_*` absent |
     | laws between operators | none — only a precedence `× > + > \|`, a writing convention, not an axiom |
     | independence of primitives | partial — argued for the Gs primitives (e.g. L "not derivable from A nor V"), less systematically elsewhere |
     | derived consequences | one, unnamed as such: the **non-collision check** — sorting factors is legitimate *only because* the operators are commutative |

     What Gc would add: a law of a new kind (non-commutativity → normalization must keep order inside Gc:
     an axiom driving a tool); elements defined by laws (`_%`, `_@`); a formation rule (`_!`); variables
     (`_?`); and possibly the first inter-operator axiom (interchange law). **Condition**: Gc counts as a step
     toward an axiomatics only if its laws and its interchange law with `|` are written, and at least one
     consequence is checked by a tool (normalization / non-collision extended to Gc). Otherwise it is only
     more vocabulary.
   - **Anti-overfitting guard (proposed to Michel, accepted as the next step)**: before any M3 lot, rewrite
     **dry, outside the repository, at least three M2 concepts** with Gc — FeedbackLoop, Alignment, Workflow,
     and Processor (added below) —
     and keep Gc only if each gains something *inexpressible* without it. Rule of sobriety afterwards: `->`
     enters an M2 formula only if order or the loop is *constitutive* of the concept. Precedent: `_=`
     ("revisit when ≥3 M0 poclets demonstrate insufficiency"). Candidates where order / circularity is in the
     definition but not in the formula *(re-measured)*: Process, Behavior, Step, Processor, Regulation,
     Alignment, FeedbackLoop; ordered by nature: Workflow, Path, Trajectory.
   - **Why it matters (Michel, 2026-12-16)**: causality / directionality fills a gap of the grammar with
     respect to TSCG's stated ambition of describing combinations of a **cybernetic** nature — written at
     HEAD in `M3_GenesisGrammar` ("cybernetics — systems observed through feedback and control (ASFID)"),
     in the M3 text of L (Wiener, Ashby) and in M2 (Regulation, Homeostasis, Alignment, FeedbackLoop). The
     three commutative grammars can say *what* is in a regulation loop, not *which way* it runs nor that the
     output returns to the input. Two nuances: (1) part of cybernetics needs no direction — e.g. Ashby's
     requisite variety (cited in m2:ValueSpace) is a capacity comparison, not a loop: commutative formulas
     stay right there (rule of sobriety); (2) **second-order cybernetics** (von Foerster: the observer is part
     of the loop) — the Territory ↔ Map loop was moved out of the model by Michel's decision of 2026-11-18
     (m3:AlignmentLoop deprecated, WS-15 SF-3). Gc describes the loops *of the modelled systems*, not the loop
     *of modelling*; this does not reopen that decision, but the question should be settled explicitly if it
     comes back rather than reopened by accident.
   - **Gc as disambiguation (Michel, 2026-12-16)**: Gc can settle what is *implicit* in formulas that today
     must be "explained" in prose. Measured at HEAD — comments that carry a direction the formula cannot:
     Processor (`St × It × F × D | T`: "both entity … and **morphism**", an input → output arrow not shown);
     Transducer (`… | T | _=`: converts a flow *of* one type *into* another); Signal (`It × F | Ss | T`:
     "emitted, transmitted, received (T)"); Step (`… | O | T | L`: "observed in a time order (T)"); Alignment
     (loop closure "carried by D and T"); m1:Hub ("Convergence taken as the whole polar pair (`_^` **then**
     `_$`)"). **T currently carries two senses**: temporality proper (lasting, unfolding in time — Process,
     Transducer in steady state) and direction (what produces / precedes what follows — Signal, Processor,
     Alignment's loop). With Gc: **T for time, `->` for causality**.
   - **Measurable guard for the dry run**: Gc encodes **only what the comment already asserts**, never a new
     precision. Its value is counted as the number of explanatory sentences a rewritten formula makes
     redundant. A rewrite that adds meaning absent from the prose = overfitting; one that makes a sentence
     unnecessary = disambiguation. **Dry-run candidates: FeedbackLoop, Alignment, Workflow, Processor.**
   - **Correction and relation to Φ / Ψ (2026-12-16)**: TSCG *does* have directed arrows —
     `M3_GrammarFoundation` declares "MORPHISMS: Φ (Gt→Gm), Ψ (Gm→Gt) — structure-preserving, they compose" —
     but **between whole grammars**, not **inside formulas**; Gc would bring direction into formulas. Φ / Ψ
     are **not** made redundant by `->` (Michel asked; answer: keep them): Φ = PROJECTION (keeps some
     invariants, distorts others), Ψ = GROUNDING (symbol grounding, Harnad 1990), and **Ψ is not the inverse
     of Φ** ("what the projection lost does not come back") — the epistemological core (the map is not the
     territory). Replacing them by plain `->` would make `t -> m -> t` look like a return to the start.
     Intended coexistence: `->` gives the **order and causality** of a loop; Φ / Ψ give the **law of each
     passage** across the Territory / Map boundary (a step `t -> m` is a Φ-passage, with loss; `m -> t` a
     Ψ-passage, which does not restore it). About 70 files cite Φ / Ψ (ontologies, preprint, Smart Prompts,
     simulations; some are screenshots).
   - **Territory ↔ Map loop (Michel, 2026-12-16)**: `|` symbolises synergy — the stereopsic perspective,
     *synchronic* (both views at once, commutative) — but cannot express the **double feedback** between
     Territory and Map, i.e. the improvement of each by the other, which is *diachronic* (in turn,
     oriented). Gc could write it: `_? -> t -> m -> t -> _?` (output joined to input), `t -> m` = Φ,
     `m -> t` = Ψ. Algebraically `t -> m -> t` and `m -> t -> m` are **one cycle** read from two starting
     points; Michel's "two improvement loops" differ by *what is watched improving* (the Map refined, sense Φ;
     the observation sharpened, sense Ψ) — one cycle with two readings, or two cycles: Michel's call.
     **Writing this cycle in the grammar reopens the decision of 2026-11-18** (m3:AlignmentLoop deprecated:
     the iteration belongs to the validation by the users and observers, outside the model). Gc makes the
     loop *expressible*; whether it *belongs in the model* is a separate decision, still open. If reopened,
     a dry-run test: write the loop with `->` and check that it respects "Ψ is not the inverse of Φ".
   - **Impact if adopted** (M3 lot, Scenario 2, full pipeline): `M3_GrammarFoundation` (grammars, special
     elements, three terminology contexts), `M3_OdinsWisdom` / a new grammar file, `Fm2_notation.ebnf` +
     `fm2_notation.py`, SHACL shapes, the collision normalization (order becomes significant inside Gc).
1b. **Test "TRIZ as an alternative M2 layer"** (Michel, 2026-12-16; to run **after** the Gc dry run). Not
   adding TRIZ to M2: checking whether the 40 TRIZ principles could form **another M2 built on the same M3**,
   beside the current one. Purpose: a test of the **generality of M3** — if M3 can only express the current
   M2, the grammar is overfitted to it (overfitting at M3 level); if it carries a second layer born elsewhere
   (Altshuller's patent corpus, not TSCG), it behaves like a genuine axiomatics able to carry several
   theories (the axiomatics criterion of item 1). Context: Michel sees the Layer Cake as a possible
   *descendant* of TRIZ with a more formal architecture (Su-Field ↔ M3; 40 principles ↔ M2; standard
   solutions ↔ M1; patents ↔ M0 / the ≥ 6-domain rule; contradictions ↔ polar pairs, `dualCounterpart`);
   what TSCG lacks to be one is TRIZ's **prescriptive** side (from a contradiction to principles to try).
   - **State at HEAD** *(measured)*: the 40 principles already exist in `M1_SystemicModeling` as 40
     instances of `m1:extension:systemic_modeling:TrizPrinciple` (`Principle_01` … `Principle_40`: label,
     number, family, example, parentCombo), referenced by `instances/systemic-frameworks/Triz/M0_Triz.jsonld`
     (families Transformational / Methodological / Compositional). **None has a formula**; their only link is
     `m2:mobilizes` (declared nowhere) to three M2 concepts each, often a repeated generic pair
     (Transformation + Pattern, or Process + Workflow) — e.g. 01 Segmentation: Transformation, Pattern,
     Modularity; 23 Feedback: Process, Workflow, FeedbackLoop; 24 Intermediary: Transformation, Pattern,
     Mediator.
   - **Expectations (to be checked, not facts)**: (1) a TRIZ layer would be of **another nature** — M2
     concepts are *nouns* (what a system is / does), TRIZ principles are *verbs* (what one does to a system):
     an M2 of **transformations**, written as **rewrite rules** *before ⟹ after* on formulas, not as new
     formulas (which would collide with M2 and inflate it). In categorical terms: objects vs arrows — and
     arrows need Gc (e.g. 13 "Do it in reverse" `a -> b` ⟹ `b -> a` is impossible without
     non-commutativity; 10 Preliminary action `x` ⟹ `p -> x`; 24 Intermediary `a -> b` ⟹ `a -> c -> b`;
     23 Feedback `x` ⟹ `_? -> x -> _?` closed; 25 Self-service: a loop on `x`); (2) **partial**: the
     generic principles would fit the alternative layer, a good part of the end of the list is physical
     (mechanics substitution, pneumatics / hydraulics, porous materials, phase transitions, strong oxidants,
     composite materials…) → M1 — TRIZ would itself be a small Layer Cake; (3) TRIZ's second generic layer,
     the **39 parameters** of the contradiction matrix (weight, speed, reliability…), measurable quantities
     (V, O), would also have to be expressed for a complete alternative M2.
   - **Protocol**: a sample of about ten principles across the three families, plus a few parameters. For
     each: (1) writable with M3 atoms and operators only, Gc included, as a rule *before ⟹ after*?
     (2) generic (≥ 6 domains) or physical? (3) collision-free within the sample? (4) does it *need* Gc?
     Verdict: does M3 carry a coherent alternative layer, and for what share of TRIZ. The test and the Gc dry
     run reinforce each other: Gc supplies the arrows TRIZ needs; TRIZ supplies Gc with evidence from outside
     TSCG.
2. **FeedbackLoop review** *(re-measured)* — Michel's intuition: **M2** (to discuss). Facts:
   - formula written with concept names (`m2:Process × m2:Alignment × m2:Homeostasis`) — the only one in M2;
   - its **positive pole cannot contain Alignment** (amplification moves away from the attractor; Larsen
     effect = the ready example). Poles map nearly onto Alignment (negative) and Amplification (positive):
     if FeedbackLoop were only "one or the other", an Alignment ↔ Amplification `dualCounterpart` would
     suffice; what neither carries is **the loop itself** (output fed back to input, whatever its sign) →
     item 1;
   - `m2:expression` `k · (…)` and `poleMapping` `-k · (…)` / `+k · (…)` are not grammar; the labels
     `p=1` / `p=0` are inverted against the signs; `m2:feedback_polarity` adds a third value "Mixed" to a dual
     concept;
   - stale copies: Process copied as `D × F` (HEAD: `D × F | T`), Homeostasis as `A × St × F` (HEAD:
     `A × St × F | L`), `structuralExpansion` in the old S / I notation; bare sub-keys (`formula`,
     `contribution`, `values`…).
3. **Polarity** — out of collision since 16.64.0 but carried facts remain: only `nary` in M2; cites six
   concepts absent at HEAD (Opposition, Spectrum, Dimension, Duality in `distinctionFromRelated`; Switch,
   Mode in `historicalNote`); homonymy with the meta-property `m2:hasPolarity`; used by **7 M0 JSON-LD
   instance files** *(re-measured; the previous HandOver said 8)* — ExposureTriangle, NuclearReactorsTypology,
   PhaseTransition, Transistor, IChing, Bmc, Triz_Examples (6 citations) — partly as free strings
   (`"m2:Polarity (N=9)"`, `"m2:Mode (degenerate case) + m2:Polarity"`); M1: SystemicModeling Principle_13
   and Principle_22 (`m2:mobilizes`); M1_Mythology README in the old `S⊗I⊗A`.
4. **Scale models** (carried): M0 lot — Thermostat remodelled with ScaleModelRole (untangle
   `m0.thermostat:Instruments`); increment 2 — facet `ScaleModelModularity` (Modular / Dedicated; first SHACL
   rule for FacetValue obligations to write); later — a module defined once and cited by several maquettes.
   Note: ScaleModelRole (Sensor → Regulator → Actuator) already describes a loop as a configuration of
   roles; relate it to Gc if Gc is adopted.
5. **Michel's reading of texts Claude drafted** (carried): revised M2 concepts, M1 combos (Emergence, Agent,
   Action, Trigger, Duplication, Bifurcation, Substrate, Hub, Topology), contracts (Agentive, Saturable),
   Network, NetworkArchitecture — plus the two Cluster texts of §3.
6. **Agent-as-nature texts** still at HEAD (carried): m2:Scope `discoveryContext`, m2:Context `vs_Observer`,
   m2:Node example "Agent in multi-agent system".
7. **Other M2 review axes** (carried): declared vocabulary, residual self-evaluation; then M0 instance by
   instance toward the canonical format.
8. **WS-1 items** (carried): VOC-traits, VOC-valuespace, VOC-signature; lead `m2:counterExample`.
9. **Leads** (carried): a logistic-curve poclet (Constraint asymptote, Threshold inflection, Alignment).
10. **Outside the review** (carried; re-read their state before resuming): preprint v7 D5 lot 4 and Step 5;
    SC-9 tensor purge; CognitiveBiases poclet Step 3; PietStep.

---

## 5. Debts (logged, not fixed)

**New this session**
- `m2:hasFamily` values are **strings** (`"m2:Ontological"`) while the property is an `owl:ObjectProperty`
  with range `m2:GenericConceptFamily` (should be IRIs).
- `m2:Ontological` family comment "Fundamental system entities and boundaries. **S → F patterns.**" — the
  second sentence is stale (old S notation) and fits neither Cluster nor Observer nor Context.
- Copies of Cluster's old formula (not touched, as in earlier lots): preprint v7 Appendix C
  `docs/papers/preprints/v7_sections/AC_ConceptCatalogue.md` (generated by `gen_appendix_C.py`, regenerate
  before publication — it also still shows Alignment, Invariant, Relation in their old forms); old Smart
  Prompts v15.x; `src/Metaconcepts_List.py`, `src/tscg/ontology_tools/migration/TSCG_migration_README.md`,
  `docs/papers/inputs/Network_Decomposition_Report.md`.
- `m2:Boundable` capability "Persistence — the delimitation holds as long as the implementor keeps its
  identity": for Cluster the delimitation holds as long as the criterion (K) is kept — to re-read.

**Toolchain** (carried)
- 10 AXIS-2 on World2DProjection (M1_Cartography facet values not registered; frozen).
- `test_shacl_runner.py::test_bare_S_in_formula_is_one_result` fails (pre-existing).
- rdflib fails on `GROUP_CONCAT(DISTINCT …)` over an unbound variable (use `COALESCE`).
- Idea: a gate check deriving `m2:isStereopsic` from the formula; idea: a gate check for formula
  **collisions** (this session measured them with a throw-away script; no tool counts them).

**M3**
- *(new, independent of Gc)* `m3:grammar_foundation:axioms` (M3_GrammarFoundation) lists for `|` only
  associativity and neutral: **commutativity of `|` is missing** from the list although the same node states
  "All three are associative and commutative" — **Michel confirms (2026-12-16): `|` is commutative**, so this
  is an omission to repair (add `stereopsis_commutativity: a | b = b | a`), not an open question; the
  **pseudo-absorbent law** `_* | a = _*` (defined in
  `SpecialElements`) is not among the axioms either. Fixable in an M3 lot even if Gc is not adopted.
- Node L: `m3:odins_wisdom.typeL` reads L as convergence, against the "located" reading — now linked to
  item 4.1 (Gc).
- Ss written "Sign?" in M3_OdinsWisdom (2 places).

**M2** (carried)
- F9: Ss used with × in Code, Signature, Language.
- Trajectory `A × D × F` has no T although "over time"; Dissipation has a lone pole `_$`.
- Contracts with no implementer: Agentive, Saturable (Pluggable: Network; Boundable: Channel, Cluster).
- `m2:progress` stale (genericConceptsDefined 92, completionPercentage 100).
- Layer `eagleView.dimensionSemantics` lacks Im and L; Step `sphinxView` stale.
- `m2:mobilizes` declared nowhere (60 uses in instances).
- `m2:distinctFrom` keyed by concept IRIs = phantom predicates (G8): no new key may be added.

**M1** (carried)
- `m1:structuralGrammarFormula` declared nowhere; 8 `uniqueContribution` bare keys; m1:Propagation copies
  Cascade / Duplication in the old notation; Constraint's formula copied as `St | L` (Permeability,
  ConstraintBalance); worksite SC-6b (Gatekeeper); extension combos still carrying primitives in
  `Fm1m2(…)`; `M1_Extension_README_TEMPLATE.md` stale; `layout` mixes connectivity statistics and shapes.

**Worksite** (carried)
- WS-13 L1 / L4 still `todo` — probably superseded by the review: to mark with Michel.

**M0 (input for the remodelling)** (carried)
- FourStrokeEngine cites Alignment with the old `I⊗A⊗S` (JSON-LD ×3, README).
- 4 instances cite the undeclared `m2:Boundary` (m1:Boundary exists: `Fm2(Identity, Space)`), 9 cite
  `m2:Flow`.
- 14 instances map `m0:` to their own file; ButterflyMetamorphosis copies Memory's old `∫(D−F)dτ`;
  strings left from the review (CellSignalingModes, NuclearReactorsTypology, ColorSynthesis / HSL / Ptoe
  m1:Topology).
- Files citing `m2:Emergence` or `m2:Trigger` (29 outside ontology/Ref, _02_housekeeping, the worksite and
  the backups).

**Proposed extensions** (carried): M1_Philosophy (needed for Magic Color Wheel), M1_PoliticalScience.

---

## 6. Resume prompt (suggested)

> Lis le HandOver consolidé `_02_housekeeping/2026_12_16/TSCG_HandOver_2026-12-16_consolidated.md` (HEAD ou
> Project). Vérifie que M2 16.64.0 (Cluster) est sur HEAD. Puis lance l'essai à blanc de Gc (§4.1) :
> réécris hors dépôt FeedbackLoop, Alignment, Workflow et Processor avec `->`, en n'encodant que ce que
> leur commentaire affirme déjà, et présente-moi pour chacun les phrases explicatives rendues superflues
> avant toute proposition de lot M3.
