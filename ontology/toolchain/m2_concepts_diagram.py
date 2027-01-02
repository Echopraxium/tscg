#!/usr/bin/env python3
"""Diagram of the M2 GenericConcepts by family (SVG), generated from HEAD.

    python m2_concepts_diagram.py              # writes ontology/docs/M2_Diagram/TSCG_M2_GenericConcepts.svg
    python m2_concepts_diagram.py --out DIR    # writes DIR/TSCG_M2_GenericConcepts.svg

Run at every build of the Compendium (cli_tools/compendium/build_compendium.py, called by
.github/workflows/pages.yml) for the KitArchitect tab "M2 Concepts".

Read from ontology/M2_GenericConcepts.jsonld: families, subclasses, contracts, compositions
and their multiplicities. By hand: the layout only (P, free, B) and the bent routes (R).
A new family, a new concept without a free slot, or a relation between unaligned concepts
without a route stops the script (exit 1, with what to add) instead of drawing something wrong.

Author: Echopraxium with the collaboration of Claude AI.
"""
import argparse, json, math, os, sys
from html import escape as X
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
ap.add_argument('--out', default=os.path.join(ROOT, 'ontology', 'docs', 'M2_Diagram'), help='output directory')
out = os.path.join(ap.parse_args().out, 'TSCG_M2_GenericConcepts.svg')
src = os.path.join(ROOT, 'ontology', 'M2_GenericConcepts.jsonld')
def need(ok, msg):
    if not ok: sys.exit(f'm2_concepts_diagram: {msg}')
G = json.load(open(src, encoding='utf-8'))['@graph']
N = {n['@id'][3:]: n for n in G if n['@id'].startswith('m2:')}
ver = next(n['owl:versionInfo'] for n in G if n['@type'] == 'owl:Ontology')
C = {k: v for k, v in N.items() if 'm2:hasFamily' in v}
fam = {}
for k, v in C.items():
    f = v['m2:hasFamily']; f = f['@id'] if isinstance(f, dict) else f
    fam.setdefault(f[3:], []).append(k)
sub = [(k, v['rdfs:subClassOf']['@id'][3:]) for k, v in C.items() if v['rdfs:subClassOf']['@id'] != 'm2:GenericConcept']
mult = {}                                      # (whole, part, 'part'|'whole') -> multiplicity, when declared
MU = lambda c: {'1..*': 'n'}.get(c, c)
comp = set()                                   # (whole, part), declared in structured data
for k, v in C.items():
    for c in v.get('m2:componentGenericConcepts', []): comp.add((k, c['@id'][3:]))
    dp = v.get('m2:decompositionProperty', [])
    for q in dp if isinstance(dp, list) else [dp]:
        t = q['m2:componentType'][3:]; comp.add((k, t))
        if 'm2:cardinality' in q: mult[k, t, 'part'] = MU(q['m2:cardinality'])
    cp = v.get('m2:containerProperty', {})
    for w in cp.get('m2:containerTypes', []):
        comp.add((w[3:], k))
        if 'm2:cardinality' in cp: mult[w[3:], k, 'whole'] = MU(cp['m2:cardinality'])
text = []                                      # (whole, part) stated in rdfs:comment only: drawn dashed
contracts = sorted(k for k, v in N.items() if v.get('rdfs:subClassOf') == {'@id': 'm2:ConceptContract'})
def impl(k):
    v = C[k].get('m2:implements', []); return [x['@id'][3:] for x in (v if isinstance(v, list) else [v])]
# ---- layout
a,b,c_ = 115,305,495; d,e,f,g = 725,915,1105,1295; h,i = 1525,1715
P = dict(Environment=(b,200),Observer=(a,300),System=(b,300),Resource=(a,200),Space=(c_,380),Gradient=(a,380),Cluster=(a,460),Imbrication=(a,540),
 Layer=(d,200),Component=(d,300),Graph=(d,380),Network=(e,380),Node=(f,440),Step=(f,540),Workflow=(e,540),Identity=(g,200),
 Resilience=(h,200),Adaptation=(i,200),Link=(h,330),Relation=(i,330),Interface=(h,405),Mediator=(i,405),Role=(h,480),
 Behavior=(f,720),Tropism=(g,720),Process=(e,800),Convergence=(f,800),Regulation=(h,800),Processor=(d,720),Alignment=(e,880),FeedbackLoop=(f,880),
 Transducer=(c_,720),Dissipation=(c_,800),Memory=(c_,880),Entropy=(a,800),Storage=(a,720),Homeostasis=(h,880),
 Representation=(c_,1060),GenericConceptCombo=(757,1135),DomainConceptCombo=(1007,1135))
P['Self-Organization']=(1620,1135)
free = dict(Structural=[(e,200),(f,200),(e,250),(f,250),(g,250),(e,300),(f,300),(g,300),(d,460),(e,460),(g,440),(g,490),(g,540),(d,540)],
 Dynamic=[(d,880),(d,940),(e,940),(f,940),(g,940),(d,1000),(e,1000)],
 Regulatory=[(h,720),(i,720),(i,800),(i,880),(h,940),(i,940),(h,1000)],
 Informational=[(a,1060),(b,1060),(a,1120),(b,1120),(c_,1120),(a,1180),(b,1180)])
for F, ks in fam.items():
    slots = iter(free.get(F, []))
    for k in sorted(k for k in ks if k not in P):
        P[k] = next(slots, None); need(P[k], f'no free slot for the new concept {k} (family {F}): add one to `free`')
# family: box, stroke, tint
B = dict(Ontological=(35,130,540,450,'#5b4bb5','#efedfa'),Structural=(645,130,730,450,'#1f6fb2','#e8f2fb'),Adaptive=(1445,130,350,100,'#4d7c0f','#f0f7e3'),
 Relational=(1445,260,350,260,'#0f766e','#e4f5f3'),Thermodynamic=(35,650,540,265,'#b45309','#fdf2e2'),Dynamic=(645,650,730,385,'#b83280','#fcebf5'),
 Regulatory=(1445,650,350,385,'#15803d','#e7f6ec'),Informational=(35,990,540,225,'#0e7490','#e4f5fa'),Combo=(645,1065,474,105,'#57534e','#f3f1ef'),Teleonomic=(1445,1065,350,105,'#a16207','#fbf5dc'))
need(set(B) == set(fam), f'families without a box, or boxes without a family, in `B`: {set(B) ^ set(fam)}')
W = lambda k: 200 if k.endswith('Combo') else 150 if k == 'Self-Organization' else 136
H = 40
S = []; A = S.append
SUB, CMP, CON = '#1f2937', '#c2410c', '#4338ca'
def edge(p, q, wp, wq):
    dx, dy = q[0]-p[0], q[1]-p[1]
    def clip(o, w, s):
        t = min((w/2)/abs(dx) if dx else 9e9, (H/2)/abs(dy) if dy else 9e9); return o[0]+s*dx*t, o[1]+s*dy*t
    return clip(p, wp, 1), clip(q, wq, -1), math.degrees(math.atan2(dy, dx))
# orthogonal routes for pairs that are not aligned: child -> parent, or whole -> part
R = {('Environment','System','isa'): [(275,220),(275,280)], ('Environment','System','has'): [(335,220),(335,280)],
     ('System','Component'): [(373,290),(657,290)], ('System','Graph'): [(373,310),(400,310),(400,340),(700,340),(700,360)],
     ('Processor','System'): [(657,710),(630,710),(630,615),(305,615),(305,320)],
     ('Dissipation','Process'): [(563,800),(847,800)],
     ('Self-Organization','Convergence'): [(1695,1135),(1819,1135),(1819,643),(1428,643),(1428,790),(1173,790)],
     ('Adaptation','Process'): [(1783,200),(1812,200),(1812,630),(1410,630),(1410,760),(950,760),(950,780)],
     ('Regulation','Convergence'): [(1457,810),(1173,810)],
     ('Role','Behavior'): [(1525,500),(1525,615),(1140,615),(1140,700)],
     ('Network','Link'): [(983,380),(1410,380),(1410,330),(1457,330)],
     ('Graph','Node'): [(725,400),(725,430),(1037,430)],
     ('Graph','Relation'): [(760,360),(760,340),(1395,340),(1395,298),(1715,298),(1715,310)],
     ('FeedbackLoop','Process'): [(1105,860),(1105,840),(950,840),(950,820)]}
def route(k, p, kind):
    pts = R.get((k, p, kind)) or R.get((k, p)) or list(edge(P[k], P[p], W(k), W(p))[:2])
    need(all(abs(u[0]-v[0]) < .1 or abs(u[1]-v[1]) < .1 for u, v in zip(pts, pts[1:])), f'{k} and {p} are not aligned: add a route to `R`')
    return pts
def angle(p, q): return math.degrees(math.atan2(q[1]-p[1], q[0]-p[0]))
def line(pts, col, dash=''):
    A(f'<polyline points="{" ".join(f"{x:.1f},{y:.1f}" for x, y in pts)}" fill="none" stroke="{col}" stroke-width="2" stroke-linejoin="round"{dash}/>')
def isa(pts):                                  # hollow triangle in the middle of the longest segment
    line(pts, SUB); p, q = max(zip(pts, pts[1:]), key=lambda t: math.dist(*t))
    A(f'<path d="M-8,-8 L9,0 L-8,8 Z" transform="translate({(p[0]+q[0])/2:.1f},{(p[1]+q[1])/2:.1f}) rotate({angle(p, q):.1f})" fill="#fff" stroke="{SUB}" stroke-width="2" stroke-linejoin="round"/>')
def has(pts, declared):                        # filled diamond on the whole
    line(pts, CMP, '' if declared else ' stroke-dasharray="6 4"')
    A(f'<path d="M0,0 L9,-6 L18,0 L9,6 Z" transform="translate({pts[0][0]:.1f},{pts[0][1]:.1f}) rotate({angle(*pts[:2]):.1f})" fill="{CMP}" stroke="{CMP}"/>')
def lolly(x, y, col): A(f'<path d="M{x},{y} h7" stroke="{col}" stroke-width="1.6"/><circle cx="{x+11}" cy="{y}" r="4" fill="#fff" stroke="{col}" stroke-width="1.6"/>')
def box(k, x, y, col, w, tip='', im=()):
    A(f'<g><title>{X(tip)}</title><rect x="{x-w/2}" y="{y-H/2}" width="{w}" height="{H}" rx="6" fill="#fff" stroke="{col}" stroke-width="1.6"/><text x="{x}" y="{y+5-(8 if im else 0)}" text-anchor="middle" font-size="15" fill="#111827">{X(k)}</text>')
    if im:                                     # implemented contracts, UML lollipop
        t = ', '.join(im); fs = 12 if len(im) == 1 else 10.5; tw = len(t)*fs*.53; x0 = x-(tw+19)/2
        lolly(x0, y+11, CON); A(f'<text x="{x0+19:.1f}" y="{y+15}" font-size="{fs}" fill="{CON}">{X(t)}</text>')
    A('</g>')
A('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1830 1555" font-family="Segoe UI, Helvetica, Arial, sans-serif" role="img" aria-labelledby="t s">')
A(f'<title id="t">TSCG M2 GenericConcepts by family</title><desc id="s">{len(C)} concepts in {len(fam)} families, with {len(sub)} subclass arcs and {len(comp)+len(text)} composition arcs.</desc>')
A('<rect width="1830" height="1555" fill="#fff"/>')
A('<text x="35" y="52" font-size="30" font-weight="700" fill="#111827">TSCG: the M2 GenericConcepts by family</text>')
A(f'<text x="35" y="84" font-size="16" fill="#4b5563">{len(C)} concepts, {len(fam)} families, {len(contracts)} contracts. Generated from M2_GenericConcepts.jsonld v{X(ver)}. Hover a concept to read its formula.</text>')
for F, (x, y, w, hh, col, tint) in B.items():
    A(f'<rect x="{x}" y="{y}" width="{w}" height="{hh}" rx="14" fill="{tint}" stroke="{col}" stroke-width="1.5"/><text x="{x+14}" y="{y+27}" font-size="18" font-weight="700" fill="{col}">{F} <tspan font-weight="400" font-size="15">({len(fam[F])})</tspan></text>')
for k, p in sorted(sub): isa(route(k, p, 'isa'))
for w, k in sorted(comp):
    pts = route(w, k, 'has'); has(pts, True)
    for end, (x, y), (u, t) in (('part', pts[-1], pts[-2]), ('whole', pts[0], pts[1])):
        m = mult.get((w, k, end))
        if not m: continue
        gap = 22 if end == 'whole' else 12          # beside the line, just off the box (and past the diamond)
        lx, ly = (x+7, y+(gap if t > y else -5)) if abs(x-u) < .1 else (x+(26 if u > x else -26), y-6)
        A(f'<text x="{lx}" y="{ly}" text-anchor="{"start" if abs(x-u) < .1 else "middle"}" font-size="15" font-weight="700" fill="{CMP}">{m}</text>')
for w, k in text: has(route(w, k, 'has'), False)
for F, ks in fam.items():
    for k in ks:
        m = C[k].get('m2:hasStructuralGrammarFormula') or C[k].get('m2:producingFunction', '')
        m = '   or   '.join(m) if isinstance(m, list) else m
        box(k, *P[k], B[F][4], W(k), f'{k}: {m}'.replace('m2:', ''), impl(k))
# legend
A('<g><rect x="645" y="1195" width="1150" height="105" rx="10" fill="#fff" stroke="#9ca3af"/>')
def lab(x, y, s): A(f'<text x="{x}" y="{y}" font-size="15" fill="#111827">{s}</text>')
isa([(665,1220),(735,1220)]); lab(747,1225,'is a subclass of (triangle points to the parent)')
lab(665,1256,'No triangle leaving a concept: direct subclass of GenericConcept')
has([(1165,1220),(1235,1220)],True); lab(1247,1225,'is composed of (diamond on the whole; 1, n: how many)')
if text: has([(1165,1251),(1235,1251)],False); lab(1247,1256,'is composed of: stated only in a comment')
lolly(691,1281,CON); lab(747,1286,'implements a contract (drawn as a UML interface; m2:implements)')
A('</g>')
# contracts, with their M2 implementors
A(f'<rect x="35" y="1325" width="1760" height="200" rx="14" fill="#eef0ff" stroke="{CON}" stroke-width="1.5" stroke-dasharray="3 3"/><text x="49" y="1352" font-size="18" font-weight="700" fill="{CON}">Contracts <tspan font-weight="400" font-size="15">({len(contracts)}): what a concept can do or serve as, across families</tspan></text>')
pitch = 1740/len(contracts)
for n, k in enumerate(contracts):
    x = 45+pitch*(n+.5)
    A(f'<g><title>{X(N[k].get("rdfs:comment", ""))}</title><rect x="{x-78:.1f}" y="1367" width="156" height="42" fill="#fff" stroke="{CON}" stroke-width="1.6"/><text x="{x:.1f}" y="1383" text-anchor="middle" font-size="12" fill="{CON}">\u00abcontract\u00bb</text><text x="{x:.1f}" y="1401" text-anchor="middle" font-size="15" font-weight="600" fill="#111827">{k}</text></g>')
    who = sorted(c for c in C if k in impl(c)) or ['none in M2']
    for m, c in enumerate(who): A(f'<text x="{x:.1f}" y="{1429+18*m}" text-anchor="middle" font-size="13" fill="{"#6b7280" if c == "none in M2" else "#111827"}">{c}</text>')
A('</svg>')
open(out, 'w', encoding='utf-8', newline='\n').write('\n'.join(S))
print(f'm2_concepts_diagram: M2 {ver}, {len(C)} concepts, {len(sub)} subclass arcs, {len(comp)} compositions, {len(contracts)} contracts\nwritten: {out}')
