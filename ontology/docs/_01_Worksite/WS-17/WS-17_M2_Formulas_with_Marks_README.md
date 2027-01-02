# WS-17 — M2 formulas reviewed with `**`

**Author**: Echopraxium with the collaboration of Claude AI
**Opened**: 2026-12-28 (Michel) · **Status**: in progress
**Layer**: M2 (`ontology/M2_GenericConcepts.jsonld`) · **Replaces**: the « Formulas » step of
WS-3 item `M3_Gs_Operators_upgrade`.

## 1. Purpose

Since lot Gs-3a (2026-12-21), the law of external composition `**` marks six types (A, D,
St, F, T, L) with a Gs value, and the Choice has three equilibria (`_<>`, `_><`, `_(.)`). The
M2 formulas were written before. This worksite reviews each of them, asking whether a mark
says what the prose of its comment had to explain in place of the formula.

## 2. Rules (Michel)

1. **One concept per lot**, full pipeline: gate (M2_FORMULAS, no new finding, no collision
   of normal forms), reasoner on the changed files, push.
2. **A mark only if the comment of HEAD affirms its reading** (readings: the marks table,
   `m3:grammar_foundation:ExternalCompositionLaw` in `M3_GrammarFoundation.jsonld`). No mark
   by analogy: an example that needs a mark the concept does not (e.g. a catalyst's rate,
   `T**_<`) belongs to M1, not to M2.
3. **Decomposability (2026-12-20)**: a reading that an expression of existing marks and types
   already writes gets no mark of its own — through-flow is `F**_> × F**_<`.
4. **Governance**: the first M2 use of a mark needs three M2 texts that affirm its reading
   (recorded in the changelog). A pair marked *invalid* in the table is reopened only by a M3
   lot.
5. **Count what is missing.** Every concept that would need a reading the table does not have
   is recorded in §4; that count, not an impression, decides whether to reopen the table.
6. **The comment states the formula**, with the date and Michel's decision, and its
   distinctions from the nearest concepts.
7. **Reading rule of the Choice** (Michel, 2026-12-30; replaces the rule of 2026-12-28):
   `_<` / `_>` are **signs, not coefficients** — an artefact to model a pair without any
   scalar. Two families, by what the pair bears on:
   - *position*: first / last, near / far, inside / outside, minimum / maximum, default /
     alternative, origin / end;
   - *variation*: plus / minus, amplification / attenuation.
   Each concept names its two options. Text of reference: `m3:odins_wisdom.Choice`.
8. **A formula is read without its comment** (Michel, 2027-01-02): the marks table and the
   other formulas of M2 are enough; the comment explains and distinguishes. What a formula
   cannot write (an absence) is left to the comment.
9. **`**` is a precision tool, not a reflex** (Michel, 2027-01-02): a pair that bears on one
   type (A, D, St, F, T, L) is better written by marking that type, when the mark says it
   exactly; otherwise the Choice alone, or nothing.

## 3. Concepts (generated from HEAD at opening)

Status vocabulary: *done* (lot and version) · *unchanged* (with the reason) · *in discussion*
· *to review*. Updated in each lot; the formula column is HEAD at opening — read HEAD for the
current formula.

| Family | Concept | Formula at opening | Status |
|---|---|---|---|
| Adaptive | Adaptation | `It × F × D` | to review |
| Adaptive | Resilience | `St × It × A × D × F \| E \| T` | to review |
| Dynamic | Alignment | `A × It × D \| V + O \| L \| T` | to review |
| Dynamic | Amplification | `F × D × It \| R + O \| _< · F × D × It \| R + O \| _>` | to review |
| Dynamic | Behavior | `St × D × F` | to review |
| Dynamic | Convergence | `F × D \| _< · F × D \| _>` | done — M2 16.75.0 (2027-01-02): `A × F × D \| T · A**_> × F × D \| T` |
| Dynamic | Event | `D × It \| L \| T` | to review |
| Dynamic | FeedbackLoop | `m2:Process × m2:Alignment × m2:Homeostasis` | to review |
| Dynamic | Fusion | `St × D \| _< · St × D \| _>` | to review |
| Dynamic | Modelisation | `D × F × It \| R + V + E` | to review |
| Dynamic | Process | `D × F \| T` | to review |
| Dynamic | Processor | `St × It × F × D \| T` | to review |
| Dynamic | Synergy | `It × D \| _< · It × D \| _>` | to review |
| Dynamic | Trajectory | `A × D × F` | to review |
| Dynamic | Transformation | `D × St × It \| O + V \| T` | to review |
| Dynamic | Tropism | `A × St × D × F` | to review |
| Informational | Code | `It × Ss` | to review |
| Informational | Coding | `It × St × D \| _< · It × St × D \| _>` | to review |
| Informational | Language | `Ss × F \| K` | to review |
| Informational | Pattern | `St × It × A \| K \| _< · St × It × A \| K \| _>` | to review |
| Informational | Representation | `It × St \| R \| Ss` | to review |
| Informational | Signal | `It × F \| Ss \| T` | unchanged (Michel, 2026-12-28): no mark holds for its four examples — F**_< says only « emitted »; D**_< doubles F; St**_(.) is a capacity to vibrate, not a vibration passing; T**_(.) fails the radio wave; T**_<> (constant rate) fails the chemical messenger, which diffuses |
| Informational | Signature | `It × Ss \| V` | to review |
| Informational | ValueSpace | `It \| V + O + R + Im` | to review |
| Ontological | Cluster | `A × It \| R + V \| K \| Ss` | to review |
| Ontological | Context | `O + R + Im + E` | to review |
| Ontological | Environment | `A × St × It × F × D \| O + Im \| T \| L` | to review |
| Ontological | Gradient | `F × T  or  It × T` | to review |
| Ontological | Imbrication | `St × St` | to review |
| Ontological | Observer | `It × A \| O + Im \| K` | to review |
| Ontological | Resource | `F × It \| R` | to review |
| Ontological | Space | `St \| R \| L` | to review |
| Ontological | System | `St × It × D \| O + Im \| T \| L` | to review |
| Regulatory | Activation | `A × D \| _< · A × D \| _>` | to review |
| Regulatory | Balance | `A × St × F \| _<>` | to review |
| Regulatory | Constraint | `St × A × D \| O + V` | to review |
| Regulatory | Homeostasis | `A × St × F \| L**_<` | done — M2 16.66.0 (2026-12-27) |
| Regulatory | Regulation | `A × St × F` | done — M2 16.71.0 (2026-12-30): `A × D × F \| T \| L**_< \| K`; `L**_(.)` and marks on A, D, T examined and rejected |
| Regulatory | Scope | `St × It × A \| R + V` | to review |
| Regulatory | Threshold | `A × It × D \| L` | to review |
| Regulatory | Trade-off | `A × It × F` | to review |
| Regulatory | TriadicBalance | `A × F × D \| _<>` | to review |
| Relational | Interface | `St × It \| Im \| Ss` | to review |
| Relational | Link | `It × St \| Ss \| Im \| L` | to review |
| Relational | Mediator | `F**_> × F**_< × It \| Ss` | done — M2 16.67.0 (2026-12-28) |
| Relational | Relation | `It × St \| Ss \| L` | to review |
| Relational | Role | `D \| Im + O \| Ss \| K \| T` | to review |
| Structural | Channel | `St × F \| Ss` | to review |
| Structural | Coherence | `A × St × It \| R + O \| _< · A × St × It \| R + O \| _>` | to review |
| Structural | Component | `St × It \| Im \| L \| K` | to review |
| Structural | Composition | `St × It × A \| _< · St × It × A \| _>` | done — M2 16.73.0 (2026-12-31): `St × It × A \| L**_< · St × It × A \| L**_>` |
| Structural | Graph | `St × It \| R \| L` | to review |
| Structural | Hierarchy | `A × St × D \| O + E \| L` | to review |
| Structural | Identity | `St × It × A \| V + E` | to review |
| Structural | Interoperability | `St × It × F \| V + E` | to review |
| Structural | Invariant | `St × It \| V \| K \| _><` | to review |
| Structural | Layer | `St × It × A \| R + Im \| L` | to review |
| Structural | Modularity | `St × It \| Im` | to review |
| Structural | Network | `St × It × F \| R \| L` | to review |
| Structural | Node | `St × It \| L` | to review |
| Structural | Path | `St × It × D \| R \| L` | to review |
| Structural | Polarity | `St × It × A` | to review |
| Structural | Segmentation | `St × It \| O \| K` | to review |
| Structural | Stase | `St × It × A \| T \| _><` | to review |
| Structural | State | `St × It × D \| T` | to review |
| Structural | Step | `St × It × D \| O \| T \| L` | to review |
| Structural | Symmetry | `St` | to review |
| Structural | Workflow | `St × D × F \| R + V` | to review |
| Teleonomic | Self-Organization | `A × It × D` | done — M2 16.74.0 (2027-01-02): `A × St × It × F × D \| T \| _>` |
| Thermodynamic | Dissipation | `D × F \| T \| _>` | to review |
| Thermodynamic | Entropy | `F × It × D \| _< · F × It × D \| _>` | done — M2 16.68.0 then 16.69.0 (2026-12-28): `F × It × D \| T \| _<` Entropy (ΔS > 0), `F × It × D \| T \| _>` Negentropy (rule 7); T bare |
| Thermodynamic | Memory | `It × St \| R + Im \| Ss \| T` | to review |
| Thermodynamic | Storage | `St × F \| T \| _(.)` | to review |
| Thermodynamic | Transducer | `St × It × F × D \| T**_<>` | to review |

## 4. Readings asked for and not in the table

- `T**_<>` for Negentropy (2026-12-28): the order a living being or a dissipative structure
  keeps at a steady rate, as opposed to the frozen order of a crystal. Not applied: the two
  examples disagree; candidate for an M1 concept (maintained order) rather than a mark.

## 5. History

- 2026-12-28 — opened (Michel). Homeostasis (`A × St × F | L**_<`, 2026-12-27) and Mediator
  (`F**_> × F**_< × It | Ss`, 2026-12-28; example « Second messenger (cAMP) ») done; Signal
  unchanged (Michel, 2026-12-28). Entropy: T added (M2 16.68.0); after the
  reading rule of the Choice (rule 7), Entropy = `F × It × D | T | _<`, Negentropy =
  `F × It × D | T | _>` (M2 16.69.0); the M0 copy in
  NakamotoConsensus (`F × It × D | _</_>`) is left to the M0 formula-copy debt.
- 2026-12-30 — Regulation = `A × D × F | T | L**_< | K` (M2 16.71.0). Rejected: `L**_<>` (on
  the boundary: Michel chose « inside the range »), `L**_(.)` and `A**_(.)` (invalid; an
  oscillating regulation is `A × D**_(.) × F | …`), `T**_>` (an on-off control does not slow).
  Rule 7 rewritten: signs, not coefficients. Left: coefficient-like `m2:poleMapping` /
  `m2:expression` (p = 0 / 1, `A^{p}`, ±, ∇) on Synergy, Activation, Convergence, Composition,
  and the definition of `m2:expression` itself (« scalar parameter p »).
- 2026-12-31 — coefficients removed (M2 16.72.0): `m2:poleMapping` of the four concepts above,
  `m2:expression` (property and use, now guarded by SHACL) and the four classes of pairs.
- 2026-12-31 — Composition = `St × It × A | L**_<`, Decomposition = `St × It × A | L**_>`
  (M2 16.73.0): the parts are inside the attractor, or have left it. First M2 use of `L**_>`;
  the three texts are System, Threshold and Composition itself (accepted by Michel). Rejected:
  `A**_>` (repulsive), `A**_><` (Composition would collide with Polarity).
- 2027-01-02 — Self-Organization = `A × St × It × F × D | T | _>` (M2 16.74.0): Negentropy,
  toward an attractor, by structuring. `F**_<` considered and not kept (rule 8). Rules 8 and 9
  added. Open, by rule 8: in Regulation, only the comment says that K evaluates L.
- 2027-01-02 — Convergence = `A × F × D | T`, Divergence = `A**_> × F × D | T` (M2 16.75.0):
  the minimal core, contained in Regulation and Self-Organization. First M2 use of `A**_>`;
  the three texts are Convergence, Trajectory and Tropism. `St`, `K`, `L` examined and not
  kept (a cooling cup of coffee has none of them).
- 2027-01-02 — Regulation and Self-Organization become subclasses of Convergence (M2 16.76.0),
  by its convergent option only.
