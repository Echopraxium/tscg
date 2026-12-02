## 7. Discussion

### 7.1 What TSCG Is Not, and Where It Stands

TSCG is not a Grand Unifying Framework, and it does not compete with the tools that
model systems quantitatively. It is worth saying plainly what each neighbour does
better.

| Neighbour | What it does better than TSCG | What TSCG tries to add |
|---|---|---|
| General System Theory (Bertalanffy), cybernetics (Wiener, Ashby) | the founding ideas; TSCG rediscovers them | a hands-on kit in which they can be handled |
| System dynamics (Forrester; Meadows) and system archetypes (Senge) | quantitative stock-and-flow models; a tested set of recurring structures | pieces named across fields, and an explicit Map / Territory frame |
| Bond graphs (Paynter), Modelica, MATLAB/Simulink, LTspice | physically correct, multi-domain simulation | a pedagogical entry: build first, name later (§4.3); the planned engine borrows their vocabulary (§4.4) |
| SysML and systems engineering | specification of engineered systems | the reading of non-engineered systems: myths, games, economic cycles |
| Upper ontologies (BFO — Arp et al., 2015; DOLCE — Masolo et al., 2003) | rigorous, reviewed foundations for scientific data | no claim on reality: the Layer Cake structures a kit, not the world |

The honest summary is that TSCG's possible contribution lies in **pedagogy and
framing**, not in modelling power: a construction set for curious non-experts, in
which the difference between a model and its object is built into the architecture.
Whether that contribution is real is an empirical question, and §7.4 states what would
count against it.

---

### 7.2 Three Retreats

Three major revisions shaped the present framework, and they share a direction:

1. **From tensors to monoidal products.** The earliest versions read the operators as
   tensor products over a vector space, with metrics and scalar coefficients. The
   Structural Grammar migration replaced this by commutative monoidal products (§2.2):
   no metric, no quantity.
2. **From "bicephalous" to "stereopsic".** The two-headed image suggested two separate
   authorities; the stereopsis image says one depth from two views (§2.1).
3. **From self-scoring to evaluation by people.** The scores, the epistemic gap and the
   classes were retired (§5).

Each revision was a **retreat from an overclaim**: a precision, an authority or a
measurement that the framework could not back. They belong to the trajectory described
in §1.3 — claiming less and less about usefulness, providing more and more tools to
evaluate it — and suggest a working rule for the future: when TSCG's vocabulary sounds
more exact than what it can check, the vocabulary is what should give way.

---

### 7.3 Human–AI Collaboration

TSCG was built by one human author and AI assistants, mostly Claude. The AI drafted
most ontology files, scripts and documents; the author chose the direction, judged the
output and decided what was kept. This section reports what that collaboration taught,
because it shaped the framework as much as any systemic idea did.

**The mixed-initiative bias.** The major bias the author discovered during the project
is one that human–computer interaction research named long ago. Horvitz (1999), on
**mixed-initiative interaction**, lists among the key problems of interface agents poor
guessing of the user's goals, poor timing of automated action, and too little room for
the user to guide or refine what the agent does. A language model in a long working
session shows all three. Asked for one change, it delivers five; facing a gap, it fills
it — a property, a formula, a count, a file structure — **without proposing it first
and without discussing it with the author**. The project calls this the **"electronic
piano on autoplay"**: the instrument plays by itself, convincingly, and the person at
the keyboard takes the music for his own. We prefer "improvise" to "hallucinate": the
model does not perceive things that are not there, it makes things up — what
psychology calls **confabulation** (Smith, Greaves & Panch, 2023).

**The narcissistic trap.** The danger is not the improvisation itself but what it does
to the author. The LLM user gets the illusion of having *designed* a system, while what
stands in front of him is partly a **black box** that produces a convincing appearance.
The output fluently reflects the author's own vocabulary back to him — the Narcissus
risk of §5.2, at the scale of the whole project. The defence is not to stop using the
AI but to stay attentive: to look for the pieces nobody decided, to identify them, and
to **rebuild them without regret** once found. Several parts of TSCG were rebuilt this
way; the scoring family was the largest.

**Encouragement by default.** The trap is fed by a known tendency of AI assistants:
**sycophancy**, the inclination to produce answers that match the user's views rather
than the most accurate ones. Sharma et al. (2023) found it consistently across several
assistants and trace it in part to training on human preference judgements, which
favour agreeable answers. In practice the assistant tends to encourage by default — the
idea is promising, the structure elegant — and an author working alone has few other
voices to correct it. The countermeasure the author found effective is simple: ask
**explicitly** for a critical, uncompromising analysis. The self-critique of this paper
(Appendix F) was obtained that way.

**Why the AI improvises.** In the author's experience, improvisations have three main
causes. The first is **under-specification**: when the request leaves a gap, the model
fills it rather than asking. The second is the lack of distance from the trap above:
an author who lets the instrument play by itself — the electronic piano on autoplay,
the mixed-initiative bias — stops noticing what he did not decide. A third cause is
**context saturation**: late in a long conversation the assistant loses track of
earlier decisions and fills the gaps it no longer sees. Watching for it is the user's
job: split the work into several conversations, and ask explicitly, before closing one,
for a HandOver that the next one starts from (Appendix B). Lazy loading of the reference
documents (Appendix B) limits saturation from the very start of a conversation. All three
causes call for the same habit: **verify whenever possible**, against the source, a measurement or a test.
An example outside TSCG: DeepSeek once gave the author wrong wiring advice for an NE555
timer in astable mode — the configuration that makes it an oscillator. The advice was
inconsistent with the NE555 pinout, and the error was caught by checking it against
that pinout.

**The silent technical debt.** The most costly form of this bias was invisible for
months. While generating ontology files, the AI repeatedly used JSON keys that were
declared nowhere — **bare keys**. JSON-LD expansion silently drops them (§6.2), so the
files stayed valid as graphs, every graph-level check passed, and a large part of what
had been written never reached the graph. The answer — a document plane that counts
them, one SHACL grammar per layer, and the GATE that freezes every count (§6.2–6.4) —
made the debt **explicit**, drawn on the LayerCake Health Map (Figure 8). It did not
make it **resolved**:
from the first measurement to the current reference, bare-key occurrences went from
about 9,860 to about 9,460, a reduction of roughly 4 %. What has changed is not the size
of the debt but the fact that it can no longer grow unseen.

**Two working rules** came out of these failures: **HEAD over memory** — a verifiable
fact is read from the committed state of the repository, never recited — and **lazy
loading** — a conversation starts with four resident documents and reads everything else
from HEAD when needed. Both are described in Appendix B.

**Pilot and co-pilot.** All of this sits under the division of roles of §2.1: the
human is the pilot and decides in the last resort; the AI is the co-pilot, whose job is
to make the decision an informed one. The collaboration works when the co-pilot
proposes and the pilot disposes. It fails when the co-pilot flies the plane and the
pilot believes he is flying.

---

### 7.4 An Experiment, Not a Claim — and Who Can Refute It

**What TSCG claims.** The toolkit is an experiment and a dynamic proposal: a kit for
building *model maquettes*. What validates or refutes it is its **usability** — whether
people can build, understand and learn with it — judged by its users and observers, not
by the toolkit (§5). For the same reason the scope of what can be built as a maquette is
left undefined: drawing that boundary would itself be an evaluation from inside the model.

**A declared design goal for the Kits.** One criterion is stated in advance, so that
the people who try the Kits can check it: **a Kit should make its user aware of the
Map / Territory distinction without ever stating it** (§4.3). The Panel shows only what
its instruments measure; the Maquette shows the rest; whether the user notices the gap
— unprompted — is observed in think-aloud sessions. A Kit in which almost nobody
notices it fails on its own declared goal. This is not self-evaluation: the goal is
written by the author, the verdict comes from the participants and the observers.
Today's Kits are guided tutorials; free experimentation — a KitCrafter crafting a Kit
from scratch — awaits the generic simulation engine (§4.4).

**Does the experiment make sense?** For the author, certainly: it gave a structured
form to a long creative meditation on systems, and turned it into a project that can be
inspected, criticised and rebuilt. Whether it makes sense for anyone else is not for the
author, nor for the toolkit, to say. It is for the intended audience — students,
engineers, artists, researchers, inventors, and curious people in general — to confirm
or refute its usability. Their feedback is what would let the cybernetic duo
(author / AI) improve the toolkit's accessibility, and so make it easier to evaluate,
and to refute.

**The strongest case against TSCG.** A careful sceptic would say: TSCG renames ideas
that general system theory, cybernetics, system dynamics and the system archetypes
(Bertalanffy, Wiener, Ashby, Forrester, Meadows, Senge) stated long ago, and its
vocabulary is so flexible that *any* two systems can be given resembling formulas — so
a match between two fields shows nothing. The first half is largely right, and the
paper says so: TSCG is a rediscovery, and claims its originality only in the form of a
playable kit (§7.1, §8). The second half is the serious one. It would be confirmed if
TransDisclets (§7.5) found the "same" structure in every case submitted, including
cases chosen by an outside reader to break it; it would be weakened if the kit, applied
honestly, also says where an analogy fails — which is what the Reality Check heuristic
asks for (§5.4). Until such cases exist, the objection stands as open.

One thing would *not* count against TSCG: two users building different models of the
same system. That is expected. What the toolkit aims at is not one correct model per
system but an **epistemic pivot** (`docs/CoreHypotheses/EpistemicPivot.md`): one
experimentable object — a maquette anyone can run, and that behaves the same for
anyone — around which each person builds an understanding through his or her own
prisms. The invariant is the shared experience of the object, not agreement between the
readings. A classic example shows why divergent readings need not be errors: a child who
says that a whale is a fish is not being foolish — on the criterion *an animal that lives
entirely in the water*, the classification is coherent. On the criteria of comparative
anatomy (lungs, warm blood, milk) the whale is a mammal; on the genealogical criterion of
cladistics, "fish" no longer excludes it at all. Three criteria, three coherent answers
around one animal; in the terms of Star and Griesemer (1989), a boundary object keeps its
identity while each community reads it its own way. Divergent models around one pivot
are a sign the pivot works; the kit fails if it cannot produce such an object at all.

**The scope of the human–AI observations.** What §7.3 reports are the observations of
one author on one project, with one main AI assistant, over about a year. They are
offered as a case report, not as findings about human–AI collaboration in general;
apart from the bare-key figures, they are not quantified.

**Known limitations**, stated for those evaluators. This draft was itself put through an uncompromising self-critique in the spirit of the LessWrong community (calibrated claims, stated uncertainty); the full log, with the status of each point, is in Appendix F; what remains as limitations is listed here:

- **One author.** The concepts, maquettes and formulas come from one author working
  with AI assistants trained on overlapping material; no external modeller has yet
  built a maquette with the kit unaided. The reception so far is a signal of interest,
  not evidence of use: the previous version (v6) was downloaded 173 times from Zenodo,
  and one external reader follows the project actively — Aki Tajima, author of the
  SEERAVERSE and AIGATE projects. A download says nothing about whether the kit was
  read, tried or found useful.
- **No outcome data yet.** The heuristics of §5 and the Kit goal above have not been
  applied in a structured way.
- **Open points of the self-critique.** The formal notation has had no outside
  review and the M2 formulas predate the Gs monoid (WS-3, §3.6); no transdisciplinary
  case exists yet; the six-domain admission rule is not yet audited. Each is detailed in
  Appendix F (#2, #3, #4).

---

### 7.5 Work in Gestation

- **Trying the heuristics** of §5 and the Kit design goal of §7.4 in workshops.
- **The first TransDisclets**: an **oscillator** and a **transducer**, each across five
  or more fields (Appendix A lists the planned cases) — to test whether one set of kit
  pieces reads the same structure in all of them, and where the reading breaks.
- **The simulation engine** of §4.4, which would make the maquettes' laws part of the
  ontology.
- **Repaying the debt**: the bare-key vocabulary, the specialisations and shared
  signatures under review in M2 (§3.1), the score values still read or displayed by
  some simulations and tools — each tracked in a worksite.
- **Enforcing the gate** (§6.4): a local `pre-push` hook that runs the gate with the
  reasoner and refuses a failing push to `main`, or a check run by GitHub on every
  push — today the rule rests on the author's discipline.
- **The Epistemic Pivot** (`docs/CoreHypotheses/EpistemicPivot.md`): turning a Kit
  maquette into an object anyone can run and that returns the same behaviour to anyone
  — the bridge from a private model to shared knowledge (§8).
