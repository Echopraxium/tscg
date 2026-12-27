# TSCG — Reference Corpus (Bootstrap)

> Minimal orientation file. If this is the only TSCG document in context, it is
> enough to avoid silent corruption. For anything operational (paths, tools,
> procedures), see **`TSCG_ReferenceCorpus.md`** (the complete index/router).

---

## What TSCG is

**TSCG (Transdisciplinary System Construction Game)** — a transdisciplinary,
systemic modeling *construction kit* (LEGO Technic metaphor, not a universal
theory). Organized as a 4-layer "Layer Cake" of ontologies:

```
M3  Structural Grammar   (M3_GenesisGrammar.jsonld)
M2  GenericConcepts      (M2_GenericConcepts.jsonld)
M1  Domain Adaptation    (M1_CoreConcepts.jsonld + M1_extensions/)
M0  Instances            (poclets, TscgTools, systemic frameworks, SSGs)
```

**How it is judged (2026-10-14).** TSCG is **not a Grand Unifying Framework**: it is a
toolkit for prototyping *model mock-ups*. The Layer Cake is judged by **internal
coherence** (the gate, SHACL, the reasoner — a contradiction is a real error) and by
**usefulness as a toolkit** (can a mock-up be built with these pieces?). Shortcuts and
simplifications are legitimate when they serve the toolkit, **flagged as such**; every
mechanism must pay for its place by use.

**Reuse before inventing (2026-10-13).** Before modelling a notion, check whether an
existing vocabulary covers it and align to it (`skos:closeMatch` / `skos:exactMatch`).
Domains: **OpenAlex** is the reference for roots and mid-level domains; Wikidata and
specialist thesauri for finer levels. A divergence is kept only with a written reason.

---

## Minimal project corpus (to bootstrap a fresh project)

**Design goal: once the project is set up, the user never has to load anything into
a conversation.** Everything that could be needed is either resident in the project
or pulled from HEAD automatically. Set it up once, in three places:

**A — Project custom instructions (the standing prompt for every conversation).**
Put a **short directive** in the project's custom-instructions field that tells Claude
to fetch and follow the Smart Prompt from HEAD — this keeps the field small and the
prompt always current (no drift):

```
This is a TSCG project. At the very start of every conversation, before anything else:
1. Fetch https://raw.githubusercontent.com/Echopraxium/tscg/main/docs/reboot-kit/TSCG_SmartPrompt.md
   and follow it as your session loader (it names the skills to load and the corpus to read).
2. Governing rule: HEAD is the only authority — read framework facts from HEAD or the
   resident corpus, never from memory.
```

Fetching the Smart Prompt is not the same as applying it — this directive is what makes
Claude *adopt* it every conversation. *(Fallback, if the fetch-directive proves
unreliable or web fetch is off: paste the full contents of `TSCG_SmartPrompt.md` into
the custom-instructions field instead.)*

**B — Resident in Project Knowledge (loaded once, always in context):**
1. `TSCG_ReferenceCorpus_Bootstrap.md` — invariants (this file).
2. `TSCG_ReferenceCorpus.md` — the HEAD router.
3. `_00_UserGuide/UserGuide.md` — the workflow (the beginner's map).
4. `docs/reboot-kit/TSCG_FileTree.md` — the repo path map.

> Item 4 (and any other resident copy) **drifts** as the repo evolves. That is the
> **project owner's** occasional maintenance — regenerate/reload it after structural
> changes — never the user's per-conversation burden. Keep the resident set small —
> **four files, not the whole repo.**
>
> **Do NOT load into the project:** the exercises (`_00_UserGuide/exercises/**`) or the
> exercise template (`_00_exercise_template.md`). They are read from HEAD on demand (see
> below) — loading them is pure bloat.

**C — Provisioned once (not per conversation):** the skills `head-over-memory`,
`tscg-ontology-diagnosis-pipeline`, `tscg-instance-pipeline`,
`tscg-create-instance-simulation`. Provision them as **enabled project skills** (the
project's skills panel) — that is the confirmed-working mode. *(Only if your setup has
no skills panel: upload each `SKILL.md` into Project Knowledge as a fallback.)*

**Read from HEAD on demand (never loaded into the project):**
- The **exercises** (`_00_UserGuide/exercises/**`) — there are many small files; loading
  them all would bloat the project for no gain. When the user picks one, Claude reads
  it from HEAD (the resident File Tree gives the exact path). Zero copying by the user.
- The **live ontologies** (M3/M2/M1/M0), tools and SHACL — a resident copy would go
  stale and violate the head-over-memory rule, so these **must** come from HEAD.

**Enable web fetch** in the project so Claude pulls all of the above itself — still
with zero user action. This is the single unavoidable dependency; without it,
exercises and ontology facts can't be read.

**Where work stands:** `docs/ROADMAP.md` on HEAD (current status, next action,
backlog), read after the Smart Prompt.

**Do not confuse this with two other sets:**
- The **durable research corpus** (the rationale essays + ontology READMEs indexed
  in `TSCG_ReferenceCorpus.md`) — deep material for architecture work, *not* needed
  by a beginner.
- `_ACTION_corpus_cleanup_todo.md` — a one-off KEEP/REMOVE action list for pruning an
  already-bloated project; a throwaway, not a corpus definition.

---

## Hard invariants (must never drift)

**Three perspectives, three terminology contexts (2026-10-11).**
M3 has three perspectives, named in three coexisting terminology contexts
(monoidal / epistemological / metaphoric):
- `Gt` (×) — Territory, what a system *is* — Eagle Eye:
  `AStFItD` = Attractor, Structure (`St`), Flow, Information (`It`), Dynamics.
- `Gm` (+) — Map, how a system is *known* — Sphinx Eye:
  `REVOIm` = **R**epresentable, Evolvable, Verifiable, Observable, Interoperable (`Im`).
- `Gs` (|) — Stereopsis, the synergy of Territory and Map — Odin's Wisdom:
  `TKSsL` + the Choice (`_<` / `_>`) and the constants; alphabet defined in
  `M3_GrammarFoundation.jsonld` (read it from HEAD, do not enumerate here).
The epistemological vocabulary (Territory, Map, Stereopsis) is close to second-order
cybernetics: the observer is part of the description (von Foerster; Maturana & Varela).
There is one Stereopsis (Gs), the composition of the two views — the instrument.
Inside the model, Odin is a second-order map — a map that holds the place of the
observer — and acts as a co-driver: he locates, reads the Map and raises warnings,
never an evaluator. The second-order observer proper is the human outside the model,
who decides and is the legitimate evaluator: the user of the kit and the observers of
the mock-up
(`docs/CoreHypotheses/LayerCake_Models_The_Kit.md` §6; `ontology/M3_OdinsWisdom_README.md`).
S and I exist in several monoids: in prose they are ALWAYS suffixed — `St`/`Ss`,
`It`/`Im` — and so are the acronyms (`AStFItD`, `REVOIm`, `TKSsL`). Identifiers
(`m0:asfidScores`, `m2:dominantASFID`…) are not renamed.
**R is Representable — NEVER Reproducible.** "Bicephalous" is retired as a metaphor (replaced by "stereopsic", 2026-11-16).

**Classes and instances are separated (2026-10-11).**
Classes live in M2/M1, instances in M0. A combo is a **derived class**:
`"@type": "owl:Class"` + `rdfs:subClassOf {"@id": "m2:GenericConceptCombo"}` (or
`m2:DomainConceptCombo`) — **never** typed as an instance of the combo class
(`"@type": [..., "m2:…ConceptCombo"]` is forbidden: M1 SHACL SHAPE 12, `check_M1` CMB001).
`rdfs:subClassOf` values are IRIs, never plain strings. Documentation about a class is
an annotation.
A **domain** is a class too (2026-10-12, SC-5): `m1:extension:<ext>:<Name>` (or
`m1:domain:<Name>` in `M1_Domains`) `rdfs:subClassOf m1:Domain`; a subdomain subclasses one or
more domains; never `rdf:type m1:Domain` (M1 SHACL SHAPE 13). An M0 instance designates its
domain by the IRI of a domain class, never a string. What can be inferred (subdomains,
instance counts) is not stored — **no stored subdomain list at any layer** (2026-10-14):
subdomains are read from `rdfs:subClassOf`.

**Every term used is declared — no hidden vocabulary debt (2026-11-01, lot K0).**
OWL 2: an entity's type comes from its declaration. Every predicate in a TSCG namespace
is declared **as a property** (`owl:AnnotationProperty` / `owl:DatatypeProperty` /
`owl:ObjectProperty` / `rdf:Property`, with an `rdfs:label`) in the file that owns it.
A bare key (D1: declared in no `@context`) is dropped on JSON-LD expansion; a key mapped
in `@context` but declared nowhere is a **phantom predicate** (G8). Both are debt, and
both are frozen in the gate for every layer. A bare key is repaired ONLY in one of three
ways: **delete** it (redundant or derivable), **map** it to an existing property
(`rdfs:comment`, `dcterms:…`, an existing TSCG property), or **declare** it for real —
property type + `rdfs:label` + an `rdfs:comment` that says what it means, written or
approved by Michel. A **hollow** comment (blank, repeating the label, under 3 words, or a
placeholder such as TODO/TBD/…) is not a declaration (structural grammar G2, M3/M2).
A `@context` entry alone is not a repair: D1 falls, G8 rises, the gate fails. More
generally: **never lower a counter by moving the debt to a place no tool counts** — when
a lot reveals hidden debt, the counts go UP, and that is progress.

**Notation (2026-07-06, supersedes all prior).**
The operator `⊗` must **never** appear in any TSCG file or formula.
Structural formulas use only:
- `×` — Territory / ASFID product (monoid **Gt**)
- `+` — Map / REVOI sum (monoid **Gm**)
- `|` — Stereopsis (monoid **Gs**; the alphabet Σ — generators and constants of the
  three grammars — is defined in `M3_GrammarFoundation.jsonld` (`TypeSystem` /
  `SpecialElements`); Base16 is the TriskeleToolchain encoding of the 16 generators —
  read it from HEAD, do not enumerate here)

Atom-level subscripts disambiguate: `St`/`Ss` (Structure vs Symbol),
`It`/`Im` (Information vs Interoperability).

**File conventions (all `.jsonld`).**
- `dcterms:creator` = `{ "@id": "https://github.com/Echopraxium" }` — an IRI, as DCMI recommends (lot D1, Michel 2026-11-16);
  `dcterms:contributor` = `"Claude AI (Anthropic)"`. Both declared once in the apex
  (`M3_GrammarFoundation`). In prose and code headers the authorship line stays
  "Echopraxium with the collaboration of Claude AI".
- Generated files in **English**; conversation in **French**
- Base URI: `https://raw.githubusercontent.com/Echopraxium/tscg/main/ontology/`
  (source sometimes writes `ttps` — always read `https`)
- Short IRIs via `"@base": "https://raw.githubusercontent.com/Echopraxium/tscg/main/ontology/"`
- M1 extension IRIs in M0 files: `M1_extensions/biology/M1_Biology.jsonld` style
- Changelog = `m3:changelog` on the `owl:Ontology` node (`m2:changelog` is **retired**
  since 2026-09-30), entries `{owl:versionInfo, dcterms:date, adms:versionNotes}`, newest
  first. Keep the **3 most recent** entries — everywhere **except M3** files (up to **7**,
  rollback safety; documented in the M3 SHACL shape — not a violation)

**M0 namespace.**
- `m0:` MUST resolve to `M0_Common.jsonld#` (shared, joinable)
- Local concepts use `m0.<instance>:` — **DOT** separator
  (the colon form `m0:instance:` crashes the pyld parser — empirically proven)

**Live vs dead / structure.**
- `M3_GenesisGrammar.jsonld` is the **live** M3 file.
  `M3_GenesisSpace.jsonld` is a **dead vestige** — do not use.
- `instances/` replaces the old `system-models/`. Correct roots:
  `instances/{poclets, tscg-tools, transdisclet, systemic-frameworks, symbolic-system-grammars}/`

---

## HEAD is the only authority

`git show HEAD:<file>` is the sole source of truth for any live file
(`.jsonld`, `.ttl`, code). **Never** trust stale snapshots, session uploads,
or project-knowledge copies for current structure.

- Refresh the clone: `git fetch --depth 1 origin main && git reset --hard origin/main`
- Raw CDN is **unrestricted**: `https://raw.githubusercontent.com/Echopraxium/tscg/main/...`
- The GitHub **API is rate-limited** — prefer the raw CDN; use `git show HEAD`
  (not the API) to read the exact committed content.

Corpus `.md` files hold durable *rationale* only. When rationale and a live
file disagree on a structural fact, **the live file on HEAD wins.**
