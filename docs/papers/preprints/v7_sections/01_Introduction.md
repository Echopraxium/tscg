## 1. Introduction

### 1.1 Silos, and Desiloification by Translation

Knowledge is split into disciplines that rarely talk to one another, and the same idea
is often discovered again and again under different names. What control engineers call
*negative feedback*, biologists call *homeostasis*, economists *equilibration*, and
finance *mean reversion* — several names for one underlying pattern. The nephrologist
studying the renin–angiotensin–aldosterone system, the photographer balancing the
exposure triangle, the engineer regulating a nuclear reactor and the mythologist reading
the cosmic tree Yggdrasil may all be handling structures that resemble one another, with
no shared language in which to notice it.

This fragmentation has three costs: **reinvention** (fields rediscover what another
field already named), **missed transfers** (an insight that works in one field is not
recognised as applicable in another), and **proliferation** (without shared
abstractions, vocabularies grow one special case at a time).

TSCG's working hypothesis — the *desiloification hypothesis* — is that many systems,
natural or artificial, physical or symbolic, share recurring structural patterns that
can be named and used as a common vocabulary. It is a hypothesis, not a finding. The
project does not claim that these patterns are exhaustive, nor that a resemblance
between two systems is real rather than merely poetic: telling the two apart is exactly
what the toolkit is meant to help its users test (§5).

The response TSCG proposes is **desiloification by translation, not by erasure**. It
does not force fields into one mould, and it asks no one to drop their own vocabulary.
It offers a shared layer through which practitioners of different fields *can*
recognise when they are describing the same thing.

---

### 1.2 Three Pillars

That response rests on three pillars, each the subject of a Core Hypothesis
(Appendix E).

**A systemic Esperanto — a proposal, not a doctrine.** In 1887 Zamenhof proposed
Esperanto as a common language that would reveal what languages share without replacing
any of them. TSCG offers, in the same spirit, a small common vocabulary for talking
about systems across fields (`SystemicEsperanto.md`). A campfire, a living cell and a
financial bubble look nothing alike on the surface, yet *can* share structural patterns
that one shared language brings to light. The vocabulary is an open, revisable proposal;
it sharpens through use and critique.

**Stereopsis — two eyes, one depth (after Korzybski).** TSCG starts from Korzybski's
principle: *the map is not the territory* (1933). It turns that distinction into two
eyes looking at once. The Territory eye asks *what is this system actually doing?*; the
Map eye asks *how do we represent it?* Like stereoscopic glasses, which do not change the
scene but reveal its relief, holding both views together brings out a depth neither eye
sees alone (`TerritoryMap_Dichotomy.md`, `_00_TSCG_as_StereoscopicGlasses.md`). TSCG sets
out neither to prove nor to criticise a system — only to see it in relief.

**LEGO Technic, and the idea of a kit.** TSCG is a construction game in the spirit of
LEGO Technic, not LEGO Classic: the test is not whether a model *looks* right but
whether it *works* — gears that mesh, a mechanism that moves
(`LegoTechnic_Modularity.md`). What is built with its pieces is a **maquette**, a scale model
one can play with, not a model of reality (§2, §4).

Together the three pillars say what TSCG is: **not a Grand Unifying Framework, but a
toolkit** for building maquettes of systems, organised as a Layer Cake of four ontology
layers that structure the kit's internal coherence (§2).

---

### 1.3 Origin

TSCG did not come out of an academic programme. It grew from more than twenty-five
years of informal, persistent reflection — what the author calls "creative meditation" —
on whether generic principles recur across most systems. What spanned those years was
not the vocabulary presented here but the intuition behind it: that transdisciplinary
structural patterns exist and can be named.

The concretisation is recent. It began in early 2026 with some twenty exploratory
conversations with DeepSeek, in which the Territory dimensions first took recognisable
form, and continued in sustained collaboration with Claude (Anthropic), which became the
lasting partner of the work: formalising the grammars, encoding the ontologies,
researching each instance, building the tools and the simulations. The repository
(`github.com/Echopraxium/tscg`) dates from January 2026.

The first preprint, *System Design Atomic Principles* (SDAP, Zenodo record 18471860),
was a set of principles with nothing yet to try them on. The versions that followed
added what it lacked: **demonstrations** (the poclets, then the Kits) and **tools to
inspect the kit** (an ontology explorer, an API server, the Compendium, the acceptance
gate, the LayerCake Health Map). Over the same period the framework went through three
retreats from overclaim — from tensors to monoidal products, from a "bicephalous" to a
stereopsic architecture, from self-scoring to evaluation by people (§7.2). Looking back,
one trend stands out: **TSCG has claimed less and less about its usefulness, and provided
more and more tools to evaluate it.**

**Without close collaboration with Claude AI — documentary research, formalisation,
ontology encoding, tooling, and pair modelling — this project would not have been
concretised.** How that collaboration worked, what it cost and what it taught is the
subject of §7.3.

---

### 1.4 What This Paper Presents

This paper is the seventh version of the TSCG preprint and a full rewrite of the sixth.
It presents the toolkit as it stands at the time of writing, with its known debts:

- **§2 Architecture** — the Layer Cake, the three monoidal grammars and their three
  vocabularies, the type system, facets, and the encoding on the Semantic Web stack;
- **§3 GenericConcepts** — the M2 vocabulary, its families, and how it is kept small;
- **§4 Instances, Kits and Simulations** — the maquettes, and the Kits that let a
  newcomer build a system before naming it;
- **§5 Why TSCG Does Not Score Itself** — why the self-scores of earlier versions were
  retired, and who evaluates instead;
- **§6 Validation and Tooling** — how the kit checks that it is well built, and the
  Compendium that makes it inspectable;
- **§7 Discussion** — positioning, the human–AI collaboration, limitations, and work in
  gestation;
- **§8 Conclusion.**

The reading guide after the abstract suggests a path through these sections for each
kind of reader. The criticisms this draft was put through, and their status, are listed
in Appendix F.
