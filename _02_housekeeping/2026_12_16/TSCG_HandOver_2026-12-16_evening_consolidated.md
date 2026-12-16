# TSCG HandOver — consolidated state (2026-12-16, evening)

**Date**: 2026-12-16 · **Author**: Echopraxium with the collaboration of Claude AI
**Kind**: HandOver (Smart Prompt §4), **consolidated**: one document is enough to resume.
It carries forward what is still open in `_02_housekeeping/2026_12_16/TSCG_HandOver_2026-12-16_consolidated.md`
(the morning HandOver, kept as history) and adds the session of 2026-12-16 afternoon / evening.
Written against HEAD `e383d51` (M2 `owl:versionInfo` 16.64.0 — Cluster patch `824a078` **verified on HEAD**).
**No ontology file changed in this session.** Every number is a *pointer to re-measure at HEAD*, not a fact.

**Replaces as entry point**: the 2026-12-16 morning HandOver (and, through it, the earlier chain).

**Working record of the session** (French, chronological, superseded items struck through):
Project doc `claude/TSCG_Gc_DryRun_2026-12-16.md` (claude.ai Project "TSCG Workshop v1"). This HandOver
gives the **current** state; read the record only for the reasoning behind a decision.

---

## 1. Load first — by name

- `head-over-memory`
- `tscg-ontology-diagnosis-pipeline`
- `tscg-m2-candidate-filter`

Then read at HEAD: `ontology/M3_GrammarFoundation.jsonld` (SpecialElements, axioms, pole forms),
`ontology/M3_OdinsWisdom.jsonld` (typeT, typeL, poles, `_=`), `ontology/M3_EagleEye.jsonld` (typeA, typeF,
typeD), `ontology/M2_GenericConcepts.jsonld`, `ontology/toolchain/check-M2/M2_MonoidalFormula_Schema_shacl.ttl`,
`ontology/toolchain/grammars/Fm2_notation.ebnf`.

**First action**: none pending on HEAD. This HandOver arrives as a patch (one mbox, `git am -3`).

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
- **Changelog retention** (`checks/doc.py`, D5): 7 entries in an M3 file, 3 elsewhere.
- **Readings settled earlier** (unchanged): Ss = la Symbolique; Im = Interopérabilité; agency is a role;
  no multiple inheritance — use ConceptContracts; hierarchy is semantic, the formal check is
  **non-collision** of normalized formulas; an Fm2 may take an M1 combo as argument; M1 combo nodes keep
  only `m1:structuralGrammarFormula`; `m2:isStereopsic` is derived from the formula; Alignment =
  `A × It × D | V + O | L | T` ⊑ m2:Process; Constraint ↔ Threshold `m2:dualCounterpart`; facet vs
  ConceptContract; Cluster = `A × It | R + V | K | Ss` (16.64.0); a class is not a cluster.
- **M0**: all instances will be remodelled (canonical format); until then only IRIs are repointed.
- No score may be self-evaluated; a page keeps no copy of a GenericConcept formula; a polar pair is
  shown as an array `[f1, f2]`.
- **Prototype mode** (Michel, 2026-12-16): exploration moves fast; decisions below are *design
  decisions*, not yet written in M3. Nothing enters the ontology without a lot and the gate.

---

## 3. Done in this session

1. Verified at HEAD: M2 16.64.0 (Cluster) is on `main` (`824a078`); HEAD = `e383d51`.
2. **Gc dry run** (§4.1 of the morning HandOver) on FeedbackLoop, Alignment, Workflow, Processor, with the
   guard "encode only what the comment already asserts; count the explanatory sentences made redundant".
   Result: 3 of 4 gain something inexpressible without Gc (Processor: input → output; Alignment: loop
   closure — its comment says the grammar "has no cyclic operator"; FeedbackLoop: the loop itself);
   Workflow gains nothing (its comment says "structured network", a DAG, not a chain).
3. **Audits over the whole M2** (74 formulas; T 18, D 32, F 29, A 25, L 17, St 45): what reading of each
   atom each comment asserts. Main finding (Michel): the atoms have **"trop de jeu"** — one formula, many
   readings supplied by the prose (T: 8 readings; A: ≥ 6; D: ≥ 4; poles: 4; L: 2, the M3 definition of L
   being the *minority* reading). Proof at HEAD: Alignment and Threshold "share A × It × D | L but are
   read in different contexts". The non-collision check is syntactic and cannot see it. This is the
   **inverse of Ontological Overfitting** (few atoms, each stretched by prose): while it lasts, a
   generality test (TRIZ) would always pass and prove nothing.
4. The design work of §4 below, which removes most of that slack by moving readings from prose to syntax.
5. This HandOver.

---

## 4. Decisions settled today (Michel, 2026-12-16)

### 4.1 Poles and `_=`
- `_^` / `_$` are **an arbitrary pair** (0/1, true/false, first/last, min/max, +/−). Official mnemonic:
  **first / last** (`^` / `$` = regex anchors). The reading is fixed by **syntactic position** or by a
  **structured field** (the two declared labels of a polar concept), never by prose.
- Four readings are instances of the pair, not rival definitions; the 4th is **a passage and its return**
  (Coding encode/decode, Fusion/Fission, Composition/Decomposition).
- **`_=` has one common reading for every use: "equilibrium — neither one nor the other".**
- **Irreversibility** is carried by the **lone pole `_$`** (Dissipation `D × F | T | _$`: formula
  unchanged, its T becomes "When?" again).
- The M3 text of the poles is to be rewritten as "arbitrary pair, reading fixed by position" (M3 lot).
  OWL names `FirstPole` / `LastPole` proposed instead of `PositivePole` / `NegativePole` — **to confirm**.

### 4.2 The exponent `**` (Gs)
- `|` is the operator (**internal law**, M × M → M); `**` is a **law of external composition**
  (an atom × a Gs constant → a *marked token*), like scalar multiplication K × V → V or the power aⁿ in
  any monoid. It is **a mark, not a fusion**: never read `a**p` as `(a | p)` (otherwise `F**_{}` = F by
  the neutral law and `F**_*` = `_*` by the absorbent law). One internal operator per grammar still holds.
- **Values**: Gs constants `{_^, _$, _=, _{}, _*}`, admitted atom by atom.
- **Formation rule** (to write in the M3 lot): `**` applies to **atoms only**, **no stacking**
  (`A**_$**_$` ill-formed); precedence `**` > `×` > `+` > `|` (> `->`); a marked token is one factor,
  distinct from the bare atom, in normalization. Each (atom, value) pair has an **explicit table entry**,
  including the reading of the bare atom. The monoids stay free (marks are names, no equation is added).
- A default reading equal to a pole is **written bare** (`A**_^` is written `A`, as +5 is written 5):
  canonical-form rule (parser accepts, normalizer rewrites, a check may warn).
- Signable atoms (Michel: "je crois que c'est tout"):

| Atom | bare | `_^` | `_$` | `_=` | other values |
|---|---|---|---|---|---|
| A | attractive (stable) | written A | repulsive (unstable) | indifferent ("sur la courbe d'indifférence") | — |
| D | motion | forward / up | backward / down | neither (on the spot, oscillation) | — |
| T | when | the motion **intensifies** (|v| grows, whatever its orientation) | slows down | constant rate | — |
| L | **position** (of an object, a target, a destination; also a rank) | inside | outside | on the boundary | — |
| St | structure | global / external (black box) | internal (components, white box) | *(no value yet)* | — |
| F | flow | outgoing | incoming | through-flow (in = out, non-empty) | `_{}` zero flow (a path exists, nothing passes: jam, clot, choking) ; `_*` leak / diffusion (not confined) |

  Absence of the atom also means something: no D = immobile; no F = no exchange.
  Mechanical triplet stable / unstable / indifferent = `A` / `A**_$` / `A**_=`.
  Motion profiles: `D**_^ | T**_^` accelerating progress, `D**_^ | T**_$` slowing progress (logistic after
  inflection), `D**_$ | T**_^` accelerating decline (crash), `D**_= | T**_$` damped oscillation;
  sigmoid = `D**_^ | T**_^`, inflection `D**_^ | T**_=`, then `D**_^ | T**_$`.
  St examples (Michel): physiology, cell biology, electronics / ICs (package and pinout vs internal
  circuit), car mechanics (functional units), robotics (body vs sensors / actuators);
  Imbrication `St × St` → `St**_^ × St**_$` (container × contained).
  L: System (inside) vs Environment (`L**_$`); L tells *where* a target is, A that it *attracts*.

### 4.3 Counting the alphabet
- Count **neither operators nor derived types** (`_=`, marked tokens, `<->`), nor `_!`, `_?`.
- **20 symbols** without Gc: 16 generators + `_1` (neutral of ×), `_0` (neutral of +), `_{}` (neutral of
  |), `_*` (pseudo-absorbent of |); **22 with Gc** (`_%`, `_@`).
- **A neutral is specific to its monoid** (`_1` is neutral for × only; `A | _1` ≠ A). Hence `_{}` and `_*`
  are **primitive constants**: HEAD's "Defined as EmptyTerritory | EmptyMap" (`_1 | _0`) and "union of the
  16 primitives" are *readings*, not derivations (`x | (_1 | _0) = x` would need `_1`, `_0` neutral for
  `|`; `_* | a = _*` from a union would need `|` idempotent). To rewrite in the M3 lot.
- **"Base16" stays the name of the TriskeleToolchain encoding** (each generator = one 4-bit nibble,
  A = 0 … L = F; `isa.rs` `format_base16`, assembler, disassembler, TVM format). In the ontology, M3
  counts 20 symbols. Measured at HEAD: "Base16" = 225 occurrences in 33 files (~12 in TriskeleToolchain,
  not to touch).

### 4.4 Gc (Causality / Odin's Sacrifice) — state of the prototype
- **One arrow `->`** = causality ("a produces / acts on b"), associative, **non-commutative**; its terms
  are whole formulas of Gt, Gm, Gs. **No labelled arrows** (`-T->`, `-F->`: "overfitting by labels",
  Michel).
- **Axiom** (first law between two operators): **the cause is not after the effect** — `a -> b` implies
  "b is not before a" (not "strictly": Transducer converts instantaneously). **Order is derived** from it.
- Constants `_%` (neutral, direct wire) and `_@` (absorbent, sink); formation rule `_!` (nothing follows);
  `_?` a syntactic variable.
- **Ports dropped**: input / output is carried by `F**_$` / `F**_^` (M3 typeF already says "input F drives
  D, D produces output F"). Processor = `St × It × F**_$ × F**_^ × D | T` without Gc.
- What remains Gc's own: **loops** (Alignment, FeedbackLoop) and **causal chains** (fight / flight =
  `threat -> organism` vs `organism -> threat`; M1 chain Dissipation → Entropy → Inertia → AbsorbingState,
  already written with arrows in Entropy's comment).
- **Sign of a loop is independent of A's polarity** (thermostat: negative loop + attractive A; bistable
  switch: positive loop creating two attractors; Larsen: positive loop, unstable silence; R. Thomas:
  positive circuit ⇒ multistationarity, negative ⇒ homeostasis / oscillation).
- The Territory ↔ Map loop: Gc makes it expressible; whether it belongs in the model is still the
  separate decision of 2026-11-18 (not reopened).

---

## 5. Open — resume here

1. **Confirmations pending** (one by one):
   a. **Cycle rule** (proposed): a chain that starts and ends with the same term is a cycle (`a -> b -> a`;
      smallest loop `x -> x` = Odin's "myself to myself"; FeedbackLoop = `(D × F | T) -> (D × F | T)`).
      Settles open point (a) of the morning HandOver without a new symbol.
   b. Bare F = flow with unspecified direction (proposed) vs outgoing by default (Michel's first idea).
   c. `FirstPole` / `LastPole`; the name of the 20-symbol alphabet; does the "no 17th generator" limit
      stay hard in M3 now that its reason (the nibble) belongs to Triskele?
   d. Link signs (reinforce / inhibit): proposed **not now** — sign whole loops only; `->**` is a category
      error (`**` marks atoms, not operators). How to sign a loop (`(loop) | _$` applies `|` to a Gc
      formula — first mixing of two grammars) is open (points b / c of the morning HandOver).
   e. Does "making possible" (a prerequisite: recipes, Workflow DAG) count as a cause for `->`?
   f. Threshold: one concept or two (tipping point = `A**_$`; inflection = `D**_^ | T**_=`, no fixed point).
   g. `St**_=` (no value yet); T** necessity is weak in M2 (Threshold only).
2. **Per-value text check** before any M2 use: ≥ 3 M2 texts per (atom, value) (governance rule, precedent
   `_=`). Done: A (Tropism, Alignment/Larsen, Convergence), St (Imbrication, Composition, Modularity,
   Interface). To recount: D (orientation: Amplification, Entropy, Threshold), F (Processor, Transducer,
   Resource, Channel; `_{}`, `_*`), L (System, Homeostasis, Component; Environment implicit), T.
3. **M3 lot "Gs"** (independent of Gc; Scenario 2, full pipeline): `**` (external law, marks table per atom
   with bare readings, formation rule, values); pole texts → arbitrary pair, first / last, 4 readings by
   position; `_=` common reading; **commutativity of `|`** and the **`_*` law** added to
   `m3:grammar_foundation:axioms`; `_{}` / `_*` "Defined as" → readings; **typeL** rewritten (position;
   inside / outside / boundary; drop "converging" — its sign moves to `A**`); **typeT** text (When? +
   intensity); the 20-symbol count; "Base16" reworded outside TriskeleToolchain.
   **Tooling gap measured**: no parser for M2 monoidal formulas at HEAD (`Fm2_notation.ebnf` covers M1
   combos only; M2 formulas are checked only by regex patterns in
   `check-M2/M2_MonoidalFormula_Schema_shacl.ttl`). The lot is limited to M3 declarations + SHACL patterns;
   **an M2 formula parser** (also needed for the collision check and the blind test) is the next tooling
   worksite.
4. **M2 lot using `**`** (after item 2): Imbrication `St**_^ × St**_$`; Tropism `[A, A**_$]`; Environment
   `L**_$`; Processor / Transducer `F**_$ × F**_^`; Threshold `A**_$`; Alignment / Event / Threshold lose
   L-as-converging; FeedbackLoop rewritten (loop + polar pair on the loop, A optional).
5. **Second Gc dry run** with the minimal Gc (loops + causal chains), re-count redundant sentences and
   collisions; then a **blind test** (recover / distinguish concepts from formulas alone).
6. **TRIZ stress test** (morning item 1b, unchanged protocol: M3 frozen, two universes not mixed) — only
   after the slack is reduced; then VSM and BMC.
7. Carried from the morning HandOver, unchanged: FeedbackLoop review (item 2: concept-name formula,
   `k·(…)` expressions, inverted `p=1/p=0` labels, stale copies); Polarity (item 3: absent concepts cited,
   7 M0 files); scale models (item 4: Thermostat with ScaleModelRole, facet ScaleModelModularity);
   Michel's reading of Claude-drafted texts (item 5, incl. Cluster's semanticSignature and Boundable
   sentence); agent-as-nature texts (item 6); other M2 review axes (item 7); WS-1 items (item 8);
   logistic-curve poclet (item 9 — now with a full notation: §4.2); outside the review (item 10: preprint
   v7 D5 lot 4 and Step 5, SC-9, CognitiveBiases Step 3, PietStep).

---

## 6. Debts (logged, not fixed)

**New this session**
- M3 pole texts over-commit: `positivePolePrimitive` "onset/amplifying", `negativePolePrimitive`
  "terminus/attenuating", `_=` "Territory excess / deficit", OWL names Positive / Negative.
- `m3:odins_wisdom.typeL` still reads L as converging (3 M2 formulas use that reading, 13 use "located").
- M3 / M2 gap on T: M3 = Territory / Map temporal correspondence; M2 uses ordinary duration / instant.
- Gradient `F × T` / `It × T`: a Gs primitive inside a Gt product (same family as F9).
- Transducer: comment "a-temporal" but T in its formula (inherited from Processor).
- Dissipation: `rdfs:subClassOf m2:Process` and "a Process, not a Transducer", while Processor says
  `Processor ⊃ Transducer ⊃ Dissipation` and Transducer "degrading Transducer"; "T = irreversibility" vs
  its own Feynman note (irreversibility comes from Entropy).
- Three comments attribute "morphism" to F (Processor, Transducer, Dissipation); F also appears in
  Channel, Signal, Resource, Network, which are not morphisms.
- Tropism `hasPolarity dual` with a single formula; Homeostasis's L has no justification; Regulation =
  Homeostasis without L, feedback only through an attribute.
- Pole-label fields are heterogeneous (`dualAspects`, `polarityDescription`, `poleMapping`); Pattern uses
  its poles for Territory / Map.
- Remaining slack of A: Composition (A = emergent property), Environment (A = selection pressure),
  Trade-off, Polarity to re-read.

**Carried from the morning HandOver** (unchanged; see its §5): `m2:hasFamily` string values; Ontological
family comment "S → F patterns"; copies of Cluster's old formula (Appendix C generator, old Smart Prompts,
`src/Metaconcepts_List.py`, migration README, Network_Decomposition_Report); Boundable "Persistence" for
Cluster; toolchain (10 AXIS-2 on World2DProjection, `test_bare_S_in_formula_is_one_result`, rdflib
`GROUP_CONCAT`, ideas: gate checks for isStereopsic and for collisions); M3 (`|` commutativity missing
from the axioms, `_*` law missing — now in the "Gs" lot; Ss written "Sign?"); M2 (F9, Trajectory without
T, Dissipation lone pole, contracts without implementer, stale `m2:progress`, Layer eagleView, Step
sphinxView, `m2:mobilizes` undeclared, `m2:distinctFrom` phantom predicates); M1 (undeclared
`m1:structuralGrammarFormula`, bare keys, old-notation copies, SC-6b, template README, `layout`);
worksite WS-13 L1 / L4; M0 inputs for the remodelling; proposed extensions M1_Philosophy,
M1_PoliticalScience.

---

## 7. Resume prompt (suggested)

> Lis le HandOver consolidé `_02_housekeeping/2026_12_16/TSCG_HandOver_2026-12-16_evening_consolidated.md`
> (HEAD ou Project). Reprends les confirmations en attente de §5.1, une par une, en commençant par la
> règle du cycle (a). Puis recompte, valeur par valeur, les textes M2 qui justifient `**` pour D, F, L et
> T (§5.2), avant de préparer l'inventaire du lot M3 « Gs » (§5.3).
