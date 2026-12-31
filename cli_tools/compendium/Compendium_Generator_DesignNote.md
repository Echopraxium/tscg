# TSCG Compendium — generator design note

**Status:** draft for review (KitArchitect) · **Author:** Echopraxium with the collaboration of Claude AI

> **Implementation status (2026-10-19).** The build classifies files by the
> convention **RULES** of `annotate_compendium.py` only; it does not read in-file
> `@tscg` blocks, and no file on HEAD carries one. Where this note says a value
> comes "from the `@tscg` block" or "from the `tscg-*` annotation", read "from the
> RULES". Reading in-file blocks is **deferred**: it pays for itself only once
> per-file exceptions number in the dozens (a handful are rules today). The design
> below is kept as written.

## 1. What it is, and the one rule

The Compendium is a **generated, read-mostly** view of the whole toolkit — not a
hand-edited wiki. Its purpose: turn "1764 files nobody can hold in their head"
into a map navigable by *rubric* and filtered by *audience*, so a newcomer meets
only what concerns them.

The governing rule is head-over-memory applied to the interface: **the Compendium
stores no framework facts of its own.** It renders what already lives on HEAD —
the `@tscg` annotation blocks in the files, and the `m3:Audience` facet on the
instances. Regenerate and it is fresh; there is no second copy to rot.

## 2. Two axes (already in the files)

- **section** — the navigation, derived from each file's `tscg-kind`
  (+ path). Michel's rubrics: *Projets en cours · Instances & simulations ·
  Outils Gate & tooling · Couches M3–M0 · Épistémologie · Guides & modèles*.
- **audience** — the filter, the closed set `KitUser / KitCrafter / KitArchitect`.
  For files it comes from the `tscg-audience` annotation; for instances from the
  `m3:hasFacetValue` facet (WS-12), with the type-default as fallback.

An entry is visible to a reader when the reader's level is in the entry's
`audience`. KitUser therefore sees the fewest entries, KitArchitect the most —
that offset *is* the progressive disclosure.

## 3. Data flow

```
   HEAD (the repo)
     ├─ files classified by RULES (*)     ─┐
     └─ M0 instances carrying m3:Audience ─┤
                                           ▼
            build step  →  compendium_data.json   (path, title, section, kind, audience[], status)
                                           ▼
            static site (index.html + data)  →  GitHub Pages  →  public URL
```

The build step is two small scripts, both already prototyped:
`annotate_compendium.py` (writes/refreshes the `@tscg` blocks) and the
data-collector (walks the blocks + facets → `compendium_data.json`).

(*) As implemented, the data-collector applies the RULES and the facets; the
`@tscg` blocks are not read (see *Implementation status* at the top).

## 4. Page structure

- **Header / hero:** the audience *lens* — a three-level control (KitUser →
  KitCrafter → KitArchitect) with a live count ("KitUser voit 238 des 690").
  The lens is the hero because progressive disclosure is the core idea.
- **Rubric rail:** the six sections as filters, each with a live count that
  responds to the lens.
- **Search:** across every view (each tab + Terminology): titles, paths, terms and visible
  page text, matched at the start of a word (case-insensitive). Occurrences are highlighted;
  the search box shows "i / N" with previous/next (Enter / Shift+Enter) and moves between
  views; if the current view has none, it jumps to the first view that has one. Tab badges
  show the occurrences per view. No full-text index of document contents (titles and paths only).
- **Entry rows:** title (links to the file on HEAD), path, `kind` + `status`,
  and a compact who-can-see indicator. Not identical cards — a scannable list.

## 5. Build & deployment

- **Static hosting, dynamic behavior.** The site is plain HTML/CSS/JS served from
  **GitHub Pages** — one public URL, zero install for the KitUser (the whole
  democratization point). The interactivity (filter, lens, search) is client-side
  JS; no server, no runtime fetch of HEAD.
- **Freshness by rebuild, not by runtime.** A **GitHub Action** on push
  regenerates `compendium_data.json` and redeploys. Always fresh, never a stale
  copy — the same discipline as the WS-12 `AUD-template` lot (fix it at the
  source, never re-do by hand).
- The repo already has the seed: `index.html`, `styles.css`, `.nojekyll`,
  `cli_tools/generate_index-html/`, and `echopraxium.github.io/tscg`.

## 6. MVP scope vs deferred

**In the MVP (this pass):** the real 690-entry index, the audience lens, the six
rubrics, search, links to HEAD, light/dark. It reads the actual classification —
it is browsable today.

**Deferred (next passes):**
- Human titles + one-line descriptions per entry (read from each file's README /
  first heading), replacing the filename-derived titles.
- Embedding the playable simulations inline for the KitUser view.
- Vulgarized renderings of the epistemology essays for KitUser (the file stays
  architect-level; the User view is a generated summary).
- The GitHub Action wiring.

## 7. Open questions for the KitArchitect

1. Rubric names — keep these six, or split/rename (e.g. a distinct
   "Simulations" rubric separate from "Instances")?
2. Default audience on first load — KitUser (most inviting) confirmed?
3. Do KitArchitect-only entries stay hidden from lower levels, or shown greyed
   ("exists, not for you yet")?

## 8. LayerCake Health tab (added 2026-10-06)

A rubric **"LayerCake Health"**, visible to **KitArchitect** only, shows the LayerCake
Health Map (`ontology/toolchain/tscg_layercake_health_map.py`). Same rule as the rest
of the Compendium: nothing is stored, the map is **regenerated at every build** from
the checked-out HEAD (`run_health_map()` → `dist/layercake_health_map.svg`, written via
a temp dir, never into the source tree) and embedded with an `<object>` so its hover
tooltips work. If the generation fails, the build still succeeds and the tab says
**"map unavailable: <reason>"** — an absent map is never presented as a healthy one.
`pages.yml` installs `ontology/toolchain/requirements.txt` for it (no Playwright: SVG
only). Dated snapshots stay committed in `ontology/docs/_01_Worksite/LayerCakeHealthMap/`
as the progress record.

## 9. Idea crates (added 2026-10-22)

The **Project management** rubric (KitArchitect only) gains a group **"Idea crates
(SerendipCrates)"**, listing the crates of `_03_SerendipCrates/` — project ideas set
aside before any formalisation (rules in that folder's `README.md`). One row per crate,
linking to its `CRATE.md` label, with the crate status (`sealed`, `open`, `graduated`,
`abandoned`) read from the label at every build. A crate without a readable status shows
as `unlabelled`. The folder is excluded from the general classifier (`annotate_compendium.py`),
like `_02_housekeeping/`, so crate HandOvers are not mistaken for worksite HandOvers.

## 10. Logical folders in the document tabs (added 2026-10-22)

The document tabs were flat lists (Project management alone held 77 rows). Each
document now gets a **logical folder**, computed at build time from
`cli_tools/compendium/compendium_folders.yaml` — a table of ordered rules per tab
(regex on the repo-relative path → folder, `/` for sub-folders, `{name}` from a named
group). **Nothing on disk moves.** Folders render as collapsible groups with a count;
a search opens every folder holding a match; the open/closed state survives
re-renders. Rule options: `open` (open by default), `newest` (dated paths, newest
first), `versions` (same file name = versions of one file: newest shown, older folded).

Project management, for instance: registry & maps · sub-worksites (one folder per SC,
their HandOvers included) · HandOvers per WS · RemainingWork graph versions ·
worksites per WS · instance worksites · housekeeping · idea crates.

A tab absent from the YAML stays flat; a missing YAML leaves every tab flat (warning);
a bad regex stops the build with the rule named. PyYAML is listed in
`ontology/toolchain/requirements.txt`, which `pages.yml` installs.


Tab order (2026-10-22): **Project management** is the 2nd tab, right after "Understand the kit" (KitArchitect only).

## 11. Semweb vocabularies tab (added 2026-11-16, WS-15 SF-7)

A rubric **"Semweb vocabularies: overview"**, visible to **KitArchitect** only (just
before LayerCake Health), embeds the *SemWeb Vocabularies mini Atlas*: twelve starter
vocabularies (RDF, RDFS, OWL, XSD, SHACL, SKOS, DCTerms, PROV-O, DCAT, ADMS, FOAF,
schema.org), the domain each covers and how they build on, reuse or overlap each other.
It serves the "reuse before inventing" rule: check an existing vocabulary before
modelling a notion. The tab also links the reference catalogues (LOV, prefix.cc) and
each atlas sheet links its specification.

The page is a self-contained HTML file on HEAD, `docs/semweb/SemwebVocabularies_Atlas.html`;
`copy_semweb_atlas()` copies it as-is to `dist/semweb_vocabularies.html` at every build
and the tab shows it in an `<iframe>` with `?theme=dark` (the atlas honours
`?theme=dark|light`). Two tabs since 2026-11-16 (Michel): **Map** (the diagram, full
width; a box opens its sheet) and **Vocabularies** (the sheet, with a picker of the 12
vocabularies). The atlas posts its height to the Compendium (`postMessage`), and the frame
takes it: only the page scrolls, never the frame. It is not a generated view: its content is hand-written reference
material about vocabularies external to TSCG. Its "used in TSCG" marks are a dated
measurement (namespaces searched in the live `.jsonld`/`.ttl` files), stated as such in the
page footer. A missing file never breaks the build: the tab says **"Semweb atlas
unavailable"** with the expected path. The HTML file is not classified by the folder
rules, so it is not listed a second time in a document tab.

## 12. M2 Concepts tab (added 2026-12-31)

A rubric **"M2 Concepts"**, visible to **KitArchitect** only (right after *The M3–M0
layers*), shows the diagram of the GenericConcepts by family: subclasses, compositions,
contracts. `run_m2_diagram()` runs `ontology/toolchain/m2_concepts_diagram.py` at every build,
hence after each push (`pages.yml`), and writes `dist/TSCG_M2_GenericConcepts.svg`. The layout
is by hand: a new concept without a free slot stops the generator, and the tab says
**"unavailable"** with what to add; the rest of the site is not affected.

Header (same date): a link **"Zenodo preprint"** under "TSCG on GitHub", on the DOI of all
versions (10.5281/zenodo.18471859).
