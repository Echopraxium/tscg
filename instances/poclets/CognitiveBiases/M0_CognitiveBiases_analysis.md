# TSCG Analysis — Cognitive Biases (typology of 30 classic biases)

*Step 2 of the instance pipeline. Status: draft for Michel's review. Formulas read
from `ontology/M2_GenericConcepts.jsonld` at HEAD `c8eface` (2026-11-29).*

## Verdict: Alignment (provisional), with one structural finding

No bias required a new M2 GenericConcept: each of the 30 decomposes into existing
concepts. "Bias" is therefore **not** an M2 candidate (it composes `Observer`,
`Amplification`, `Pattern`, `Coherence`…). One finding is structural rather than a
gap: confirmation does not form a cluster of its own but acts as a **transversal
operator** (see §5).

## 1. Scope

- **System**: an observer building a Map from a Territory, and the systematic
  deformations of that Territory → Map flow.
- **Components**: clusters (families) as components; biases as elements — same
  typology pattern as the `Ptoe` poclet.
- **Sample**: 30 "classic" biases (widely taught, present in the Cognitive Bias
  Codex). Selection is a scope decision, not a claim of exhaustiveness.
- **Method**: bottom-up. Each bias gets a TSCG signature first; clusters are read
  off the signatures afterwards, then compared to the literature (§6). The starting
  hypothesis grid (9 clusters, discussed 2026-12-01) is kept only as a comparison
  point.

## 2. ASFID Lens

- **A (Attractor)**: a prior belief, a first value, the current state or the self,
  pulling interpretation toward it.
- **S (Structure)**: heuristics — fast, wired shortcuts.
- **F (Flow)**: the Territory → Map information flow, filtered and weighted.
- **I (Information)**: signals kept, amplified, attenuated or invented.
- **D (Dynamics)**: self-reinforcement over time (feedback), and the time axis
  itself (discounting, memory rewriting).

## 3. Signature grid

A signature has four coordinates:

- **Stage** — where the flow is deformed: `Capture` (what enters), `Interpretation`
  (what it means), `Decision` (what to do), `Memory` (what is kept).
- **Operator** — the M2 GenericConcept carrying the deformation.
- **Polarity** — `_<` amplify / `_>` attenuate, when the operator is polar.
- **Frame** — the reference distorted: `Self`, `Group`, `World`, `Time`.

| # | Bias | Stage | Operator (M2) | Frame | Deformation |
|---|------|-------|---------------|-------|-------------|
| 1 | Anchoring | Decision | `Trajectory` (A × D × F) | World | estimate converges to a misplaced attractor (first value) |
| 2 | Availability heuristic | Capture | `Amplification` _< | World | easy-to-recall = frequent |
| 3 | Confirmation bias | Capture | `Feedback Loop` + `Amplification` _> | Self | dissonant signals attenuated, belief reinforced |
| 4 | Negativity bias | Capture | `Amplification` _< | World | negative signals over-weighted |
| 5 | Base-rate neglect | Interpretation | `Context` (O + R + Im + E) | World | statistical context dropped for the vivid case |
| 6 | Framing effect | Interpretation | `Context` | World | same content, different frame, different Map |
| 7 | Decoy effect | Decision | `Context` | World | an irrelevant option re-scales the comparison |
| 8 | Bias blind spot | Interpretation | `Observer` (It × A \| O + Im \| K) | Self | observer exempts itself from observation |
| 9 | Clustering illusion | Interpretation | `Pattern` (Recognition) _< | World | pattern found in noise |
| 10 | Gambler's fallacy | Interpretation | `Balance` (A × St × F \| _<>) | Time | return-to-equilibrium imposed on independent events |
| 11 | Illusory correlation | Interpretation | `Pattern` _< / `Link` | World | link imagined between unrelated events |
| 12 | Halo effect | Interpretation | `Coherence` _< | World | one trait propagates to the whole judgment |
| 13 | Stereotyping | Interpretation | `Pattern` (Reuse) _> | Group | category applied to the individual |
| 14 | In-group bias | Decision | `Polarity` (St × It × A) | Group | value split by membership |
| 15 | Fundamental attribution error | Interpretation | `Observer` | Self | others' acts read as `Agent`, own as `Environment` |
| 16 | False consensus effect | Interpretation | `Observer` | Self | own view taken as the group's |
| 17 | Curse of knowledge | Interpretation | `Observer` | Self | cannot model a Map without one's own knowledge |
| 18 | Spotlight effect | Interpretation | `Observer` | Self | own salience projected onto others |
| 19 | Planning fallacy | Decision | `Trajectory` | Time | projected path ignores past distributions |
| 20 | Dunning–Kruger effect | Interpretation | `Observer` | Self | O (observability) fails on one's own competence |
| 21 | Optimism bias | Decision | `Trajectory` | Self | favorable outcome as attractor |
| 22 | Sunk cost fallacy | Decision | `Memory` (∫(D−F)dτ) | Time | accumulated past investment weighs on the choice |
| 23 | Status quo bias | Decision | `Stase` (St × A) | Time | current state as attractor |
| 24 | Loss aversion | Decision | `Amplification` _< | Self | losses weighted more than equal gains |
| 25 | Endowment effect | Decision | `Stase` / `Identity` | Self | owned object absorbed into the self |
| 26 | Hyperbolic discounting | Decision | `Gradient` (time) | Time | future value attenuated non-linearly |
| 27 | Bandwagon effect | Decision | `Network` + `Feedback Loop` | Group | adoption amplified by adoption |
| 28 | Authority bias | Interpretation | `Mediator` (F × It \| K) | Group | source credibility replaces content check |
| 29 | Hindsight bias | Memory | `Coherence` + `Memory` | Time | past Map rewritten to fit the outcome |
| 30 | Peak–end rule | Memory | `Amplification` _</_> | Time | peak and end amplified, duration attenuated |

## 4. Clusters read from the signatures

Grouping by operator family (stage and frame as secondary keys):

| Cluster | Operator family | Biases | Size |
|---------|-----------------|--------|------|
| **Self-referential observer** | `Observer` | 8, 15, 16, 17, 18, 20 | 6 |
| **Signal weighting** | `Amplification` _</_> | 2, 4, 24, 30 | 4 |
| **Phantom patterns** | `Pattern`, `Balance` | 9, 10, 11, 13 | 4 |
| **Frame / context** | `Context` | 5, 6, 7 | 3 |
| **Projected trajectory** | `Trajectory`, `Gradient` | 1, 19, 21, 26 | 4 |
| **Inertia** | `Stase`, `Memory` | 22, 23, 25 | 3 |
| **Retrospective coherence** | `Coherence` | 12, 29 | 2 |
| **Social contagion** | `Polarity`, `Network`, `Mediator` | 14, 27, 28 | 3 |
| *(transversal)* | `Feedback Loop` | 3 (and 27) | — |

8 clusters + 1 transversal operator.

## 5. Differences from the starting hypothesis

- **Anchoring separated from status quo.** The hypothesis grouped them; the
  signatures split them: anchoring is a *trajectory* converging to a wrong attractor
  (`Trajectory`), status quo / sunk cost / endowment are *inertia* (`Stase`, `Memory`).
- **Confirmation is transversal, not a cluster.** As a `Feedback Loop` it can sit on
  top of any other cluster (it stabilizes a halo, a stereotype, an anchor…). This
  matches the thesis of Oeberst & Imhoff (2023) that belief-consistent processing is
  the common mechanism behind many biases.
- **Fundamental attribution error joins the observer cluster** (attribution =
  observer's choice between `Agent` and `Environment`).
- **Base-rate neglect moves to Frame / context** (it drops the statistical context)
  rather than signal weighting.
- **"Temporal distortion" splits** between Projected trajectory (future) and
  Inertia (past).

## 6. Comparison with the literature (to be completed, sourced)

- **Cognitive Bias Codex** (Buster Benson, design John Manoogian III): classifies
  by the *problem* solved (too much information, not enough meaning, need to act
  fast, what to remember). Our *Stage* axis is close to these four problems; the
  clusters cut across them by mechanism. Per-bias placement in the Codex to be
  checked against the Codex itself before any claim.
- **Oeberst & Imhoff (2023)**, *Toward Parsimony in Bias Research*, Perspectives on
  Psychological Science 18(6), doi:10.1177/17456916221148147: biases traced back to
  a fundamental belief plus belief-consistent processing. Their "my experience is a
  reasonable reference" family overlaps our **Self-referential observer** cluster
  (false consensus, spotlight effect, bias blind spot) — a first alignment point.
- **Simon & Read (2023)**, coherence-based reasoning; integrated with the above by
  Oeberst, Mischkowski & Imhoff (2025). Relevant to the **Retrospective coherence**
  cluster.

No novelty claim is made on clustering biases; the TSCG contribution under test is
the *mechanism-based* axis (which M2 operator deforms which stage).

## 7. Anticipated M2 GenericConcepts

`Observer`, `Amplification`, `Pattern`, `Balance`, `Link`, `Context`, `Trajectory`,
`Gradient`, `Stase`, `Memory`, `Identity`, `Coherence`, `Polarity`, `Network`,
`Mediator`, `Feedback Loop`, plus `Representation` and `Modelisation` for the
Territory → Map frame. About 18 concepts — a rich instance.

## 8. Comparison with existing instances

- **Ptoe**: typology pattern (families + elements); closest structural model.
- **KindlebergerMinsky**: euphoria and herding — overlaps Social contagion and
  Projected trajectory; a possible cross-link.
- **WellsFargo** (Case Study): Goodhart pattern; not a bias, but an organizational
  Map/Territory deformation — contrast worth noting in the README.

## 9. Points of attention

- **Contested classics.** Some classics are debated in replication or
  interpretation (notably the Dunning–Kruger effect, and the magnitude of loss
  aversion). Keep them, but say so in the README.
- **Frame axis is local.** `Self / Group / World / Time` is not an M2 concept; it
  will be an `m0.cognitiveBiases:` term. Check whether it maps to existing REVOI /
  Observer vocabulary before modeling.
- **Several signatures are judgment calls** (anchoring as `Trajectory`, gambler's
  fallacy as `Balance`). They should be challenged by Michel before Step 3.

## Recommended Decision

Continue to Step 3 after Michel reviews the signature grid (§3) and the clusters
(§4). Type: `m3:Poclet` (typology), compartment `instances/poclets/CognitiveBiases/`.
