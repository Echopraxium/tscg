"""Serialiser reproducing the M0 files' style: indent 2, short containers inline
when that exact inline form exists in the original text."""
import json
def _s(x): return json.dumps(x, ensure_ascii=False)
def _inline(o):
    if isinstance(o, dict):
        if not o: return '{}'
        return '{ ' + ', '.join(f'{_s(k)}: {_inline(v)}' for k, v in o.items()) + ' }'
    if isinstance(o, list):
        if not o: return '[]'
        return '[' + ', '.join(_inline(v) for v in o) + ']'
    return _s(o)
def _inline2(o):  # variant with spaces inside lists
    if isinstance(o, dict):
        if not o: return '{}'
        return '{ ' + ', '.join(f'{_s(k)}: {_inline2(v)}' for k, v in o.items()) + ' }'
    if isinstance(o, list):
        if not o: return '[]'
        return '[ ' + ', '.join(_inline2(v) for v in o) + ' ]'
    return _s(o)
def dumps(obj, raw):
    def rec(o, ind):
        if isinstance(o, (dict, list)) and o:
            for f in (_inline, _inline2):
                t = f(o)
                if t in raw: return t
        if isinstance(o, dict):
            if not o: return '{}'
            pad = '  ' * (ind + 1)
            return '{\n' + ',\n'.join(f'{pad}{_s(k)}: {rec(v, ind + 1)}' for k, v in o.items()) + '\n' + '  ' * ind + '}'
        if isinstance(o, list):
            if not o: return '[]'
            pad = '  ' * (ind + 1)
            return '[\n' + ',\n'.join(f'{pad}{rec(v, ind + 1)}' for v in o) + '\n' + '  ' * ind + ']'
        return _s(o)
    out = rec(obj, 0)
    return out + ('\n' if raw.endswith('\n') else '')
