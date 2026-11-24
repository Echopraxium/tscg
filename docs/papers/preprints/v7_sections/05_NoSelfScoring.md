## 5. Why TSCG Does Not Score Itself

### 5.1 What Earlier Versions Did

Up to v6, every M0 instance carried numbers about itself: ten scores on [0, 1], one
per ASFID and REVOI type; a mean for each perspective; an **epistemic gap** δ₁
between the two profiles, sorted into spectral classes; a **focal score** δ₂ derived
from the same profiles, sorted into focal classes; and a scoring status with written
justifications. The scores looked like measurements and were read as such.

In November 2026 the whole family was retired (worksite WS-15): the definitions were
deprecated in the ontology with the reason in their comment, and every use of them
was then removed from the instance files: the deprecated terms, their aliases, and the
local re-encodings that had grown around them in 38 of the 43 instances (score blocks,
means, state vectors, epistemic-gap values, and the figures quoted in prose). A gate
check (C16) keeps the uses of a deprecated term at zero, aliases included, and the
instance template no longer carries a score. The qualitative justifications that sat
inside the score blocks were kept, without their figures, as notes. What is left at M0
is the qualitative reading grid of §2.3 — the same ten types, used to describe, with no
value attached. Some simulations and tools still read or display the retired values;
their cleanup is tracked in the same worksite.

### 5.2 The Reason: a Model Is Not Legitimate to Evaluate Itself

The kit can check that a maquette is **well built**: the acceptance gate, the SHACL
grammars and the OWL reasoner test the construction against the rules of M3–M1 (§6).
It cannot say whether the maquette is **good** — whether it teaches something, whether
it reproduces convincingly what it imitates, what it leaves out of its object. A score
stored in the maquette claims to answer the second question with the means of the
first. Three reasons made this untenable.

**Narcissus.** The scores were assigned by the person who built the maquette, helped by
an AI working from the same corpus, against concepts validated on maquettes by the same
author. A grade produced this way is "a ruler used to confirm that things have
length" (`docs/CoreHypotheses/_01_Narcissus_and_Icarus_as_Safeguards.md`): it can only
agree with its maker.

**Icarus.** A number on [0, 1] dresses a construction choice as a measurement of the
world. "Observability = 0.78" says nothing an observer could check; it only looks
precise, and precision invites conclusions the maquette cannot support.

**No gap to measure.** The epistemic gap claimed to quantify the distance between the
Territory and the Map. But the Map is not the Territory, and there is no common scale
on which to subtract one from the other. TSCG keeps Korzybski's principle — Φ is never
a perfect isomorphism (§2.5) — and derives no distance from it. A scalar measure of
that imperfection has no meaning; nor does the gap itself.

The rule that results is stated once, in Core Hypothesis 4
(`LayerCake_Models_The_Kit.md` §6): **an M0 model is never legitimate to evaluate
itself**. The map is not the territory, and the map does not grade itself against the
territory. The same rule binds the toolkit as a whole: TSCG can be neither
self-validated nor self-refuted (`ModelSupersession.md`).

### 5.3 Who Evaluates

Evaluation is subjective and belongs to people, **outside the model**, in front of the
maquette — the way one judges a model car by looking at it, listening to it and knowing
what the real car does. Two groups take part:

- the **users** of the maquette — who built it or work with it;
- its **observers** — who look at it from outside: a reviewer, a workshop participant,
  a domain expert.

Each group includes **at least one human evaluator**. An AI may take part as a
co-pilot (§2.1): it can raise a warning, point to a source, question a claim; it does
not decide. Several evaluators may disagree, and nothing is averaged. TSCG records no
outcome in the ontology: no score, no class, no "validated" status.

### 5.4 What TSCG Offers Instead: Heuristics (Work in Progress)

What the kit can offer is **questions**, which the evaluator asks and answers. A first
draft (`ontology/docs/_02_EpistemicReview/MockupValidation_Heuristics_Draft.md`)
groups them under three facets:

| Facet | Question | Example of a prompt |
|---|---|---|
| **Learning** | What did I learn by building or watching the maquette? | What surprised me? What did I get wrong first, and what made me notice? |
| **Realism** | Which properties of the original does it reproduce convincingly? | Does someone who knows the original, and did not build the maquette, recognise them? Does a behaviour appear that I did not put in explicitly? |
| **Reality Check** | What does it *not* reproduce? | What must not be concluded from it? Where does the analogy break first? |

Realism and Reality Check are Korzybski's principle put to work on one maquette: here
is what this map keeps, here is what it leaves out. The answers are free statements,
dated and signed by the evaluator; an empty answer is an answer too.

The same questions serve **refutation**, which is not the negative of Realism: a
refutation shows that a maquette *misleads* — it behaves like the original for the
wrong reason, or suggests a conclusion the original contradicts. And they can be
turned on the **toolkit**: when maquettes from unrelated domains hit the same wall —
the same M2 concept bent, the same piece worked around — the fault is likely in the
kit, and the failure becomes an improvement lead. The heuristics are a draft, to be
tried in workshops before anything is fixed.

The alignment of Map and Territory, once modelled inside M3 as an iterative loop, now
lives here: it is what the evaluators do at the end of modelling, and they decide when
it stops.

### 5.5 Every Model Is Provisional

What the ontology does record is the status of a model's *claim*, not its quality.
Every TSCG model carries a **defeasibility status** — `provisional` by default — and is
held until it is defeated: refuted by an observer, superseded by a better model,
outgrown by a domain expansion or by the maturing corpus. This is the normal status of
scientific, legal and practical knowledge (Kuhn; *stare decisis*): held "until further
notice".
