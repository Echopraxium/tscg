# Querying the Wells Fargo Case Study with SPARQL

**Author**: Echopraxium with the collaboration of Claude AI — 2026-11-29 (revised 2026-12-05)
**Folder**: `instances/case-studies/WellsFargo/query_app_sample/`
**For**: Têi Brown, architect of AEGIS, who proposed this use case, and anyone who wants to query a TSCG
maquette without reading JSON-LD by hand.

This folder holds a small Python program that asks SPARQL questions to the TSCG
**Case Study "Wells Fargo — metric capture"** (`../M0_WellsFargo.jsonld`), through
**TscgOntologyAPIServer**, the REST/SPARQL server of the TSCG repository — or, with
`--local`, without any server (RDFLib in-process), to reproduce the results independently.

TSCG and AEGIS are separate projects: crediting Têi Brown for proposing this case
implies no integration, endorsement or transfer of rights between them.

| File | Role |
|---|---|
| `wellsfargo_sparql_sample.py` | Loads the Case Study into the server, runs 6 SPARQL queries + 1 ASK, prints the results |
| `requirements.txt` | Python dependencies of the sample (`requests`; `rdflib` for `--local` only) |
| `README.md` | This guide |

---

## 1. What you are going to query

The Case Study is a **maquette** (a scale model, not a history) of the Wells Fargo
sales-quota scandal, used as a stereotype of **metric capture** — a measure becomes a
target, and the agents who are measured start producing the measure (Goodhart's law,
1975; Campbell's law, 1976). It is written in JSON-LD, i.e. RDF: every statement is a
triple that SPARQL can query.

What the file contains (see also `../M0_WellsFargo_README.md`):

- **15 components**, each typed by the TSCG concept it instantiates — e.g. *Management* is
  an `m2:Observer` and an `m2:Regulation`, the *cross-sell goal* an `m2:Threshold`, the
  *reported account count* an `m2:Signal`, the *customer survey channel* an `m2:Channel`;
- **6 ordered phases** (objective → pressure → local gaming → lock-in → rupture → external
  correction);
- two relations that state the pattern itself: *Management* `m2:implementsProcess`
  *Reporting workflow* and `m2:generates` *Picture of performance* (an `m2:Pattern`);
- the public **sources** (U.S. Department of Justice, AP/NPR).

The sample also loads the TSCG **M2 GenericConcepts** (`ontology/M2_GenericConcepts.jsonld`)
and **M1 CoreConcepts** (`ontology/M1_CoreConcepts.jsonld`), so that one query can join the
Case Study with the generic layers it rests on. (M1 since 2026-12-17: Agent and Bifurcation
moved from M2 to M1 on 2026-12-10/11, and query 5 would otherwise drop them silently.)

---

## 2. Prerequisites

- **Git**, to clone the repository.
- **Python 3.10 or newer** (`python --version`). The commands below write `python`:
  on **macOS** (and some Linux distributions) that command often does not exist — type
  `python3` instead; on Windows, `py` or `python` as installed.
- No database to install: the server embeds its own RDF store (pyoxigraph).

### 2.1 Get the repository

```bash
git clone https://github.com/Echopraxium/tscg.git
cd tscg
```

All the commands below are run **from the root of this clone**.

### 2.2 (Recommended) a virtual environment

```bash
python -m venv .venv
# Windows:      .venv\Scripts\activate
# macOS/Linux:  source .venv/bin/activate
```

### 2.3 Install the server and the sample dependencies

```bash
python -m pip install -r instances/tscg-tools/TscgOntologyAPIServer/src/requirements.txt
python -m pip install -r instances/case-studies/WellsFargo/query_app_sample/requirements.txt
```

The first file installs the server (FastAPI, uvicorn, pyoxigraph, rdflib, pydantic,
requests, plus pytest/httpx for its own test suite); the second only adds `requests`,
which is already there after the first.

---

## 3. Start the server

Open a **first terminal**, at the root of the clone:

```bash
python instances/tscg-tools/TscgOntologyAPIServer/src/tscg_api_server.py --port 8000
```

You should see:

```
[api] TscgStore: in-memory  (pass --store-path <file.oxg> for persistence)
[api] TscgOntologyAPIServer v1.1.0 → http://127.0.0.1:8000
[api] Swagger UI → http://127.0.0.1:8000/docs
```

Leave it running. Without `--store-path` the store is **in memory**: it starts empty and
is lost when you stop the server (Ctrl+C) — exactly what a sample needs.

> Windows users: the repository also has `_00_start_server.bat` in the server folder, but it
> is configured for the author's machine (fixed `ONTOLOGY_DIR`, persistent store in
> `%APPDATA%`). Use the `python` command above instead.

---

## 4. Run the sample

In a **second terminal**, at the root of the clone (virtual environment activated if you
made one):

```bash
python instances/case-studies/WellsFargo/query_app_sample/wellsfargo_sparql_sample.py
```

Options: `--host` (default `127.0.0.1`) and `--port` (default `8000`).

**Without the server** — same files, one named graph per file, same queries, run with
RDFLib in your own Python process (`python -m pip install rdflib`):

```bash
python instances/case-studies/WellsFargo/query_app_sample/wellsfargo_sparql_sample.py --local
```

**Against a fixed revision** — `raw.githubusercontent.com` caches `main` for a few
minutes; to reproduce against a pinned commit, take the script at that commit and pass
the same hash to `--rev` (the ontology files are then read at that commit too):

```bash
python wellsfargo_sparql_sample.py --local --rev <commit-hash>
```

`--local` also works with **the script alone**, outside a clone of the repository: it
then reads the three files from the public GitHub repository (network needed).

The two modes must print the same table, headers included (only the graph names in the
"Loaded …" lines differ: `file:///…` in local mode).
If they do not, that is a finding worth reporting.

### Expected output (abridged)

```
Server http://127.0.0.1:8000: ok, 0 graph(s) already loaded

Loaded M0_WellsFargo.jsonld: 265 triples -> graph <.../instances/case-studies/WellsFargo/M0_WellsFargo.jsonld>
Loaded M2_GenericConcepts.jsonld: 3038 triples -> graph <.../ontology/M2_GenericConcepts.jsonld>
Loaded M1_CoreConcepts.jsonld: 881 triples -> graph <.../ontology/M1_CoreConcepts.jsonld>

1. The Case Study itself (type and domains)
   ?label                                                         ?type         ?domains
   Wells Fargo sales-quota scandal — metric capture (Case Study)  m3:CaseStudy  Economics / Cybernetics / Management

2. The components of the maquette and the TSCG concepts they instantiate
   Branch employees                  Agent
   Cross-sell sales goal             Threshold
   Customer survey channel           Channel
   Management                        Observer
   Management                        Regulation
   Picture of performance            Pattern
   ...

3. The trajectory: the six phases, in order
   1      1. Objective            from 1998    Management adopts a volume-based cross-sell strategy; ...
   ...
   6      6. External correction  2016–2020    Regulators and courts impose the correction ...

4. m2:implementsProcess / m2:generates, at both layers: the M2 rule and its M0 instance
   M2 (GenericConcepts)  Observer     generates          Pattern (Recognition / Reuse)
   M2 (GenericConcepts)  Observer     implementsProcess  Workflow
   M0 (Case Study)       Management   generates          Picture of performance
   M0 (Case Study)       Management   implementsProcess  Reporting workflow
   ...

5. Cross-graph: the structural-grammar formula of each concept used (from M2 and M1)
   M1     Agent          Fm2(System, Role)
   M1     Inertia        Fm2(Storage, Entropy)
   ...
   M2     Observer       It × A | O + Im | K
   M2     Signal         It × F | Ss | T
   M2     Workflow       St × D × F | R + V
   ...

6. The public sources of the Case Study
   https://www.justice.gov/...

7. ASK: is the customer survey channel an m2:Channel? -> True
```

The triple counts and formulas are those of the repository on 2026-12-17; they change as
the ontology evolves — the repository is the authority, not this README.

---

## 5. Read the queries — and write your own

The queries are plain strings in `QUERIES` at the top of `wellsfargo_sparql_sample.py`;
edit one, rerun, and see. Three things to know:

1. **One file = one named graph.** `POST /corpus/load` puts each file in its own named
   graph, so every query wraps its patterns in `GRAPH ?g { ... }`. A query without it
   looks at the (empty) default graph and returns nothing.
2. **Cross-graph joins** use two `GRAPH` blocks — query 5 takes the components from the
   Case Study graph and their formulas from the M2 graph.
3. **Prefixes**: the sample declares them once (`PREFIXES`). The Case Study's own terms
   use `wf:` (its namespace ends with `M0_WellsFargo.jsonld#`), e.g. `wf:Phase`,
   `wf:CustomerSurveyChannel`.
4. **Scope of `?g`.** `GRAPH ?g { ... }` binds `?g`, but in SPARQL 1.1 `?g` is not yet in
   scope *inside* that group. A `BIND` that reads `?g` goes **after** the closing brace —
   see query 4. Placed inside, Oxigraph (the server) still fills it, but RDFLib, which
   follows the specification, leaves it unbound. (Found by Têi Brown, 2026-12-05.)

### Try it in the browser

With the server running, open **http://127.0.0.1:8000/docs** (Swagger UI), unfold
`POST /corpus/sparql`, click *Try it out* and paste a body such as:

```json
{ "query": "PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#> SELECT ?label WHERE { GRAPH ?g { ?s rdfs:label ?label } } LIMIT 20" }
```

(The files must have been loaded first — run the sample once, or call `POST /corpus/load`
with `{"file_path": "<absolute path to M0_WellsFargo.jsonld>"}`.)

### The same calls without the sample

```bash
curl -s -X POST http://127.0.0.1:8000/corpus/load -H "Content-Type: application/json" \
     -d "{\"file_path\": \"$(pwd)/instances/case-studies/WellsFargo/M0_WellsFargo.jsonld\"}"
curl -s -X POST http://127.0.0.1:8000/corpus/sparql -H "Content-Type: application/json" \
     -d '{"query": "ASK { GRAPH ?g { ?s ?p ?o } }"}'
```

Other endpoints (`/corpus/list`, `/corpus/layers`, `/corpus/export`, …) are listed in the
Swagger UI and in `instances/tscg-tools/TscgOntologyAPIServer/M0_TscgOntologyAPIServer_README.md`.

---

## 6. Troubleshooting

| Symptom | Cause / fix |
|---|---|
| `TscgOntologyAPIServer is not reachable at http://127.0.0.1:8000` | The server is not running, or on another port: start it (§3) or pass `--port`. |
| The server stops with *address already in use* | Port 8000 is taken (often another server instance, e.g. TscgOntologyExplorer). Start this one with `--port 8001` and run the sample with `--port 8001`. |
| `file not found: .../M0_WellsFargo.jsonld` | The sample finds the files relative to its own location: run it from a clone of the TSCG repository, without moving it out of `query_app_sample/`. |
| `'python' is not recognized` / `command not found: python` | Use `python3` (macOS, some Linux) or `py` (Windows). |
| `ModuleNotFoundError: requests` (or `fastapi`, `pyoxigraph`) | The dependencies are installed in another Python: activate the virtual environment, or use `python -m pip install ...` with the same `python` you run the scripts with. |
| A column is empty in `--local` mode but filled through the server | A `BIND` reading `?g` written inside `GRAPH ?g { ... }`: move it after the brace (§5, point 4). |
| A query returns `(no result)` | Missing `GRAPH ?g { ... }` (see §5), or a prefix typo: an unknown IRI simply matches nothing. |

---

## 7. Where to go next

- `../M0_WellsFargo_README.md` — the Case Study in prose (components, trajectory, Reality Check).
- `../static/M0_WellsFargo.html` — the interactive simulation (open it in a browser), also on
  the TSCG gallery: https://echopraxium.github.io/tscg/instances/simulation_gallery.html
- `../M0_WellsFargo_analysis.md` — why this event was modelled this way.
