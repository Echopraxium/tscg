# TSCG — Preprint v7 §3 (GenericConcepts) — line-by-line inventory

**Date**: 2026-12-27 · **Author**: Echopraxium with the collaboration of Claude AI
**Base**: `main` = `7c412cf` (lot §2 + « Claim less » pushed). File:
`docs/papers/preprints/v7_sections/03_GenericConcepts.md`. **No patch before Michel validates.**

Status codes: **R** rewrite · **U** update to HEAD (fact drifted) · **D** delete · **K** keep · **Q** question for Michel.

Measured at `7c412cf` (M2_GenericConcepts 16.65.1, `check-M2/check_M2.py`):
- **74** concepts carry `m2:hasStructuralGrammarFormula` (the text says 82).
- Families (9): Structural 21, Dynamic 14, Ontological 9, Regulatory 9, Informational 8,
  Relational 5, **Thermodynamic** 5 (the text says « Energetic »), Adaptive 2, Teleonomic 1.
- **Collisions of normal forms (MF005): 0** — the text says « 32 of 82 in 10 groups ».
- Parser findings: MF001 ×2 (Gradient `F × T  or  It × T`; FeedbackLoop written with
  named concepts), MF002 ×3 (`Ss` inside `×`: Code, Language, Signature), MF007 ×8.
- **10** concepts have a polar pair (Coding, Pattern, Synergy, Fusion, Activation,
  Convergence, Composition, Amplification, Entropy, Coherence) — the text says « ten » (K).
- Writing: **60** formulas use `|`, 13 are Gt only, 1 is Gm only (Context) — the text says
  « 40 of the 82 use `|` ».
- Specialisations inside M2: **14** declared; the divisibility test (every token of the
  parent's formula, with multiplicity, appears in the child's) passes for **8**: Dissipation
  ⊂ Process, Memory ⊂ Representation, Network ⊂ Graph, Link ⊂ Relation, Graph ⊂ Space,
  Tropism ⊂ Behavior, Step ⊂ Node, Transducer ⊂ Processor. It fails for Layer ⊂ Context,
  Context ⊂ Environment, Resilience ⊂ Identity, Role ⊂ Behavior, Alignment ⊂ Process,
  Processor ⊂ System. (The text says « 5 of the 10 », on Gt monomials only.)

## A. Lines

| # | Line | HEAD text (short) | Problem | Proposal | Code |
|---|---|---|---|---|---|
| A1 | 3–11 | monomial reading; « (The pole, `\| _^`, …) » | old token; « pole » | « (The Choice, `\| _<`, the marks `a**ω` and the Map part … fall outside the monomial.) » | U |
| A2 | 13–19 | « at HEAD `e06273d9`, 32 of the 82 … share their signature … in 10 groups (60 distinct signatures) » | measured now: **0** collisions of normal forms (parser MF005), 74 concepts | « Two concepts that share a signature are debt (rule R4 of WS-3); the M2 formula parser measures it (MF005), and at HEAD `<sha>` no two of the 74 concepts share a normal form. » | U |
| A3 | 21–27 | Homeostasis `A × St × F \| L` « read through Localizability — is the system converging toward it? » | formula unchanged, but L is now **position** (Where?), convergence moved to A | « … held near an attractor (A), and situated (L: inside, outside or on the boundary of what it regulates) » — wording **Q** | R / Q |
| A4 | 26–27 | « a structural claim in the language of free commutative monoidal categories » | claim less | « a structural claim, in a notation inspired by free commutative monoidal categories (§2.2) » | R |
| A5 | 31–37 | Tropism / Behavior; « only 5 of the 10 declared inside M2 pass it at HEAD `e06273d9` » + list | now 14 declared, 8 pass (list above) | update counts and list; keep « a test, not a rule of the ontology » | U |
| A6 | 38–40 | Polarity: Entropy `F × It × D \| _^` and `\| _$` | old tokens; « poles » | « The Choice: one formula, two options. Entropy is `F × It × D \| _<` and `F × It × D \| _>`; Coherence and Incoherence are the two options of `A × St × It \| R + O`. » | U |
| A7 | 42–43 | combining named concepts is Fm2's job | — | keep | K |
| A8 | 49–52 | « measured at HEAD `e06273d9` … » | sha and counts | « measured at HEAD `<sha>` » | U |
| A9 | 54–65 | family table | counts drifted; « Energetic » → **Thermodynamic**; examples gone or changed: Coherence `… \| _^`; Bifurcation, Agent no longer in M2; TriadicBalance `\| _=`; Transducer `F × St × It`; Entropy `\| _^`; Dissipation `F × D`; Resilience `A × St` | regenerate the table from HEAD (counts, family names, one or two examples each, formulas copied from HEAD); total 74 | U |
| A10 | 67–68 | families are a reading aid | — | keep | K |
| A11 | 74–76 | « 40 of the 82 at `e06273d9` use `\|` » | 60 of 74 | update | U |
| A12 | 78–80 | Homeostasis needs Localizability; Language `Ss × F \| K`; Agent `St × It × D \| K` | Agent is no longer in M2; Language is a parser finding (MF002: `Ss` inside `×`) | replace the examples by concepts whose formula is clean at HEAD (e.g. Observer `It × A \| O + Im \| K`, Mediator `F × It \| K`) — choice **Q** | U / Q |
| A13 | 81–84 | Coherence; Modelisation `D × F × It \| R + V + E` | unchanged | keep (Coherence written with `\| _<`) | K |
| A14 | 85–86 | « A pole. Entropy, Coherence … take their two forms through `_^` and `_$`; TriadicBalance uses the EquilibriumPole `_=` » | old tokens, EquilibriumPole retired | « **The Choice and its equilibria.** Ten concepts take their two forms through `_<` and `_>`; Balance and TriadicBalance use Ambivalence `_<>`, Stase and Invariant Neutral `_><`, Storage Oscillation `_(.)`; Transducer marks its time, `T**_<>` (constant rate). » | R |
| A15 | 100–101 | « Ten concepts carry two pole forms » | — | « two forms of the Choice » | U |
| A16 | 102–109 | combos; `Fm1m2(Physics, Coherence) = LaserCoherence` | **LaserCoherence exists only as an example in M3_GrammarFoundation**, in no M1 extension | take an example that exists in an M1 extension at HEAD — **Q** (or keep it, labelled as an example of the apex) | U / Q |
| A17 | 110–119 | three-test filter | — | keep | K |
| A18 | 129–136 | chain: Processor `St × It × F × D`; Transducer `F × St × It`; Dissipation `F × D`; Entropy `… \| _^` | formulas drifted: Processor `St × It × F × D \| T`, Transducer `St × It × F × D \| T**_<>`, Dissipation `D × F \| T \| _>`, Entropy `F × It × D \| _<` (which option is « produced »: **Q**) | copy the formulas from HEAD | U / Q |
| A19 | 138–143 | « Dissipation and Transducer do not divide one another, and Transducer … its signature divides Processor's the other way round » | now Transducer ⊂ Processor **passes** the test, and Dissipation ⊂ Process (no longer under Transducer) | rewrite: the chain is read in the definitions; Transducer refines Processor by a mark (`T**_<>`); Dissipation is a Process with the option `_>` | R |
| A20 | 149–166 | §3.6: « out of date … written before Gs »; « 32 of the 82 … 10 groups »; the gate runs « two targeted constraints » and does **not** verify the alphabet | the parser now checks every formula (alphabet, typing, marks) — findings frozen in the gate; collisions 0; Gs-3a rewrote formulas with `**` and the equilibria | rewrite §3.6 to HEAD: WS-3 review state, the parser's findings (MF001 ×2, MF002 ×3, MF007 ×8 — counts read at HEAD), the Formulas step (every M2 formula reviewed with `**`) still to do | R |
| A21 | 167–169 | « inspired by monoidal categories … not reviewed by a mathematician » | — | keep (claim less already) | K |

## B. Questions (one at a time)

1. **A3 — Homeostasis and L.** L is now *position* (Where?), convergence belongs to A. Proposed:
   « held near an attractor (A) and situated (L) relative to what it regulates ». Or another wording?
2. **A12 — examples of « Territory read through a Gs type »**: replace Language and Agent by
   Observer and Mediator (clean at HEAD)?
3. **A16 — LaserCoherence**: replace by a DomainConceptCombo that exists in an M1 extension at
   HEAD (I list candidates), or keep it as the apex's example?
4. **A18 — Entropy in the chain**: the chain says « produces Entropy … irreversibility appears ».
   Which option, `_<` or `_>`, is the one Dissipation produces?

Expected gate effect: text only (preprint), no ontology file; no reasoner run needed.
