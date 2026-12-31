# TSCG Analysis — Wells Fargo sales-quota scandal (Case Study)

**Date**: 2026-11-28 · **Author**: Echopraxium with the collaboration of Claude AI
**Type**: `m3:CaseStudy` (first instance of this type) · **Step**: 2 of the instance pipeline
**Origin**: case proposed by Têi Brown, architect of AEGIS, in a LinkedIn exchange with Michel. TSCG and AEGIS are separate projects: this attribution implies no integration, endorsement or transfer of rights between them.
Every formula below was read in `M2_GenericConcepts.jsonld` / `M1_CoreConcepts.jsonld`
at HEAD `4ace790`, except Observer, revised the same day (WS-3 GS-5, M2 16.46.0);
re-read them at Step 3.

## Verdict: Alignment

The case models with existing M2 GenericConcepts and M1 combos. No new M2 concept is
needed (the two "missing" notions, incentive and concealment, decompose — see below).
The analysis surfaced a formula collision (Observer = Threshold), repaired the same day
in WS-3 (§ Detailed Verdict).

## The stereotype

**Pattern**: a measure becomes a target, and the agents who are measured start
producing the measure — Goodhart's law (1975), Campbell's law (1976). Credited as
such: TSCG claims no novelty here. The Case Study is a *maquette* of that pattern on
one documented event; it is not a historical account and names no individual.

**Scope**: metric capture only. The "epistemic recursion" raised by Têi Brown (a system
re-ingesting its own conclusions as independent evidence) is only partly visible in
this event and stays a separate candidate.

## Trajectory (6 phases)

| # | Phase | What happens (role level) |
|---|---|---|
| 1 | Objective | Management adopts a volume-based cross-sell strategy (from 1998); the account count becomes the indicator of success. |
| 2 | Pressure | Unrealistic sales goals are pushed down the hierarchy; pay and job security depend on them. |
| 3 | Local gaming | Employees meet the goals by opening accounts and products without customer consent ("gaming", the bank's internal word). |
| 4 | Lock-in | The practice spreads (2002–2016) and is concealed: forged signatures, other employees kept from reaching customers in routine surveys — the independent channel is cut. |
| 5 | Rupture | Public exposure in 2016. |
| 6 | External correction | Regulators and courts: $3 billion settlement (2020), board reshuffled, executives replaced. The correction never comes from inside. |

## ASFID Lens

- **A (Attractor)**: the quota. The system converges on the number, no longer on the
  customer value the number was meant to indicate.
- **S (Structure)**: the hierarchy management → branches → employees; the compensation
  scheme; the customer-survey channel.
- **F (Flow)**: pressure flows down, figures flow up; accounts (real and fabricated) and
  fees flow to customers.
- **I (Information)**: the account count as a signal; the signal detaches from what it
  stood for; concealment blocks the counter-signal.
- **D (Dynamics)**: a slow drift over more than a decade, a qualitative break at exposure,
  then an imposed correction.

All five dimensions are active.

## Anticipated M2 GenericConcepts (formulas read at HEAD)

- **Observer** (`It × A | O + Im | K`, revised 2026-11-28) — management reading the account
  count; it shares the observability of the branches as Patterns through a reporting
  Workflow (`m2:implementsProcess`, `m2:generates m2:Pattern`).
- **Threshold** (`A × It × D | L`, revised 2026-11-28) — the quota: a pole whose approach
  and crossing change the trajectory of the branches.
- **Signal** (`It × F`) — the reported account figures.
- **Channel** (`St × F | Ss`) — the customer-survey route, the independent conduit kept by the maquette (a simplification: the record documents interference with surveys, not that they were the only one).
- **Agent** (`St × It × D | K`) — employees (and, at the end, regulators).
- **Regulation** (`A × St × F`) — the management control loop, here corrupted.
- **FeedbackLoop** (`m2:Process × m2:Align | …`) — goals → pressure → gaming → good
  figures → higher goals (positive polarity).
- **Amplification** (`F × D × It | R + O | _<`) — escalation of goals and of gaming.
- **Alignment** (`It × A × St`) — its failure: indicator and intended value diverge.
- **Activation** (`A × D | _<` / `| _>`) — inhibition (`_>`) of the survey channel.
- **Trajectory** (`A × D × F`) — the six-phase path.
- **Bifurcation** (`D × F | L`) — public exposure.
- **Constraint** — regulatory limits restored by the external correction.

M1 combos: **Narration** (`Fm2(Transformation, Representation, Relation)`) for the
public "needs-based" story that contradicted the volume model, used sparingly;
**Inertia** (`Fm2(Storage, Entropy)`) for the lock-in of phase 4.
**Not AbsorbingState** (`Fm2(Stase, Entropy)`): it is defined as a terminal state from
which reactivation is structurally impossible, and the system *was* corrected from
outside. (This corrects an earlier suggestion in conversation.)

Candidates examined and rejected (M2 candidate filter, Decomposability):
- *Incentive* — composes as Signal (reward) + Threshold acting on an Agent.
- *Concealment* — composes as Activation, inhibition polarity, on a Channel.

## Comparison with existing instances

- **KindlebergerMinsky** (poclet): closest — financial, phased, narration-driven. It models
  a market-wide collective belief; this case models an *intra-organisational* metric capture.
- **Thermostat**, **BloodPressureControl** (poclets): healthy regulation loops. This case is
  their pathological form: a regulator whose sensor is fed by the regulated agents.
- **Vsm** (systemic framework): in Beer's model, phase 4 is the loss of System 3\* (the
  sporadic audit channel).

## Detailed Verdict

Alignment. The analysis found that **Observer** (`It × A`) and **Threshold** (`A × It`)
had the same formula (`×` is commutative). In this case the coincidence *is* the
stereotype — the observation reference becomes the target — but Michel ruled that
identical formulas are debt (WS-3 R4 revised, 2026-11-28) and revised Observer to
`It × A | O + Im | K` (GS-5): the Observer shares (Im) the observability (O) of a system
in the form of Patterns, with K for meaning. Threshold was then revised as well (GS-6: `A × It × D | L`, a pole whose approach and
crossing induce a change of trajectory). The maquette can now
*show* Goodhart's collapse as a drift — management's Patterns reduced to the bare quota —
instead of inheriting it from the grammar.

Case Study specifics (skill v2.5.0): minimality is not claimed — customers, fees and
regulators are kept at a coarse grain; what the maquette does not reproduce (legal
procedure, amounts per year, individual responsibilities) goes to the Reality Check.

## Sources

- U.S. Department of Justice, press release, 21 Feb 2020 (archived):
  https://www.justice.gov/archives/opa/pr/wells-fargo-agrees-pay-3-billion-resolve-criminal-and-civil-investigations-sales-practices
- U.S. Attorney's Office, Central District of California, same date:
  https://www.justice.gov/usao-cdca/pr/wells-fargo-agrees-pay-3-billion-resolve-criminal-and-civil-investigations-sales
- Associated Press coverage (Feb 2020), e.g. https://www.npr.org/2020/02/21/808205303/wells-fargo-paying-3-billion-to-settle-u-s-case-over-illegal-sales-practices

## Recommended Decision

Continue to Step 3 (Modeling) with `m3:CaseStudy`, scope "metric capture", simulation in
p5.js (2D: phase timeline + loop).
