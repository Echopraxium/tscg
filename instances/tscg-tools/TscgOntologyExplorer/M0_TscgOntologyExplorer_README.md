# TscgOntologyExplorer — README

**Type:** `m3:TscgTool`  
**Version:** 1.0.0  
**Domain:** TSCG (reflexive — TSCG models itself)  
**Author:** Echopraxium with the collaboration of Claude AI  
**Path:** `instances/tscg-tools/TscgOntologyExplorer/`  
**M0 Ontology:** `M0_TscgOntologyExplorer.jsonld`  

---

## Overview

TscgOntologyExplorer is a TSCG-dedicated ontology browser and explorer built with ElectronJS (vanilla JS, no React, no bundlers). It serves as a focused alternative to Protégé, designed specifically around the TSCG M3→M2→M1→M0 layer architecture.

The tool operates in two modes:

- **Browse mode** (default) — read-only navigation of any TSCG `.jsonld` ontology
- **Edit mode** — property editing with SHACL validation gate before any disk write

### Key differentiator: the Bootstrap Strange Loop

TscgOntologyExplorer can load and edit its own `M0_TscgOntologyExplorer.jsonld` specification in Edit mode. Each iteration of the tool can thus refine its own formal description, which then drives the next development cycle. This reflexive self-improvement loop is the TSCG TscgTool principle in action (Hofstadter Strange Loop).

---

## UI Layout

```
┌─────────────────┬──────────────────────┬───────────────────────────┐
│  Object         │  Property            │  [Description] [↕]        │
│  Explorer       │  Inspector           │                           │
│                 │                      │  NeighborLayer tab:       │
│  ▼ M2           │  ▼ Metadata          │  ┌──────────┐            │
│    ▶ Regulation │    label: …          │  │ M3 (↑)   │──────────► │
│    ▶ Homeostasis│    comment: …        │  └──────────┘            │
│    ▶ Emergence  │    version: …        │  ┌──────────┐            │
│    ▶ …          │  ▼ OntologyType      │  │ M1 (↓)   │──────────► │
│                 │    TscgTool          │  └──────────┘            │
│  [108 items]    │                      │                           │
└─────────────────┴──────────────────────┴───────────────────────────┘
     Left panel        Center panel              Right panel
  (Blender Outliner)  (Blender Properties)    (tabbed — 2 tabs)
```

### Left panel — Object Explorer

Tree of objects in the active ontology. Each node is selectable; selection feeds the center and right panels. Expand/collapse chevrons for nested structures. Style inspired by Blender's Outliner.

### Center panel — Property Inspector

Collapsible drawers for each property group. In **Browse mode** all fields are read-only. In **Edit mode** supported fields become form inputs.

| Drawer | Properties shown |
|--------|-----------------|
| `@context` | Namespace prefixes and short-key aliases |
| Metadata | `rdfs:label`, `rdfs:comment`, `dcterms:creator`, dates, `owl:versionInfo` |
| OntologyType | `m3:ontologyType`, `m1:domain` |
| Changelog | `m2:changelog` entries (rolling 3-entry view) |
| Imports | `owl:imports` list |
| Custom | All other properties not covered above |

### Right panel — Tabbed panel

Two tabs, inspired by TSCG simulation sidebars:

**Description** — label, comment, type, domain, version in human-readable format.

**Neighbor Layer (↕)** — adjacent TSCG layers shown as clickable links. Clicking a layer makes it the new active ontology in the Object Explorer.

```
Active layer  │  Neighbors shown
──────────────┼─────────────────────────────────────────
M3            │  M2 (below)
M2            │  M3 (above) · M1 CoreConcepts + extensions (below)
M1 extension  │  M2 (above) · M0 instances using this extension (below)
M0 instance   │  M1 domain extension (above)
```

Navigation history (Back / Forward) is maintained across all layer switches.

---

## Modes

### Browse mode (default)

- All ontology properties rendered as formatted, read-only fields
- Cross-layer navigation via Neighbor Layer tab
- No write access to disk

Entry points:
- Preconfigured quick-access buttons: **M3** · **M2** · **M1**
- File dialog: open any `.jsonld` from the local TSCG repository

### Edit mode *(not yet implemented)*

- Planned for a future version
- Supported properties become editable form fields
- On save attempt: pyshacl validation runs against `M0_Instances_Schema.shacl.ttl`
  - **Pass** → file written to disk, changelog entry auto-timestamped
  - **Fail** → validation report displayed inline, save blocked
- Unsaved changes indicated by a modified indicator in the title bar

**Supported editable properties (v1.0):**
- `rdfs:label`, `rdfs:comment`
- `owl:versionInfo`
- `m1:domain`
- `m2:changelog` (add/edit/remove entries, rolling 3-entry enforcement)

---

## Bootstrap Mechanism

The bootstrap Strange Loop operates as follows:

```
1. Open M0_TscgOntologyExplorer.jsonld in Edit mode
2. Identify a missing or underspecified feature
   (e.g., "add SPARQL query panel as a new Attractor")
3. Edit the M0 property in the Property Inspector
4. Trigger SHACL validation (automatic on save)
5. Save if valid → M0 updated → new authoritative specification
6. Implement the feature in the ElectronJS codebase
7. Return to step 1 for next iteration
```

This loop makes `M0_TscgOntologyExplorer.jsonld` both the **product** (formal specification) and the **subject** (data processed by the tool itself) — the TSCG reflexivity principle.

---

## Technology Stack

| Layer | Technology |
|-------|-----------|
| Runtime | ElectronJS (vanilla JS, no React/bundlers) |
| JSON-LD parsing | `jsonld` npm package |
| SHACL validation | `pyshacl` via `child_process` (Python subprocess) |
| UI theme | Vanilla HTML/CSS — dark theme consistent with TSCG tools suite |

---

## Repository Structure

```
instances/tscg-tools/TscgOntologyExplorer/
├── M0_TscgOntologyExplorer.jsonld     ← M0 specification (this instance)
├── M0_TscgOntologyExplorer_README.md  ← This file
├── package.json
├── main.js                          ← Electron main process
├── preload.js                       ← Context bridge (ipcRenderer)
├── renderer/
│   ├── index.html
│   ├── style.css                    ← Dark theme
│   └── renderer.js                  ← UI logic
├── core/
│   ├── OntologyLoader.js            ← JSON-LD load + parse
│   ├── GraphIndex.js                ← M3→M2→M1→M0 index builder
│   └── ShaclValidator.js            ← pyshacl subprocess wrapper
├── views/
│   ├── ObjectExplorer.js            ← Left panel tree
│   ├── PropertyInspector.js         ← Center panel drawers
│   ├── TabDescription.js            ← Right panel — Description tab
│   └── TabNeighborLayer.js          ← Right panel — Cross-layer nav
└── config/
    └── paths.json                   ← Preconfigured M3/M2/M1 paths
```

---

## Development Roadmap

| Phase | Features | Estimated effort |
|-------|----------|-----------------|
| MVP (v1.0) | Browse mode, 3-column layout, Neighbor Layer navigation | ~20h |
| v1.1 | Edit mode, SHACL gate, save pipeline, changelog auto-update | ~15h |
| v1.2 | Bootstrap loop UX, navigation history, cross-instance corpus view | ~10h |
| v2.0 | SPARQL query panel, D3.js force graph, side-by-side instance comparison | ~20h |

---

*Author: Echopraxium with the collaboration of Claude AI — 2026-05-15*
