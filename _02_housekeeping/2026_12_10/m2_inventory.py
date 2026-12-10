"""Read-only inventory of M2 on five review axes (Michel, 2026-12-10).
Alphabet read from M3 at HEAD; nothing is written to the repository."""
import json, glob, re, csv, sys, collections

ROOT = sys.argv[1] if len(sys.argv) > 1 else '.'
M2 = json.load(open(f'{ROOT}/ontology/M2_GenericConcepts.jsonld', encoding='utf8'))['@graph']

# --- alphabet from M3 ---------------------------------------------------------
GT, GM, GS = set(), set(), set()
for f in glob.glob(f'{ROOT}/ontology/M3_*.jsonld'):
    for n in json.load(open(f, encoding='utf8')).get('@graph', []):
        s = n.get('m3:typeSymbol')
        if s is None:
            if n.get('m3:symbol') and 'DerivedGsElement' in json.dumps(n.get('@type')):
                GS.add(n['m3:symbol'])
            continue
        if 'EagleEye' in f: GT.add(s)
        elif 'SphinxEye' in f: GM.add(s)
        elif 'OdinsWisdom' in f: GS.add(s)
ALL = GT | GM | GS

# --- declared properties (M3, M2) ---------------------------------------------
DECL = set()
for f in glob.glob(f'{ROOT}/ontology/M3_*.jsonld') + [f'{ROOT}/ontology/M2_GenericConcepts.jsonld']:
    for n in json.load(open(f, encoding='utf8')).get('@graph', []):
        if 'Property' in json.dumps(n.get('@type')):
            DECL.add(n.get('@id'))
STD = ('rdfs:', 'owl:', 'dcterms:', 'skos:', 'adms:', 'rdf:', 'xsd:', '@')

def tokens(seg):
    return [x for x in re.split(r'\s*[×+]\s*', seg.strip()) if x]

def check_formula(f):
    issues = []
    if not isinstance(f, str):
        return ['not a string']
    if re.search(r'\bor\b', f): issues.append('two formulas in one string ("or")')
    if re.search(r'[A-Za-z]+:[A-Za-z]', f): issues.append('concept names inside the formula')
    if '⊗' in f: issues.append('tensor ⊗')
    if '(' in f or ')' in f: issues.append('parentheses')
    for seg in f.split('|'):
        seg = seg.strip()
        if not seg: issues.append('empty segment'); continue
        toks = tokens(seg)
        bad = [t for t in toks if t not in ALL]
        if bad: issues.append('unknown token(s) ' + ', '.join(sorted(set(bad)))); continue
        if '×' in seg and any(t not in GT for t in toks): issues.append(f'× mixes non-Gt in "{seg}"')
        if '+' in seg and any(t not in GM for t in toks): issues.append(f'+ mixes non-Gm in "{seg}"')
        if '×' in seg and '+' in seg: issues.append(f'× and + in one segment "{seg}"')
        if len(toks) != len(set(toks)): issues.append(f'repeated primitive in "{seg}"')
    return issues

def prims(f):
    fs = f if isinstance(f, list) else [f]
    out = set()
    for x in fs:
        if isinstance(x, str):
            out |= {t for t in re.split(r'[\s×+|]+', x) if t in ALL}
    return out

def count_bare(x, depth=0):
    n = 0
    if isinstance(x, dict):
        for k, v in x.items():
            if depth > 0 and ':' not in k and not k.startswith('@'):
                n += 1
            n += count_bare(v, depth + 1)
    elif isinstance(x, list):
        for v in x: n += count_bare(v, depth + 1)
    return n

SELF = re.compile(r'✅|IMMUTABLE|PROPOSITION|\bvalidat|\bscore|strength|completeness|completion|coverage|\bcount\b', re.I)

byid = {n.get('@id'): n for n in M2}
concepts = [n for n in M2 if n.get('m2:hasStructuralGrammarFormula') is not None]
contracts = [n for n in M2 if isinstance(n.get('rdfs:subClassOf'), dict) and n['rdfs:subClassOf'].get('@id') == 'm2:ConceptContract']

form_index = collections.defaultdict(list)
for n in concepts:
    f = n['m2:hasStructuralGrammarFormula']
    form_index[json.dumps(f, ensure_ascii=False)].append(n['@id'])

rows = []
for n in concepts + contracts:
    i = n['@id']; f = n.get('m2:hasStructuralGrammarFormula')
    r = {'concept': i, 'family': str(n.get('m2:hasFamily', '')).replace('m2:', ''),
         'formula': json.dumps(f, ensure_ascii=False) if isinstance(f, list) else (f or '(contract)')}
    # axis 1
    a1 = []
    if f is not None:
        if isinstance(f, list):
            if len(f) != 2: a1.append(f'polar list of {len(f)}')
            for x in f: a1 += check_formula(x)
            if isinstance(f[0], str) and len(f) == 2 and not ('_^' in f[0] and '_$' in f[1]): a1.append('poles not _^ / _$')
        else:
            a1 += check_formula(f)
        pol = n.get('m2:hasPolarity')
        if pol == 'dual' and not isinstance(f, list): a1.append('hasPolarity dual but single formula')
        if isinstance(f, list) and pol not in ('dual',): a1.append(f'polar formula but hasPolarity {pol}')
    r['A1_formula'] = '; '.join(sorted(set(a1)))
    # axis 2
    und = sorted(k for k in n if ':' in k and not k.startswith(STD) and k not in DECL)
    r['A2_undeclared_keys'] = ', '.join(und)
    r['A2_bare_subkeys'] = count_bare(n)
    # axis 3 (signals only — the decision is Michel's)
    a3 = []
    if f is not None:
        same = [x for x in form_index[json.dumps(f, ensure_ascii=False)] if x != i]
        if same: a3.append('same formula as ' + ', '.join(same))
    if re.search(r'combin|combo|composite of', str(n.get('rdfs:comment', '')), re.I): a3.append('comment speaks of a combination')
    r['A3_filter_signals'] = '; '.join(a3)
    # axis 4
    a4 = ''
    sc = n.get('rdfs:subClassOf')
    sc = sc if isinstance(sc, list) else [sc]
    for s in sc:
        pid = s.get('@id') if isinstance(s, dict) else s
        p = byid.get(pid)
        if p is not None and p.get('m2:hasStructuralGrammarFormula') is not None and f is not None:
            miss = prims(p['m2:hasStructuralGrammarFormula']) - prims(f)
            a4 = f'subclass of {pid}' + (f': lacks {", ".join(sorted(miss))}' if miss else ': contains parent')
    r['A4_hierarchy'] = a4
    # axis 5
    hits = sorted({m.group(0).lower() for m in SELF.finditer(json.dumps(n, ensure_ascii=False))})
    r['A5_self_eval_markers'] = ', '.join(hits)
    rows.append(r)

out = sys.argv[2] if len(sys.argv) > 2 else '/tmp/m2_inventory'
with open(out + '.csv', 'w', newline='', encoding='utf8') as fh:
    w = csv.DictWriter(fh, fieldnames=list(rows[0])); w.writeheader(); w.writerows(rows)

S = {
  'concepts': len(concepts), 'contracts': len(contracts),
  'A1': sum(1 for r in rows if r['A1_formula']),
  'A2_keys': sum(1 for r in rows if r['A2_undeclared_keys']),
  'A2_bare': sum(1 for r in rows if r['A2_bare_subkeys']),
  'A2_bare_total': sum(r['A2_bare_subkeys'] for r in rows),
  'A3': sum(1 for r in rows if r['A3_filter_signals']),
  'A4_sub': sum(1 for r in rows if r['A4_hierarchy']), 'A4_lacks': sum(1 for r in rows if 'lacks' in r['A4_hierarchy']),
  'A5': sum(1 for r in rows if r['A5_self_eval_markers']),
}
undkeys = collections.Counter(k for r in rows for k in r['A2_undeclared_keys'].split(', ') if k)
json.dump({'summary': S, 'undeclared_keys': undkeys.most_common(), 'alphabet': {'Gt': sorted(GT), 'Gm': sorted(GM), 'Gs': sorted(GS)}},
          open(out + '_summary.json', 'w'), ensure_ascii=False, indent=1)
print(json.dumps(S)); print(undkeys.most_common(25))
