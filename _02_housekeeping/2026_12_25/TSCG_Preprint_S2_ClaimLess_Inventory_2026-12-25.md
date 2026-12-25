# TSCG — Preprint v7 §2 + « Claim less » — line-by-line inventory

**Date**: 2026-12-25 · **Author**: Echopraxium with the collaboration of Claude AI
**Base**: `main` = `5bc66c8` (HandOver commit on tag `preprint-v7-base` = `91a7368`).
**Sources of the decisions**: `claude/TSCG_HandOver_2026-12-24_ClaimLess_for_suite9.md` §3 (Michel's words),
Gs-3a decisions (`claude/TSCG_Gs3a_Inventory_2026-12-18.md` §8bis). **No patch before Michel validates.**

Status codes: **R** rewrite · **U** update to HEAD (fact drifted) · **D** delete · **K** keep · **Q** question for Michel.

---

## A. Preprint v7 §2 — `docs/papers/preprints/v7_sections/02_Architecture.md`

| # | Line | HEAD text (short) | Problem | Proposal | Code |
|---|---|---|---|---|---|
| A1 | 4–6 | « numbered as in the OMG/UML four-layer … M3 is the level every other layer instantiates » | contradicts the three verbs (M3→M2 compose, M2→M1 specialise, M1→M0 illustrate) | keep the OMG/UML numbering as a parallel **with its limits**: OMG layers are instantiation levels of one modelling language; TSCG's semantics and field differ, and its layers are linked by three verbs | R |
| A2 | 9–15 | diagram: « over 16 primitive types (Base16) »; arrows « structural composition », « instantiation in a knowledge field », « modelling of one system » | count and verbs | « 22 primitive symbols (16 generators + 6 constants) »; arrows **compose / specialise / illustrate** | U |
| A3 | 38 | GF role: operators, precedence, type system … | `**` and the marks table missing | add « the law of external composition `**` and its marks table » | U |
| A4 | 42 | « Gs (TKSL and two poles) » | « pole » retired (Gs-2) | « TKSL and the Choice » | U |
| A5 | 88–93 | « constructivist and **inspired by** the commutative Lambek calculus … borrows their shape » | already « claim less » | keep | K |
| A6 | 95–96 | precedence `×` > `+` > `|` | `**` binds tightest | `**` > `×` > `+` > `|`, example kept | U |
| A7 | 98–102 | table: Gs primitives `T, K, Ss, L, _^, _$`; one neutral per grammar | old tokens; constants | `_<`, `_>`; note the 6 constants | U |
| A8 | 104–105 | « **Base16**, the 16 primitive types 𝕋₀ … » | Σ = 22 at HEAD | « 16 generators 𝕋₀ (the name Base16 stays the TriskeleToolchain encoding) and 6 constants 𝕂 = {`_1`, `_0`, `_{}`, `_*`, `_><`, `_(.)`}: Σ = 22 » | U |
| A9 | 107–117 | « **Axioms and theorems, not facts.** primitives = axioms, formulas = theorems … » + Poincaré | a claim (axiomatics) the notation does not carry | replace by Michel's base text: « M2 formulas are expressions built from M3 primitives. They prove nothing about reality: they make the analysis of a concept explicit, in a form whose syntax can be checked and whose meaning can be debated. » Poincaré: keep or drop — **Q** (it supports « form, not matter » without claiming) | R / Q |
| A10 | 118–121 | « the gate runs two targeted constraints … A full check of the alphabet and operators does not exist yet; it is recorded debt » | **outdated**: the M2 formula parser (`547bdcd`) checks every formula — alphabet, typing per monoid, marks — gate section M2_FORMULAS (errors and warnings read at HEAD) | rewrite to the parser, with pointer §6 | U |
| A11 | 121–125 | monoidal products, not tensor products; Coherence = co-presence | — | keep | K |
| A12 | new | — | `**` absent from §2 | new subsection **« 2.4b The law of external composition `**` »**: a mark on six types, Ω (7 values), the three equilibria, 24 readings (table in App. D), formation rules, one example (Transducer `St × It × F × D | T**_<>`) | R (new) |
| A13 | 164–167 | questions K « What does it mean? », Ss « What is the sign for? », L « Is the system converging toward its attractor? » (grounding Wiener; Ashby) | drifted: HEAD K « What? », Ss « Represents? », L « Where? » (lot Gs 2026-12-17; convergence moved to A) | update the questions; L grounding re-read at HEAD | U |
| A14 | 168 | « `_^` / `_$` — positive / negative pole » | Choice | « `_<` / `_>` — Instinctive / Considered: first / last option » | U |
| A15 | 170–172 | poles; « **EquilibriumPole** `_= = _^ | _$` — neither excess nor deficit; Base16 is preserved » | retired notions | Coherence `| _<` / Incoherence `| _>`; the three equilibria: Ambivalence `_<>` = `_< | _>` (derived), Neutral `_><`, Oscillation `_(.)` (constants); drop « Base16 is preserved » | R |
| A16 | 173–175 | « Gs is an algebra, not a feedback loop » | — | keep | K |
| A17 | 202–207 | « 16 primitives … A poclet is then a **proof term** inside the system … proves nothing » | Curry-Howard claim | « A poclet **illustrates**: it shows that a maquette can be built with the kit's pieces; it proves nothing about the real system » ; 22 symbols | R |
| A18 | 236–238 | « M1 adapts them to knowledge fields » | = specialise | « specialises them » (verb aligned) | U |

## B. Other preprint passages (same article worksite)

| # | File : line | HEAD text | Proposal | Code |
|---|---|---|---|---|
| B1 | `00a_Abstract.md:23` | « inspired by the commutative Lambek calculus and monoidal categories » | keep | K |
| B2 | `04_Instances_Kits_Simulations.md:12` | « Under the Curry–Howard reading … an instance is a **proof term** » | « An instance **illustrates** the kit: it shows that its pieces *can* build a maquette … » (rest kept) | R |
| B3 | `AD_FormalDetails.md` D.1 l. 7–10 | neutral element « (`EmptyTerritory | EmptyMap`) … Territory and Map share nothing » | follows Gs-3a EmptyStereopsis: `_{}` a primitive constant, « nothing is fused » | U |
| B4 | `AD_FormalDetails.md:22` | « 𝕋₀ the 16 primitive types (Base16) » | 16 generators + 6 constants | U |
| B5 | `AD_FormalDetails.md:27–29` | « Under the Curry–Howard reading, **a poclet is a proof term** … Like a theorem of §2.2 » | « a poclet illustrates a conceptual type … »; no theorem | R |
| B6 | `AD_FormalDetails.md` new D.5 | — | the 24-reading marks table (from HEAD), Ω, formation rules | R (new) |
| B7 | `AG_SelfCritiqueLog.md:12` item 2 | « types act as axioms, formulas as theorems … not yet a grammar of the alphabet » | Curry–Howard dropped; base text; the parser exists (M2_FORMULAS) | U |
| B8 | `09_References.md:48` (Howard, 1980) | cited for Curry–Howard | delete if B2, B5 drop it — **Q** | D / Q |
| B9 | `03_GenericConcepts.md` l. 10, 38–39, 56, 58, 63, 86, 133 | old tokens, EquilibriumPole, Transducer formula `F × St × It` (old) | **§3, next section** — listed here, not in this lot | — |

## C. Repository « Claim less » (text only, no axiom)

| # | File : line | HEAD text | Proposal | Code |
|---|---|---|---|---|
| C1 | `README.md:62` | « Structural rules … (Lambek calculus / monoidal categories) » | « (inspired by the commutative Lambek calculus) » | R |
| C2 | `README.md:71` | « a **rigorous** distinction inspired by Korzybski » | « a distinction » | R |
| C3 | `README.md:103` | « Structural Grammar (Lambek calculus) » | « (inspired by the Lambek calculus) » | R |
| C4 | `README.md:122` | « Formalized via Lambek calculus / monoidal categories » | « Inspired by … » + base text + OMG/UML parallel with its limits | R |
| C5 | `README.md:332` | link « Structural Grammar Foundation — Lambek calculus formalism » | « … — notation inspired by the Lambek calculus » | R |
| C6 | `M2_GenericConcepts.jsonld:353` | property comment « … Structural Grammar (Lambek calculus). … e.g. S × I × D » | « (inspired by the commutative Lambek calculus) … e.g. St × It × D » (old bare S / I example) | R |
| C7 | `M3_GrammarFoundation.jsonld:25` | « It **defines the mathematical foundation** — the commutative Lambek calculus … » | « Its notation is **inspired by** … » | R |
| C8 | `M3_GrammarFoundation.jsonld:46–49` | key `mathematical_foundation.formalism` = « Commutative Lambek Calculus / … » | value « Inspired by: … »; references kept. Key name: keep (**Q**) | R / Q |
| C9 | `M3_GrammarFoundation.jsonld:129` | « Explained within the commutative Lambek framework only » | « … within a notation inspired by the commutative Lambek calculus » | R |
| C10 | `M3_GrammarFoundation.jsonld:251` | dualityOperator: « Corresponds to negation in propositional logic via the Curry-Howard correspondence » | **delete** the sentence: the Choice is an arbitrary pair, not a negation | D |
| C11 | `M3_GrammarFoundation.jsonld:415–419` | node « Terms (Proof Terms) », role « Instances that prove a system inhabits a conceptual type », key `curry_howard` « Poclet = proof term » | label « Terms (instances) »; role « Instances that illustrate a conceptual type (maquettes) »; **delete** `curry_howard` (a bare key: D1 −1, a real deletion) | R / D |
| C12 | `M3_GrammarFoundation.jsonld:1032–1033` | Layer Cake comment « rooted in the commutative Lambek calculus … upon which all other layers are built »; `semanticSignature` « …commutative_Lambek_calculus_foundation » | « inspired by »; three verbs; signature token — **Q** | R / Q |
| C13 | `M3_GenesisGrammar.jsonld:23` | « M3 is the level that every other layer instantiates … (commutative Lambek calculus) » | three verbs + OMG limits; « inspired by » | R |
| C14 | `M3_GenesisGrammar.jsonld:44` | `formalism` value | as C8 | R |
| C15 | `M3_EagleEye.jsonld:64`, `M3_SphinxEye.jsonld:64`, `M3_OdinsWisdom.jsonld:55` | `mathematical_foundation` values | « Inspired by … » | R |
| C16 | `M3_GrammarFoundation_README.md:64, 273, 296` | « Lambek Calculus formalism », « Lambek Calculus — free commutative monoidal categories », « explained entirely within the Lambek calculus » | « inspired by » | R |
| C17 | `M3_GrammarFoundation.jsonld:458`, M3 « former Hilbert / tensor formalism » lines | history of the migration | keep | K |
| C18 | `M2_GenericConcepts.jsonld` 1900, 1957, 2008, 2023, 3384 (Noether, Nyquist …) | domain examples | keep (not claims about TSCG) | K |

Expected gate effect of C: text only; C11 deletes one bare key (M3 D1 −1, shown with its reason); reasoner on the
changed M3 / M2 files. Versions: GF, GG, EE, SE, OW, M2 patch bumps; README / preprint no version.

## D. Questions (one at a time)

1. **Qualifier** (HandOver 2026-12-24 §6): « semi-formal language for concept description » or « proto-axiomatic »?
   It fixes the wording of A9, C4, C7.
2. A9: keep the Poincaré quotation?
3. C8 / C12: keep the key `mathematical_foundation` and the token `commutative_Lambek_calculus_foundation`, or rename?
4. B8: drop the Howard (1980) reference once Curry–Howard is gone?
