## 6. Validation and Tooling

### 6.1 Well Built, Not Good

Section 5 removed every judgement of quality from the model. What remains for the
tools is the other question: is the kit **well built**? Does each file say what its
layer's grammar allows, does every term it uses exist, is the graph logically
consistent? These questions have answers a program can compute, and a program can
fail on them. TSCG answers them with three instruments — two planes of checks, one
grammar per layer, and an acceptance gate — and makes the result visible in a
generated site, the Compendium.

---

### 6.2 Two Planes of Checks

| Plane | Reads | Sees |
|---|---|---|
| **Document** | the JSON as written | bare keys, `@vocab`, changelog form, strict JSON-LD expansion |
| **Graph** | the expanded RDF | what really reaches the triples: SHACL grammars, cross-file checks, OWL consistency |

The two planes are needed because they miss different things. A JSON key that is not
declared in any vocabulary — a **bare key** — is silently dropped when JSON-LD is
expanded into RDF: no SHACL shape and no reasoner can ever see it. A file can thus be
perfectly valid as a graph while a large part of what its author wrote never reaches the graph.
Bare keys were the largest single debt of the corpus, and they stayed invisible to every
graph-level tool until the document plane measured them (§7.3).

---

### 6.3 One Grammar per Layer

Each layer is checked against a **SHACL grammar** extracted from its own rules:

| Layer | Grammar |
|---|---|
| M3, M2 | structural grammar shared by the two upper layers (`grammars/M3_Structural_Schema_shacl.ttl`) |
| M2 | the M2 formula parser (`check-M2/check_M2.py`, grammar `grammars/M2_formula_notation.ebnf`, alphabet and marks read from M3): tokens, typing per grammar, marks of `**`; gate section M2_FORMULAS |
| M1 | M1 schema: domains, CoreConcepts, combos (`check-M1/…`) |
| M0 | instance schema (`check-M0/…`) |

A separate EBNF grammar defines the notation of Fm2 signatures. The ontologies have
been **brought closer to their grammars** lot by lot — what still violates them is
frozen as measured debt (§6.4) — and the work of formalising each Mn
grammar further is a worksite of its own (WS-11). A grammar can *reject* a file: it is
a falsifiable statement about the corpus, not a description of it.

---

### 6.4 The GATE

Every lot is checked by the acceptance gate, `ontology/toolchain/run_all_layers.py`,
before it is pushed to `main`. The rule is kept by the author's discipline, not by the
repository: no automated check on GitHub runs the gate, and the repository hooks only
check authorship. Its workflow:

1. **Per-layer checks, M3 → M0.** For each layer, the document plane and the graph
   plane run (errors, warnings, SHACL violations, broken down by code).
2. **Path check.** File and folder names are checked for case defects that are
   invisible on Windows and broken on GitHub (`PATH_CHECK`).
3. **Reasoner.** The OWL reasoner Pellet (Sirin et al., 2007; via Owlready2 — Lamy,
   2017) runs by itself on every ontology file changed since `origin/main`, and with
   `--reasoner` on every M0 instance as well; a changed file that is not consistent
   fails the gate.
4. **Comparison with the golden values.** Every count is compared with a frozen
   reference (`golden_values.json`), and the match must be **exact**.
5. **Verdict.** `GATE: PASS` or `GATE: FAIL`. Only a pass is pushed.

The fourth step is the unusual one. The corpus is not defect-free, and a binary
"conforms / does not conform" gate would have been red every day — and therefore
ignored. So each defect family is a **frozen counter**: it may be non-zero, it may not
move by accident. A count that rises is a regression. A count that *falls* is red too:
either a deliberate repair — then the reference is lowered on purpose, with the reason
recorded — or, far more often, a check that has stopped biting: a shape that lost its
target, a file that was skipped. A silently shrinking error count looks like progress
and is the most dangerous signal in the repository. The count is a **thermometer of the
debt, not a traffic light**.

In practice the AI prepares a lot as patches, the author applies them on his machine,
runs the gate with the reasoner, and pushes only on a pass. Repository hooks refuse a
commit that breaks the authorship rules; nothing yet refuses a push that fails the gate
(§7.5).

---

### 6.5 The Compendium

The repository holds well over a thousand files. Nobody — newcomer or author — can hold
them in mind. The **Compendium** is a generated, read-only view of the whole toolkit,
published at `https://echopraxium.github.io/tscg/` (Figure 6).

- **Generated, never edited.** A GitHub Actions workflow rebuilds and redeploys it on
  **every push to `main`**. It stores no framework fact of its own: it renders what is
  in the repository at that commit — file classifications, the instances and their
  facets, the debt measurements, the worksite registry. Regenerated, it is fresh; there
  is no second copy to rot.
- **Filtered by audience.** A selector applies the **Audience** facet (§2.7): each
  entry declares the levels it is meant for, and the reader picks a level — **KitUser**
  (exploring maquettes), **KitCrafter** (building them) or **KitArchitect**
  (architecture, workflows, tools). A KitUser sees the fewest entries, a KitArchitect
  the most; the offset is the progressive disclosure.
- **Organised by rubric**: understand the kit, project management, instances and
  simulations, epistemology, the layers M3–M0, gate and tooling, guides — with a global
  search and a link to the simulation gallery.

<div style="text-align:center"><img src="Screenshots/Screenshot-Compendium.png" width="80%" alt="Figure 6 — TSCG Compendium, home page"/></div>

*Figure 6 — The TSCG Compendium (home page, KitArchitect level).*

Three KitArchitect views make the state of the kit itself inspectable:

**The SemWeb Vocabularies mini Atlas** (Figure 7) maps the standard vocabularies TSCG
builds on and how they relate, in support of the "reuse before inventing" rule (§2.8).

<div style="text-align:center"><img src="Screenshots/Screenshot-Compendium_KitArchitect_SemWeb_VocabMap.png" width="60%" alt="Figure 7 — SemWeb Vocabularies mini Atlas"/></div>

*Figure 7 — SemWeb Vocabularies mini Atlas (Compendium); a dot marks a vocabulary used
in TSCG files.*

**The LayerCake Health Map** (Figure 8) draws the measured debt on the Layer Cake seen
from above: M3 at the centre, M0 on the periphery, one hexagonal cell per node, one
meta-hexagon per cluster (the three grammars and the apex in M3, the families in M2,
the domains in M1, the instances in M0). Cells keep a stable place from one snapshot to
the next, so a repaired node turns green where it stands.

<div style="text-align:center"><img src="Screenshots/Screenshot-Compendium_KitArchitect_HealthMap.png" width="80%" alt="Figure 8 — LayerCake Health Map"/></div>

*Figure 8 — LayerCake Health Map: the Layer Cake seen from above (M3 at the centre, M0
on the periphery), one hex cell per node. Green: no finding; magenta: measured, frozen
technical debt; orange: bare-key backlog only; red: node invisible or misread by the
tools because of a file-level defect. Snapshot of November 2026.*

**The worksites dependency graph** (Figure 9). Debt is repaired in **worksites**, each
registered in a `worksite.yaml` with its items, status and priority, and its declared
dependencies on other worksites (hard, soft, or batched on the same files). The graph is
generated from those files and its integrity (unknown worksite, cycle) is checked by the
same workflow that builds the Compendium.

<div style="text-align:center"><img src="Screenshots/Screenshot-Compendium_KitArchitect_WS_DependencyGraph.png" width="80%" alt="Figure 9 — Worksites dependency graph"/></div>

*Figure 9 — Worksites dependency graph, generated from `worksite.yaml` (field
`depends_on`) at HEAD e9823c4.*

---

### 6.6 What the Tools Do Not Do

The checks establish that the kit is well formed and logically consistent — nothing
more. A consistent ontology can be wrong about every system it describes, and grammars
extracted from the corpus partly encode its own habits (§5.2). The gate raises a verdict;
the author decides. The tools' value is that they **can fail**, visibly, in the
Compendium.
