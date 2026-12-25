# TSCG — M3 lot « Gs » — inventory (2026-12-16, late evening)

**Author**: Echopraxium with the collaboration of Claude AI
**Against HEAD** `ee93fdc` (main). Versions read at HEAD: M3_GrammarFoundation 2.25.0, M3_EagleEye 2.25.0,
M3_OdinsWisdom 1.17.0, M3_GenesisGrammar 4.24.0, M3_SphinxEye 3.19.0, M2_GenericConcepts 16.64.0, M0_Common 1.11.0.
Every M3 file holds 7 changelog entries (D5 retention: 7) → each bump drops the oldest.
**Status**: inventory only. No ontology file changed. Scenario 2 (full pipeline). Every number below is a
pointer to re-measure at HEAD before the patch.

---

## 0. Decisions settled this session (Michel, 2026-12-16 evening, after the evening HandOver)

| Item | Decision |
|---|---|
| §5.1 b | **Bare F = flow, direction unspecified.** Directions are always marked: `F**_^` outgoing, `F**_$` incoming, `F**_=` through-flow. (At HEAD no M2 text gives bare F a direction; 4 of 5 other signable atoms have an unspecified bare reading.) |
| §5.1 c1 | OWL names **`FirstPole` / `LastPole`** replace `PositivePole` / `NegativePole`. |
| §5.1 c2 | The 20-symbol alphabet is the **TSCG alphabet, Σ = 𝕋₀ ∪ 𝕂** (𝕋₀ = the 16 generators, unchanged; 𝕂 = the constants `_1`, `_0`, `_{}`, `_*`). No number in the name; cardinality is a separate field (20; 22 with Gc). « Base16 » = TriskeleToolchain encoding only. |
| §5.1 c3 | The « no 17th generator » limit becomes a **governed limit**: 𝕋₀ is extended only if a candidate passes the anti-overfitting filter **and** ≥ 3 M0 poclets show the insufficiency of what exists. The nibble reason moves to TriskeleToolchain; the « HARD LIMIT » of `docs/CoreHypotheses/OntologicalOverfitting.md` is corrected. |
| §5.1 g1 | **`St**_=` has no entry** (no settled reading; 0 M2 text). « Grey box » noted as a candidate; « interface » rejected (collides with `L**_=`, boundary). |
| §5.1 g2 | **Full `T**` table enters the lot**: bare = when; `T**_^` the motion intensifies (\|v\| grows, whatever its orientation); `T**_$` slows down; `T**_=` constant rate. D × T table 3 × 3 (see §4.2 of the evening HandOver). **Scope rule**: in `St × D × F \| T**_^` the mark qualifies the whole term left of `\|`, not D alone. |
| Rule (clarified) | A table entry needs a **settled reading** (Michel). The « ≥ 3 M2 texts » threshold gates **M2 use**, not the M3 declaration. |
| §5.2 counting rule | A « M2 text » = a **comment or an attribute** (`possibleValues`, examples) of a concept **whose formula contains the atom**. Tokens are written `X**_v` (`D**_^`, not « D `_^` »). |

### §5.2 recount at HEAD (read one by one; keyword noise discarded)

C = comment, A = attribute; « off-formula » = reads the value but the atom is not in its formula (does not count).

| Token | C | A | off-formula | ≥ 3 (C + A) |
|---|---|---|---|---|
| `D**_^` | Amplification, Threshold | Trajectory, Process (weak) | — | ✔ 3–4 |
| `D**_$` | Amplification | Coding (« S × D applied in reverse »), Convergence, Trajectory | — | ✔ 4 |
| `D**_=` | Alignment (« carried by D and T ») | Trajectory, Convergence, TriadicBalance | — | ✔ 4 |
| `F**_^` | Processor, Signal, Resource | Amplification | — | ✔ |
| `F**_$` | Resource, Signal, Resilience | Amplification, Balance, Behavior | — | ✔ |
| `F**_=` | Resource, Network, Channel, Signal | Balance (« input = output ») | — | ✔ |
| `F**_{}` | — | — | — | ✗ 0 |
| `F**_*` | Convergence (« dispersing ») | Signal (« leakage »); Gradient excluded | — | ✗ 2 |
| `L**_^` | System, Component, Homeostasis (L unjustified) | — | — | ✔ borderline 3 |
| `L**_$` | System, Homeostasis | Environment (by its name) | — | ✔ borderline 3 |
| `L**_=` | System | — | — | ✗ 1 |
| `T**_^` | — | — | Threshold (C), Regulation, Convergence | ✗ 0 |
| `T**_$` | — | — | Threshold (C), Regulation, Trajectory, Convergence, TriadicBalance | ✗ 0 |
| `T**_=` | — | — | Trajectory | ✗ 0 |

Already done (evening HandOver): A, St. Gradient excluded everywhere (its F and T are debt; its « rate » is a slope in x).

**M2 use admitted** (for the later M2 lot): D (3 values), F (`_^`, `_$`, `_=`), L (`_^`, `_$`, borderline).
**Declared in M3, M2 use waiting**: `F**_{}`, `F**_*`, `L**_=`, all `T**`.
For T, necessity means **adding T to formulas that read a regime** (Threshold first), not marking an existing T:
no concept whose formula contains T reads a regime at HEAD.

### New debts found by the recount
- **Boundary read on Im, not on L**: Layer (« an interface with adjacent layers (Im) »), Component → Interface
  (« the place of contact »). Only System attaches the boundary to L.
- **`_=` read as « both »**, against the common reading « neither one nor the other » (4.1): Storage
  (« _= = _^ | _$, charge and discharge held by the same device »), TriadicBalance (« _= = _^ | _$ »).
- `three_alphabets.territory` still writes `𝕋₀(×) = {A, S, F, I, D}` (old notation).

---

## 1. Inventory — M3 files

### M3_GrammarFoundation.jsonld (2.25.0 → 2.26.0)
- **GF-1 Axioms** (`monoidalProduct` → `m3:grammar_foundation:axioms`): add `stereopsis_commutativity`
  (`a | b = b | a`) — the field `associativity` already says « All three are associative and commutative »;
  add the `_*` law (`x | _* = _*`).
- **GF-2 `no_metric` axiom**: « no norm, no inner product, **no scalar multiplication** » — collides in wording
  with `**` described as « a law of external composition, like scalar multiplication ». To reword (open Q2).
- **GF-3 Declare `**`**: **law of external composition** (Michel, 2026-12-16 23:39), **domain restricted to the six
  signable types A, D, St, F, T, L** (Michel, 23:41) × Gs constant → marked token; a mark, not a fusion (`a**p` ≠
  `(a | p)`); formation rule (only these six types, no stacking, a marked token is one factor distinct from the bare
  atom); precedence string `× > + > |` → `** > × > + > |` (`->` later, Gc lot); canonical form (a default equal
  to a pole is written bare: `A**_^` → `A`); monoids stay free (no equation added).
- **GF-4 SpecialElements**: `_{}` « Defined as EmptyTerritory | EmptyMap » and `_*` « Defined as 𝕋₀(×) ∪ 𝕋₀(+)
  ∪ 𝕋₀(|) = 𝕋₀ (16 primitives — Base16) » → **readings**, primitive constants; declare 𝕂.
- **GF-5 TypeSystem T0**: « 𝕋₀ = 16 primitives (Base16) » → 𝕋₀ (16 generators) + Σ = 𝕋₀ ∪ 𝕂 (cardinality 20);
  the governed-extension rule (c3).
- **GF-6 `three_alphabets`**: territory `{A, S, F, I, D}` → `{A, St, F, It, D}`; L question « Converging? » →
  new question (open Q3); `asymmetry_note` (« convergence discrimination (L) ») rewritten; `primitives_note`
  PositivePole / NegativePole → FirstPole / LastPole.
- **GF-7 `positivePolePrimitive` / `negativePolePrimitive`**: « onset/amplifying », « terminus/attenuating » →
  arbitrary pair, first / last (regex anchors), reading fixed by position or by the declared labels; 4 readings.
- **GF-8 Base16**: 3 lines (≈ 4 occurrences) reworded.
- **GF-9 Changelog**: new entry, drop the oldest (7 kept).

### M3_OdinsWisdom.jsonld (1.17.0 → 1.18.0)
- **OW-1 Rename** `m3:odins_wisdom.PositivePole` → `.FirstPole`, `.NegativePole` → `.LastPole`: IRIs, `m3:pairWith`
  (×2), primitives list, `primitives_symbols_note`, labels; definitions « onset/amplifying/constructive »,
  « terminus/attenuating/destructive » → arbitrary pair + 4 readings by position (incl. a passage and its return).
- **OW-2 `_=` (EquilibriumPole)**: « fusion of PositivePole and NegativePole … their stereopsic fusion » →
  common reading « equilibrium — neither one nor the other »; `triadicPattern` texts re-read;
  `m3:openQuestion` « Base16→Base17 » → pointer to the governed rule.
- **OW-3 typeL**: definition (convergence direction, ordinal, Wiener / Ashby) → **position** (of an object, a
  target, a destination; also a rank); marks `_^` inside, `_$` outside, `_=` on the boundary; drop « converging »
  (its sign moves to `A**`); transcendental question (Q3).
- **OW-4 typeT**: « When? » + marks (`_^` \|v\| grows, `_$` slows, `_=` constant rate) + scope rule.
  Partly answers the M3 / M2 T gap debt.
- **OW-5 DerivedGsElement / description**: « do not extend Base16 », « Base16 Gs alphabet: 6 primitives » →
  𝕋₀(|) / Σ wording (6 lines).
- **OW-6 Changelog**: drop the oldest.

### M3_EagleEye.jsonld (2.25.0 → 2.26.0)
- **EE-1 typeA**: bare attractive (stable), `_^` written bare, `_$` repulsive (unstable), `_=` indifferent.
- **EE-2 typeS (St)**: bare structure, `_^` global / external (black box), `_$` internal (white box); **no `_=`**.
- **EE-3 typeF**: bare = direction unspecified (b); `_^` outgoing, `_$` incoming, `_=` through-flow, `_{}` zero
  flow, `_*` leak / diffusion. Processor sentence « input F drives D, D produces output F » → `F**_$` / `F**_^`.
- **EE-4 typeD**: bare motion, `_^` forward / up, `_$` backward / down, `_=` neither (on the spot, oscillation).
- **EE-5 Changelog**: drop the oldest.

### M3_GenesisGrammar.jsonld (4.24.0 → 4.25.0)
- **GG-1** « Base16 extension » and the independence check « Base16: 5 ASFID + 5 REVOI + 6 TKSL+poles » → 𝕋₀.
- **GG-2 Changelog**.

### M3_SphinxEye.jsonld — no change (no signable Gm atom).

### READMEs
- `M3_GrammarFoundation_README.md` (Base16 4 lines, Converging 2), `M3_OdinsWisdom_README.md` (Base16 11, Converging 2).

---

## 2. Outside M3 (repointing, Cluster precedent)
- **M2_GenericConcepts.jsonld**: `m2:positivePole` / `m2:negativePole` → `m2:owlIdentifier` repointed (2);
  TriadicBalance open question « Base16→Base17 » → pointer. Version bump and retention (3): Michel decides.
- **M2_GenericConcepts_README.md**: Base16 8 lines, Converging 1.
- **M0_Common.jsonld**: 1 comment repointed (Positive/Negative → First/Last).
- **M0_TriskeleToolchain.jsonld**: receives the nibble reason (c3) — more than a repointing (open Q4).
- **docs/CoreHypotheses/OntologicalOverfitting.md**: « HARD LIMIT — immutable generators » → governed limit.
- History (HandOvers, old Smart Prompts, preprint v6, skill `tscg-rust-vm`): untouched.

## 3. Toolchain
- **SHACL** `check-M2/M2_MonoidalFormula_Schema_shacl.ttl`: no token whitelist at HEAD (only bare S/I and
  retired TeX) → `**` is neither rejected nor checked. Optional guards (no stacking; `**` on an atom only) would
  fire 0 today; each needs a test (a blind shape fails the gate). Open Q5.
- **Tokenizers** (check_M1, tensor_check, check_m0_instances, modernize_m0): untouched by this lot; audit before
  the M2 lot (M2 formula parser worksite).
- **Code**: no `.py` / `.ttl` / `.rs` / `.js` cites the pole names → rename does not touch the gate.
- **Gate**: `git am -3` → `run_all_layers.py --reasoner`. Any new key (e.g. a field holding the marks table) must
  be declared, otherwise G8 / D1 move. Every moving counter shown with its reason before `--update-golden`.

## 4. Open questions before the patch (one by one)
- **Q1** ✔ settled (Michel, 2026-12-16 23:38): **one central table in M3_GrammarFoundation**, next to the `**`
  declaration (one place for the parser to read, one new field to declare for the gate). Name of the field: to
  propose with the patch. Consequence: EE-1…EE-4, OW-3 and OW-4 keep only a pointer to the table (the type
  comments no longer list readings); the table holds A, St, F, D, T, L with their bare readings.
- **Q2** ✔ settled (Michel, 2026-12-16 23:42). Texts for the patch:
  - `**`: « law of external composition: {A, D, St, F, T, L} × Ω → marked tokens, with Ω = the Gs constants
    {`_^`, `_$`, `_=`, `_{}`, `_*`}; written `a**ω`. Defined only on these six types, no stacking; admitted pairs
    (a, ω) are those of the marks table. No equation links it to ×, + or |: a marked token is a new factor,
    distinct from the bare type (a mark, not a fusion: `a**ω` ≠ `a | ω`). »
  - `no_metric`: « no norm, no inner product, no vector-space structure (no field of scalars acting by scalar
    multiplication). The only external law is ** (see marking), which carries no axiom. »
  - Two distinct ill-formedness cases for a future check: type outside the domain (`It**_^`); pair without a
    table entry (`St**_=`).
- **Q3** ✔ settled (Michel, 2026-12-16 23:50): L's transcendental question « Converging? » → **« Where? »**.
  Sites: GrammarFoundation l.122 (`three_alphabets`), OdinsWisdom l.64 and l.301 (`typeL`), READMEs
  (GF README l.107; OW README l.53, 221; M2 README l.297; changelog lines untouched). The five convergence
  examples of `typeL` (l.316–321) belong to A / loops, not to L.
- **Q3b** (raised by Michel, 23:50): **Ss = Symbol, never Sign.** HEAD still writes `"Ss": "Sign?"` —
  GrammarFoundation l.121, OdinsWisdom l.63 and l.264 (`m3:transcendentalQuestion`), READMEs (GF l.106,
  OW l.52, 189; M2 l.296; « Semiotic bridge signifier↔signified » in the same rows). ✔ settled (Michel, 23:51):
  in this lot, Ss's question **« Represents? »**.
- **Q4** ✔ settled (Michel, 2026-12-16 23:52): the lot **includes** the repointings of M2_GenericConcepts
  (16.64.0 → 16.64.1: 2 `m2:owlIdentifier`, TriadicBalance open question → governed rule), M0_Common
  (1.11.0 → 1.11.1: 1 comment) and `docs/CoreHypotheses/OntologicalOverfitting.md` (HARD LIMIT → governed
  limit). The **M0_TriskeleToolchain sentence (nibble reason) is deferred** → debt for the Triskele remodelling
  (M0 rule: only IRIs repointed until then).
- **Q5** ✔ settled (Michel, 2026-12-17 00:28): **in this lot, one SHACL guard — type outside the domain**
  (`**` after anything but A, D, St, F, T, L, e.g. `It**_^`), regex on the six types (no copy of the table),
  **with its test** (inject a faulty formula, expect one result). The table check (pair without entry, e.g.
  `St**_=`; stacking; `**` after a parenthesis) waits for the M2 formula parser, which reads the central table.

**All open questions settled → next step: the patch** (one mbox, `git am -3`, author Echopraxium, no Claude
trailer; gate run by Michel: `run_all_layers.py --reasoner`, moving counters shown with their reason).

## 6. Corrective lot « Gs-2 » (opened 2026-12-18)

Michel, 2026-12-18 00:16–00:18: **`_=` = « one and the other »** (= `_^ | _$`, its M3 definition), not « neither »;
**`_<>` = « neither one nor the other »**, a new **primitive constant of 𝕂** (Σ = 21; 23 with Gc), added to Ω.
HEAD (`1deb6e9` lot, now under `9ac19aa`) writes the opposite reading of `_=` in: EquilibriumPole (comment,
semantics, analogyInGs, triadicPattern), grammar_properties.derived_elements, the marks table and its notes
(`_=` entries), the ExternalCompositionLaw definition (Ω), TypeSystem notes (Σ = 20, 𝕂), SpecialElements
(4 constants), READMEs (GF, OW). The marks table grows to 6 × 6 = 36 pairs: each `_=` entry re-sorted
(« both » vs « neither ») and a `_<>` column added — decided one by one. Removed from debt: Storage and
TriadicBalance (`_=` read « both » is now right).

**Marks table, `_=` / `_<>` columns — decided (Michel, 2026-12-18 00:20–00:35):**

| Type | `_=` (one and the other) | `_<>` (neither one nor the other) |
|---|---|---|
| A | saddle — attractive along one direction, repulsive along another | indifferent (on the indifference curve) |
| D | oscillation — forward and backward in alternation | on the spot — motion without progression (rotation, spinning) |
| St | invalid (composes as `St**_^ × St**_$`) | invalid |
| F | through-flow (in = out, non-empty) — unchanged | held — the content is there but neither enters nor leaves (battery at rest, mute, standby); distinct from `F**_{}` empty / blocked |
| T | pulsed — the motion intensifies and slows in turn (stop-and-go, bursts) | constant rate (neither acceleration nor slowing down) |
| L | on the boundary (inside and outside at once — topological boundary) | invalid |

`F**_<>` wording widened (Michel's examples, 2026-12-18 00:31): « held / latent — the content is there and ready but
neither enters nor leaves (charged capacitor left unconnected, gag, jack-in-the-box, dormant virus, sleeper agent) ».

**OWL names (Michel, 2026-12-18 00:35–00:38):** `_<>` → **`m3:odins_wisdom.Indifference`**; `_=` →
**`m3:odins_wisdom.Ambivalence`** (replaces `EquilibriumPole`). The pair Indifference / Ambivalence: neither / both.
Michel's reason: the word « Pole » was what he disliked in the metaphorical vocabulary.
**« pole » → « Choice » in the Gs (Odin's Wisdom) vocabulary** (Michel, 00:40–00:41): class
`m3:odins_wisdom.Choice` with four members — `First` (`_^`), `Last` (`_$`), `Ambivalence` (`_=`), `Indifference`
(`_<>`). `FirstPole` / `LastPole` (pushed in Gs) → `First` / `Last` (not FirstChoice / LastChoice: « first choice »
would impose a preference on an arbitrary pair). **Superseded (Michel, 2026-12-18 00:47–00:51): `_^` = `m3:odins_wisdom.Instinctive`, `_$` = `m3:odins_wisdom.Considered`**
(Odin's choices: a hot / cold choice — instinct first, consideration last), replacing First / Last. The definitions must
say that these names are **a choice made to preserve the metaphorical vocabulary of Gs, not a reading**: the pair stays
arbitrary, and the names only keep the order mnemonic (^ start / $ end). M2 / M0 « pole » vocabulary (`m2:positivePole`, `m2:negativePole`,
`m2:poleMapping`, `m0:pole`) untouched in Gs-2 — M2 lot.

Totals: 36 pairs = 23 readings + 13 invalid (+ 6 bare readings = 42 entries). Consequences: the sigmoid inflection
and the « constant rate » column of the D × T table are written `T**_<>`; M3 example « D**_= | T**_^ runaway
oscillation or rotation » splits (oscillation `D**_=`, rotation `D**_<>`); the §5.2 recount of `F**_=` (Network,
Resource « circulate ») to be re-read.

## 7. Notation lot « Gs-3 » (decided 2026-12-18 16:26–16:31, Michel)

`_^` / `_$` are « geeky » (regex knowledge) → **`_<` (Instinctive, start) / `_>` (Considered, end)**. Then `_<>` reads
« start AND end » → **exchange**: **`_<>` = Ambivalence** (one and the other, derived `_< | _>`), **`_=` = Indifference**
(neither one nor the other, primitive constant of 𝕂) — `_=` preferred to `_==` (a programmer's notation). Every existing
`_=` (6 M2 formulas: Invariant, Storage, Balance, Transducer, Stase, TriadicBalance; 1 M0 file; M1 extensions to check)
is reviewed one by one (→ `_<>` or stays `_=`). **Propagated everywhere the atoms are used, TriskeleToolchain included**
(ISA mnemonics `_^_NEW` / `_$_DEL` …). History (changelogs, versionNotes, _02_housekeeping) is not rewritten.

Measured at `bb62368`: 105 files (~580 `_^`, ~580 `_$`, ~220 `_=`, 57 `_<>`). Traps: JS false positives
(`` `${x}_${y}` ``, `(_=>1)`, minified `_=1012`), HTML (`_</_>` opens a closing tag → escape `&lt;`/`&gt;`, also in JS that
writes innerHTML), Triskele Rust assembler (lexer must accept `<`/`>` in mnemonics; `cargo build` + `cargo test`).
**Plan (Michel, 16:36–16:37)**: history untouched (changelogs, README history rows, old Smart Prompts, published preprint
v6); three sub-lots **Gs-3a** (M3/M2/M1/M0_Common, toolchain, active docs + review of the 6 `_=` formulas), **Gs-3b** (M0
instances, .jsonld + .js/.html), **Gs-3c** (TriskeleToolchain: specs, Rust, M0), on a **branch `gs3-notation`** pushed by
Michel; `main` untouched until all three pass, then fast-forward merge (rebase first if `main` moved).

**Worksite (Michel, 17:20–17:21)**: the whole worksite is an item of **WS-3 « Gs monoid review »** named
**`M3_Gs_Operators_upgrade`**, steps: Gs (pushed `3f9edf4`) · Gs-2 (pushed `7b2399c`) · Gs-3 notation (branch) · Parser
(link to WS-0 SC-11 « M2 grammar ») · Formulas (M2 formulas rewritten with `**`; what was called « lot M2 »). WS-3 F7
(L label) settled by Gs; F8 (Ss drift) partly settled (question Represents?; the « sign-relation » definition remains).
Registration in `worksite.yaml` goes into Gs-3a.

**`_=` review for Gs-3a (token only; reformulations go to the Formulas step):**
| Formula at HEAD | Gs-3a | Formulas-step candidate |
|---|---|---|
| Invariant `St × It \| V \| K \| _=` | keeps `_=` (neither more nor less) | — |
| Storage `St × F \| T \| _=` | **`_<>`** (charge and discharge) | — |
| Balance `A × St × F \| _=` | **`_<>`** (compensation of opposed forces — dynamic equilibria, keystone) | contextualized form to revisit (keystone: no flow, no oscillation) |
| Transducer `St × It × F × D \| T \| _=` | keeps `_=` provisionally (steady regime) | **decided**: `St × It × F**_<> × D \| T` (with Processor / Dissipation family) |
| Stase `St × It × A \| T \| _=` | keeps `_=` (« a stop of time », nothing moves) | candidate: reopen `T**_{}` read « time stopped » (a duration where nothing passes, not an instant); revise examples — seed, spore (and frozen capital?) are latent, not Stase |
| TriadicBalance `A × F × D \| _=` | **`_<>`** (Michel, 17:40: « `_<>` is alive / dynamic, `_=` is for me a synonym of death or indifference »); `triadicStructure` « neither excess nor deficit » to rewrite as both tendencies reconciled | — |

Guiding reading stated by Michel (17:40): **`_<>` = alive, dynamic (tensions held together); `_=` = death, indifference
(nothing moves)**. Still to review in Gs-3b: M0 NakamotoConsensus `It × S × D | _= | L` (a copied formula).

**F column re-sorted (Michel, 17:33–17:38), applied in Gs-3a with the new notation:**
- **`F**_<>` = latent** — drive and restraint both present, nothing passes (jack-in-the-box, charged capacitor left
  unconnected, gag, HIV latent in lymphocytes); seed and spore are latent (`_<>`), not Stase.
- **Through-flow is an expression, not a token: `F**_> × F**_<`** (an incoming and an outgoing flow). Marks are names:
  `F**_<>` ≠ `F**_> × F**_<` (no equation, M3 rule).
- **`F**_= = invalid`** (« no exchange » is the absence of F).
- Consequences: Transducer Formulas-step candidate becomes `St × It × F**_> × F**_< × D | T`; the 4 §5.2 « through-flow »
  texts count for the expression; Balance contextualized candidate to revisit accordingly.

**Gs-2 PUSHED (Michel, 2026-12-18 16:21)**: HEAD = `bb62368` (gate freeze) on `7b2399c` (lot), identical to the lot
branch; final mbox also synchronised `docs/reboot-kit/TSCG_ReferenceCorpus.md` (Gs line) and the MarkDomainShape
comment. Michel's machine: GATE PASS, reasoner 5/5, M0 sweep = M0_REASONER. Project copy of TSCG_ReferenceCorpus.md
replaced by the HEAD version. Still stale (article worksite): preprint v7 sections 02_Architecture.md, 03_GenericConcepts.md.

**Gs-2 patch delivered (2026-12-18 ~01:05)** — `TSCG_M3_lot_Gs2_2026-12-18.mbox`, 2 commits on `9ac19aa`: GF 2.27.0, OW 1.19.0,
GG 4.26.0, M2 16.64.4, M0_Common 1.11.2, READMEs, test_shacl_runner; gate freeze M3 D1 476 → 477, G6 127 → 128 (registry
key « Indifference » in SpecialElements). VM: GATE PASS, reasoner 5/5. Texts to read (Phase 4): Choice class comment,
Instinctive / Considered definitions (with the « names are a metaphorical choice, not a reading » sentence),
Indifference node, the 42 table entries, READMEs. Left as debt: the Ambivalence m3:openQuestion (Calibration, « degree of
Territory/Map fit ») may belong to Indifference; M2 usages of `_=` read « neither » (Balance, m1:ConstraintBalance) —
candidates for `_<>` in the M2 / M1 lot; property keys underPole / equilibriumPole / overPole and pole_forms /
positivePolePrimitive keep « pole » in their names.

## 5. Patch delivered (2026-12-17) — `TSCG_M3_lot_Gs_2026-12-17.mbox`, 2 commits on `ee93fdc`

**PUSHED** (Michel, 2026-12-17 17:27): HEAD = `1deb6e9` (gate freeze) on `3f9edf4` (lot). Verified at HEAD:
identical to the lot branch; M3_GrammarFoundation 2.26.0, marks table 36 entries (11 invalid), FirstPole /
LastPole declared. Michel's machine: GATE PASS, reasoner 6/6 PASSED.
1. The lot (M3 ×4, M2 / M0_Common repointing, READMEs, OntologicalOverfitting.md, SHACL MarkDomainShape +
   3 tests, run_all_layers 1.11.1). 2. Golden freeze, M3 only: D1 474 → 476 and G6 125 → 127 (the two new
   axioms are bare keys of `m3:grammar_foundation:axioms`), G8 37 → 36 (`m3:grammar_foundation:definition`
   deleted with its 2 uses). VM: GATE PASS; reasoner 6/6 PASSED; M0 sweep = M0_REASONER.
- Revisions after delivery (Michel, 2026-12-17 16:54 / 17:01): `**` defined as a **partial** law of external
  composition on 𝒟 ⊂ {A, D, St, F, T, L} × Ω, 𝒟 = the pairs given a reading in the marks table, undefined
  outside 𝒟; table entry **`St**_= : invalid`** (no « grey box »).
- Completeness (Michel, 2026-12-17 17:05–17:15, reviewed one by one): the 10 pairs `_{}` / `_*` on A, D, St, T, L
  are all **invalid** → the table covers the 30 pairs (19 readings, 11 invalid) + 6 bare readings; skos:note
  « Completeness ». Candidates kept outside the ontology, « until further notice »: `D**_{}` blocked dynamics
  (composed today as `D × F**_{}`); `D**_*` undirected motion (2 M2 attribute texts: Trajectory chaos, Threshold
  stochastic); `L**_{}` vacant place (crystal vacancy, semiconductor hole). `T**_*` rejected as overfitting
  (permanence = Stase composition; « at any time » = a quantifier, not a time quality).
- Texts drafted by Claude, to read (Phase 4): marksTable entries and notes; `marksTable` property comment;
  typeL definition / comment / independence / examples / formula_role; asymmetry notes (GF, OW); pole
  definitions; `_=` texts; TypeSystem notes; OntologicalOverfitting.md §4.
- Left as debt: `m2:positivePole` / `m2:negativePole` labels and comments still say positive/onset (M2 lot);
  `dualityOperator` skos:definition still « Dual type operator … negation »; Ss definition still semiotic
  « sign-relation » wording (only its question changed); README version headers stale (GF 2.5.0);
  `test_bare_S_in_formula_is_one_result` already failing at HEAD; M0_TriskeleToolchain nibble sentence.
