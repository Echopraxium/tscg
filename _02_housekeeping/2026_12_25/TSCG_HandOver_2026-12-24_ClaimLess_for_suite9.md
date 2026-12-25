# TSCG — HandOver 2026-12-24 → « preprint 7 - suite 9 - Lot Gs-3a notation TSCG »

From: conversation « M3 axiomatics » (2026-12-23/24). Pointers and session state only: re-read HEAD.
Details: `claude/TSCG_Research_M3_Axiomatics_2026-12-20.md` §13–§14 (Project doc).

## 1. Load first — by name
`head-over-memory`, `tscg-ontology-diagnosis-pipeline`

## 2. State (checked 2026-12-25 01:06)
- **Gs-3a and Gs-3b are pushed**: `main` = `gs3-notation` = tag `preprint-v7-base` = `91a7368`;
  `M3_GrammarFoundation` 2.28.0. Gate re-run on that commit: PASS (`--no-reasoner`).
- No ontology file was changed by this conversation.

## 3. Decided by Michel
- `_=` is retired. `_<>` is derived (`_< | _>`), not a primitive. This agrees with Gs-3a as delivered.
- The limited domain of `_<>` bears on its use after `**` (St excluded); after `|` it is an abbreviation
  (Balance, TriadicBalance). Asked explicitly, answered « Oui effectivement plus de _= » → reconfirm if it matters.
- Motto: « prétendre moins et fournir plus », without throwing the baby out with the bathwater (formalism, linguistic
  structuring and constructivism stay).
- Base text: « M2 formulas are expressions built from M3 primitives. They prove nothing about reality: they make the
  analysis of a concept explicit, in a form whose syntax can be checked and whose meaning can be debated. »
- Links between layers: M3→M2 compose, M2→M1 specialise, M1→M0 illustrate. Instances (e.g. poclets) are
  illustrations, not proofs.
- The OMG / UML parallel is worth mentioning, with its limits (semantics and field of application very different).

## 4. Checked in Gs-3a (2026-12-25): OK at `91a7368`
`_=` retired, `_<>` derived, marks table 42 pairs (24 readings, 18 invalid). Σ without derived elements = 22: Gt 6 (A, St, D, F, It, `_1`), Gm 6 (R, E, V, O, Im, `_0`),
Gs 10 (T, K, Ss, L, `_<`, `_>`, `_><`, `_(.)`, `_{}`, `_*`). M3 says the same.

## 5. Next lots (Gs-3a / Gs-3b done)
**A. « Claim less »** — text only, no axiom. Line-by-line inventory **not done**. Passages found at `e5efeff`
(line numbers to re-measure at `91a7368`):
- README l. 62, 103, 122, 332 and M2 l. 353: « Lambek calculus » → « inspired by »; README: add base text and OMG limits.
- GrammarFoundation l. 251: Choice = negation via Curry-Howard (wrong: arbitrary pair); l. 406–410: « Proof Terms »,
  « Instances that prove », « Poclet = proof term »; `formalism` / `mathematical_foundation` keys of the M3 files.
- GenesisGrammar description and preprint v7 §2: « the level that every other layer instantiates » contradicts the
  three verbs. Preprint v7 §2, §4, App. D, App. G item 2: « proof term », « formulas as theorems » (article worksite).

**B. M3 axioms made precise** — axiom change, own lot, full pipeline:
- `stereopsis_neutral` for x ∈ Gs only (decided 2026-12-20, not at HEAD);
- proposals, not decided: declare the equational inference rules; state that `_><` and `_(.)` carry no law; state
  « `A**_<` is written `A` » as a rewriting rule; Gs with `_*` = free commutative monoid with adjoined zero; short note
  proving consistency (typed multisets) and decidability (normal form).

## 6. Open question for Michel
Qualifier: « semi-formal language for concept description » (Claude's proposal) or « proto-axiomatic »?

## 7. Order proposed
Stop point decided by Michel (2026-12-25 00:13, Gs-3a inventory): notation done → back to preprint v7. Hence proposed:
A together with the preprint rewrite (§2 first) → B, Formulas step, Gs-3c and Gc later, « work in progress » in §7.
