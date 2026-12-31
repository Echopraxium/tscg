## 4. Instances, Kits and Simulations

### 4.1 Instances: Maquettes, Not Claims About the World

M0 is where the kit is used. An **instance** is a maquette of one system or paradigm,
encoded as a JSON-LD file (`M0_<Name>.jsonld`) with a README, checked by the M0
grammar and the gate (§6). It describes its object along the qualitative reading grid
of ASFID and REVOI (§2.3), names the GenericConcepts and combos it uses, and declares a
defeasibility status — `provisional` unless stated otherwise. It carries no score
(§5).

An instance **illustrates** the kit: it shows that its pieces *can* build a maquette of
this system (Appendix D.3). It does not show that the
maquette is good; that is for its users and observers to judge.

Five instance types are populated, each an M0 ontology type declared in M3:

| Type | What it models | Instances (HEAD, 2026-12-31) |
|---|---|---|
| **Poclet** | one concrete system, minimal yet complete (all five ASFID aspects) | 29 |
| **SystemicFramework** | an existing systems framework re-read with the kit (VSM — Beer, 1972; TRIZ — Altshuller, 1996; BMC — Osterwalder & Pigneur, 2010) | 3 |
| **SymbolicSystemGrammar** | a symbolic or generative system (I-Ching, TriskeleToolchain) | 2 |
| **TscgTool** | a tool that works on the kit itself | 2 in active use (4 with an M0 file) |
| **CaseStudy** | a documented, anecdotal event with stereotype value for a transformation — the Wells Fargo sales-quota scandal, a case proposed by Têi Brown, architect of AEGIS | 1 |

The poclet count includes TscgCanopyGraphVizProto, an egocentric 3D graph viewer
that is a functional prototype whose ergonomics are still buggy. The first CaseStudy,
Wells Fargo, was proposed by Têi Brown, architect of AEGIS, in an exchange with the
author; TSCG and AEGIS are separate projects, and this attribution implies no
integration, endorsement or transfer of rights between them. Two further types are
declared but not yet populated (TransDisclet, RealWorldSystem). The
**TransDisclet** is the one that matters most for TSCG's transdisciplinary promise: a
single M0 instance modelling one system concept that arises *independently* in several
disciplines, with a validated case in each (§7.5). The full list is in Appendix A, generated from HEAD.

The poclets range from biology and chemistry to engineering, economics, music,
photography, mythology and cartography (Appendix A). Range matters more than number: the
six-domain rule of §3.4 can only be met by a corpus that reaches into unrelated fields.

---

### 4.2 Simulations: Three Generations

Many instances come with an interactive simulation, published in the simulation
gallery. The simulations have gone through three generations, named after the riddle
of the Sphinx (`lib/simulation/README.md`):

| Generation | What it is | Status |
|---|---|---|
| **FourLegs** | PyGame scripts, one per poclet | obsolete |
| **TwoLegs** | one self-contained BabylonJS or p5.js page per poclet | frozen |
| **ThreeLegs** | the **Kit**: a node editor (the Synoptic) over one shared engine | active — every new simulation |

TwoLegs pages are visual explorations of a poclet. Figure 2 shows the TrophicPyramid:
trophic levels as a layered pyramid, the transfer of energy from one level to the next,
and humanity modelled as a supra-trophic pressure on the whole.

<div style="text-align:center"><img src="Screenshots/Screenshot-TrophicPyramid-Poclet.png" width="85%" alt="Figure 2 — TrophicPyramid poclet simulation"/></div>

*Figure 2 — The TrophicPyramid poclet (TwoLegs generation, BabylonJS).*

These pages show a system; they do not let the visitor build one. That is the step the
Kit takes.

---

### 4.3 The Kit: LEGO Technic Made Concrete

TSCG's guiding metaphor is **LEGO Technic**, not LEGO Classic: the test of a model is
not whether it *looks* right but whether it *works* — gears that mesh, a mechanism that
moves. The **Kit** (`kit/`) turns this metaphor into practice. It is the entry door for
curious newcomers: each **workshop** is a single HTML page, opened in a browser, with no
install, no account and no AI. The visitor builds a small simulation piece by piece,
guided by an optional tutorial, and discovers a systemic idea by watching it move.

The pivot workshop is the **Thermostat** of a studio flat (Figure 3), the first one
validated through the instance pipeline. Its screen has three parts:

- the **Maquette** — the flat itself, in 2D and with no numbers: a radiator, a wall
  thermostat, a window the visitor can open, snow outside;
- the **Synoptic** — the logic: generic blocks (Room, Wall, Heater, Thermostat) wired by
  typed ports, **orange for a flux** (heat) and **blue for information** (a temperature,
  a command); the graph is the single source of truth;
- the **Panel** and the **Curves** — instruments and plots that read or write the graph.

<div style="text-align:center"><img src="Screenshots/Screenshot-Kit_Thermostat.png" width="100%" alt="Figure 3 — Kit workshop: Thermostat"/></div>

*Figure 3 — Kit workshop "Thermostat" (step 5 of 5, "A cold snap"): the visitor opens
the window, and the loop Room → Thermostat → Heater brings the room back between 19 and
21 °C. Top: tutorial and scale model; bottom: the Synoptic, with heat fluxes in orange
and information in blue.*

The tutorial asks the visitor to *do* things — set the thermostat, open the window,
wait — and to watch the room recover. A negative feedback loop, an attractor,
homeostasis: the concepts are met by playing before they are named. The Map/Territory
distinction is **never stated**: the Panel shows only what its instruments measure, the
Maquette shows the rest, and the visitor finds the gap by playing. An "Under the hood"
view reveals afterwards the generic names of the pieces (Storage, Sink, Source,
Threshold) — the generic blocks the visitor has been handling all along. Storage and
Threshold are M2 GenericConcepts; Sink and Source are, so far, names of the Kit only.

Other workshops start from the Thermostat and change one thing: **Larsen** (a loop that
reinforces: microphone, amplifier, loudspeaker), **Sunflower** (a loop that tracks a
moving target), **Drinking bird** (a loop with no resting place: a relaxation
oscillator). They are still in the Kit's "airlock": a workshop becomes a poclet only
after it has gone through the instance pipeline. Whether newcomers actually notice what
the workshops are meant to show is to be observed in think-aloud sessions — an
application of the heuristics of §5.

---

### 4.4 Simulation Logic Today, and the Planned Engine

A caveat applies to every simulation in the gallery: **the simulation laws are
hard-coded**. In the TwoLegs pages, each page carries its own physics. In the Kit, the
laws are gathered in one table inside the JavaScript engine (`K.LAWS`), shown "under
the hood", but they are still code, written for this engine and absent from the
ontology. The engine is lumped, deterministic and fixed-step, and it can simulate only
an explicit subset of the M2 and M1 concepts (`kit/ENGINE_SCOPE.md`).

The risk is what the project calls the **electronic-piano syndrome**: the demo key plays
by itself, and gives the illusion of knowing how to play. A simulation that "plays" a
concept the engine does not really model teaches the wrong thing — an instance of the
illusion of explanatory depth (Rozenblit & Keil, 2002) and of blackboxing (Latour,
1999).

A worksite (WS-14, item SIM-13) plans a **simulation engine** under
`lib/simulation/ThreeLegs/`, in the spirit of tools such as MATLAB/Simulink or LTspice:
an explicit netlist, components whose laws are declared, one generic solver, probes
everywhere. Its vocabulary is that of bond graphs (Paynter): effort and flow, storage
(C), dissipation (R), inertia (I), sources of effort and of flow — a vocabulary shared by
thermal, electrical, mechanical and hydraulic systems. The laws would move into the
ontology, as an M1 extension ("Simulation Engine") plus the laws of each physical
domain, and the M0 instance would hold the netlist. The aim is that **the map becomes
executable**: the truth of a simulation lives in its M0 and M1 files, not in a page.
This is planned work, not a result. It is also the condition for free
experimentation: today, playing with the Synoptic remains a cage, limited to the
blocks and laws written for each workshop. With a generic engine, a KitCrafter could
craft a Kit from scratch — a predator–prey system, a prototype of artificial life —
specifying its simulation logic in the Synoptic.

---

### 4.5 Tools That Work on the Kit

The TscgTool instances turn the kit on itself. Both give
access to the corpus:

- **TscgOntologyExplorer** (Figure 4) — a desktop application (ElectronJS) to navigate
  the layers, inspect a node's properties and run predefined SPARQL queries.
- **TscgOntologyAPIServer** (Figure 5) — a local REST server (FastAPI, pyoxigraph)
  that exposes all four layers through SPARQL 1.1 and corpus-management endpoints, so
  that third-party tools can query the ontology without parsing it.

<div style="text-align:center"><img src="Screenshots/Screenshot-TscgOntologyExplorer.png" width="85%" alt="Figure 4 — TscgOntologyExplorer"/></div>

*Figure 4 — TscgOntologyExplorer: layer navigation, property inspector and SPARQL
queries.*

<div style="text-align:center"><img src="Screenshots/Screenshot-TscgOntologyAPIServer.png" width="85%" alt="Figure 5 — TscgOntologyAPIServer"/></div>

*Figure 5 — TscgOntologyAPIServer: the Swagger UI of the REST / SPARQL endpoints.*

---

### 4.6 Toward a Useful TSCG

A first attempt to make TSCG more pedagogical was the **UserGuide**
(`_00_UserGuide/UserGuide.md`): a non-technical journey for newcomers, from an everyday
system to a small poclet built together with an AI assistant, with a set of exercises
(logic gates, a capacitor, the Game of Life, a maze generator…). It now offers three
modes of use, the first with nothing to install and results that stay in the
conversation. It explains the method well, but it still asks the newcomer to model in the
abstract, through text, before anything can be seen or touched.

What actually opens the way toward a *useful* TSCG is the combination of three later
pieces:

- the **Compendium** (§6.5), which makes the whole kit navigable, level by level, for
  the reader it concerns;
- the **Kits** (§4.3), where a system is *built* in a node editor — in the lineage of
  visual programming environments such as Grasshopper for Rhino 3D or the Blueprints of
  Unreal Engine — and seen to work before its concepts are named;
- the recognition that the Kits need a **generic simulation engine** (§4.4), so that
  what a maquette shows is computed from declared laws rather than staged by a page.

None of the three is finished. Together they shift TSCG from a vocabulary to learn
toward a construction set to play with — which is what the LEGO Technic metaphor
promised from the start.
