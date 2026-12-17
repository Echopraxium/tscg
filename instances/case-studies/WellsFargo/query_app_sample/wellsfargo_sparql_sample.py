#!/usr/bin/env python3
"""
wellsfargo_sparql_sample.py
===========================
SPARQL queries on the TSCG Case Study "Wells Fargo — metric capture"
(M0_WellsFargo.jsonld), through the TscgOntologyAPIServer REST API.

Two modes:
  * server (default): through TscgOntologyAPIServer, as described below;
  * --local: no server — the same files and queries with RDFLib, in-process
    (python -m pip install rdflib). Useful to reproduce the results independently.
    Inside a clone it reads the local files; used alone (script downloaded on its
    own), it reads them from the public GitHub repository.
  * --local --rev <commit>: read the files from GitHub at that fixed commit,
    to reproduce the results against a pinned revision (no cache of "main").

What it does (server mode):
  1. checks that TscgOntologyAPIServer is running (GET /health);
  2. loads the Case Study and the M2 GenericConcepts into the server
     (POST /corpus/load — one named graph per file);
  3. runs six SPARQL queries (POST /corpus/sparql) and prints the results.

Each named graph holds one file, so the queries use GRAPH ?g { ... }.

Requirements:   python -m pip install -r requirements.txt   (just "requests")
Server:         see README.md (start TscgOntologyAPIServer first)
Usage:          python wellsfargo_sparql_sample.py [--host 127.0.0.1] [--port 8000]
                python wellsfargo_sparql_sample.py --local

Author: Echopraxium with the collaboration of Claude AI — 2026-11-29
"""

import argparse
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
# query_app_sample -> WellsFargo -> case-studies -> instances -> repo
# (if the script was copied elsewhere, the files are simply not found locally)
REPO_ROOT = HERE.parents[3] if len(HERE.parents) > 3 else HERE
RAW = "https://raw.githubusercontent.com/Echopraxium/tscg/{rev}/"
FILES = [
    REPO_ROOT / "instances" / "case-studies" / "WellsFargo" / "M0_WellsFargo.jsonld",
    REPO_ROOT / "ontology" / "M2_GenericConcepts.jsonld",   # labels and formulas of the M2 concepts
    REPO_ROOT / "ontology" / "M1_CoreConcepts.jsonld",      # formulas of the M1 combos (Agent, Inertia...)
]

PREFIXES = """
PREFIX rdf:     <http://www.w3.org/1999/02/22-rdf-syntax-ns#>
PREFIX rdfs:    <http://www.w3.org/2000/01/rdf-schema#>
PREFIX owl:     <http://www.w3.org/2002/07/owl#>
PREFIX skos:    <http://www.w3.org/2004/02/skos/core#>
PREFIX dcterms: <http://purl.org/dc/terms/>
PREFIX m1:      <https://raw.githubusercontent.com/Echopraxium/tscg/main/ontology/M1_CoreConcepts.jsonld#>
PREFIX m2:      <https://raw.githubusercontent.com/Echopraxium/tscg/main/ontology/M2_GenericConcepts.jsonld#>
PREFIX m3:      <https://raw.githubusercontent.com/Echopraxium/tscg/main/ontology/M3_GenesisGrammar.jsonld#>
PREFIX wf:      <https://raw.githubusercontent.com/Echopraxium/tscg/main/instances/case-studies/WellsFargo/M0_WellsFargo.jsonld#>
"""

QUERIES = [
    ("1. The Case Study itself (type and domains)",
     """
SELECT ?label ?type (GROUP_CONCAT(?domain; separator=" / ") AS ?domains)
WHERE { GRAPH ?g {
  ?onto a owl:Ontology ; rdfs:label ?label ; m3:ontologyType ?t ; m1:domain ?domain .
  BIND(REPLACE(STR(?t), "^.*#", "m3:") AS ?type)
} }
GROUP BY ?label ?type
"""),
    ("2. The components of the maquette and the TSCG concepts they instantiate",
     """
SELECT ?component ?concept
WHERE { GRAPH ?g {
  ?c a owl:NamedIndividual ; rdfs:label ?component ; a ?t .
  FILTER(STRSTARTS(STR(?t), STR(m2:)) || STRSTARTS(STR(?t), STR(m1:)))
  BIND(REPLACE(STR(?t), "^.*#", "") AS ?concept)
} }
ORDER BY ?component ?concept
"""),
    ("3. The trajectory: the six phases, in order",
     """
SELECT ?rank ?phase ?period ?what
WHERE { GRAPH ?g {
  ?p a wf:Phase ; skos:notation ?rank ; rdfs:label ?phase ; dcterms:date ?period ; rdfs:comment ?what .
} }
ORDER BY xsd:integer(?rank)
""".replace("ORDER BY xsd:integer", "ORDER BY <http://www.w3.org/2001/XMLSchema#integer>")),
    ("4. m2:implementsProcess / m2:generates, at both layers: the M2 rule and its M0 instance",
     """
SELECT ?layer ?subject ?relation ?object
WHERE { GRAPH ?g {
  ?s rdfs:label ?subject ; ?rel ?o .
  ?o rdfs:label ?object .
  VALUES ?rel { m2:implementsProcess m2:generates }
  BIND(REPLACE(STR(?rel), "^.*#", "") AS ?relation)
  }
  BIND(IF(CONTAINS(STR(?g), "/instances/"), "M0 (Case Study)", "M2 (GenericConcepts)") AS ?layer)
  # ?g is bound by GRAPH ?g, but in SPARQL 1.1 it is not in scope INSIDE that group:
  # a BIND that reads ?g must come after the closing brace (otherwise RDFLib leaves ?layer unbound).
}
ORDER BY DESC(?layer) ?subject ?relation
"""),
    ("5. Cross-graph: the structural-grammar formula of each concept used (from M2 and M1)",
     """
SELECT DISTINCT ?layer ?concept ?formula
WHERE {
  GRAPH ?case { ?c a owl:NamedIndividual ; a ?t .
                FILTER(STRSTARTS(STR(?t), STR(m2:)) || STRSTARTS(STR(?t), STR(m1:))) }
  GRAPH ?onto { { ?t m2:hasStructuralGrammarFormula ?formula . }
                UNION { ?t m1:structuralGrammarFormula ?formula . } }
  BIND(REPLACE(STR(?t), "^.*#", "") AS ?concept)
  BIND(IF(STRSTARTS(STR(?t), STR(m1:)), "M1", "M2") AS ?layer)
}
ORDER BY ?layer ?concept
"""),
    ("6. The public sources of the Case Study",
     """
SELECT ?source
WHERE { GRAPH ?g { ?onto a owl:Ontology ; m3:ontologyType m3:CaseStudy ; dcterms:source ?source . } }
"""),
]

ASK = ("7. ASK: is the customer survey channel an m2:Channel?",
       """ASK { GRAPH ?g { wf:CustomerSurveyChannel a m2:Channel . } }""")


def run_local(rev=None):
    """Same files, one named graph per file, same queries — with RDFLib, no server."""
    try:
        from rdflib import Dataset, URIRef
    except ImportError:
        sys.exit("[error] --local needs RDFLib:  python -m pip install rdflib")
    ds = Dataset()
    for f in FILES:
        if f.exists() and rev is None:
            source, name = f, f.as_uri()          # inside a clone: the local file
        else:
            # Script used outside a clone: read the same file from the public repository.
            # With --rev, always from GitHub at that fixed revision (a commit hash).
            source = name = RAW.format(rev=rev or "main") + f.relative_to(REPO_ROOT).as_posix()
        g = ds.graph(URIRef(name))
        try:
            g.parse(source, format="json-ld")
        except Exception as exc:
            sys.exit(f"[error] cannot read {source}: {exc}")
        print(f"Loaded {f.name}: {len(g)} triples -> graph <{name}>")
    print()

    def cell(v):
        return "" if v is None else str(v)

    for title, q in QUERIES:
        print(title)
        res = ds.query(PREFIXES + q)
        vars_ = [str(v) for v in res.vars]
        rows = [{v: cell(row[v]) for v in vars_} for row in res]
        print_table(vars_, rows)
        print()

    title, q = ASK
    print(title, "->", bool(ds.query(PREFIXES + q).askAnswer))


def post(base, path, payload):
    import requests
    r = requests.post(base + path, json=payload, timeout=60)
    if r.status_code >= 400:
        sys.exit(f"[error] {path} -> HTTP {r.status_code}: {r.text[:400]}")
    return r.json()


def print_table(vars_, rows):
    if not rows:
        print("   (no result)")
        return
    widths = {v: min(70, max(len(v.lstrip("?")), *(len(str(r.get(v, ""))) for r in rows))) for v in vars_}
    # The server names columns "?label", RDFLib "label": print them the same way.
    print("   " + "  ".join(v.lstrip("?").ljust(widths[v]) for v in vars_))
    print("   " + "  ".join("-" * widths[v] for v in vars_))
    for r in rows:
        cells = []
        for v in vars_:
            s = str(r.get(v, ""))
            cells.append((s if len(s) <= widths[v] else s[: widths[v] - 1] + "…").ljust(widths[v]))
        print("   " + "  ".join(cells))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--host", default="127.0.0.1")
    ap.add_argument("--port", type=int, default=8000)
    ap.add_argument("--local", action="store_true",
                    help="no server: run the same queries in-process with RDFLib")
    ap.add_argument("--rev", metavar="COMMIT",
                    help="with --local: read the ontology files from GitHub at this commit")
    args = ap.parse_args()
    if args.local:
        return run_local(args.rev)
    if args.rev:
        sys.exit("[error] --rev works with --local only")
    import requests
    base = f"http://{args.host}:{args.port}"

    try:
        h = requests.get(base + "/health", timeout=5).json()
    except requests.ConnectionError:
        sys.exit(f"[error] TscgOntologyAPIServer is not reachable at {base} — start it first (see README.md).")
    print(f"Server {base}: {h.get('status')}, {h.get('graph_count')} graph(s) already loaded\n")

    for f in FILES:
        if not f.exists():
            sys.exit(f"[error] file not found: {f}  (run the sample from inside a clone of the TSCG repository)")
        res = post(base, "/corpus/load", {"file_path": str(f)})
        print(f"Loaded {res['file']}: {res['triples_loaded']} triples -> graph <{res['graph']}>")
    print()

    for title, q in QUERIES:
        print(title)
        res = post(base, "/corpus/sparql", {"query": PREFIXES + q})
        print_table(res["vars"], res["results"])
        print()

    title, q = ASK
    res = post(base, "/corpus/sparql", {"query": PREFIXES + q})
    print(title, "->", res["result"])


if __name__ == "__main__":
    main()
