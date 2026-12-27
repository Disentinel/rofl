#!/usr/bin/env python3
"""The facts models/product/state.rofl reads, from the engine asked at several commits (scripts/code_state.sh).
    code_state.py engine LAST.json          entry_kind of the last as scanners/product.py reads it
    code_state.py facts REF=ANSWERS.json... in time order, the last being the tree as it stands"""
import json, re, sys

def answers(path):
    out = {}
    for line in open(path):
        a = json.loads(line)
        if not a.get('ok', True): sys.exit(f'{path}: {a["error"]}')
        for k in a['keys']:
            rel, args = re.match(r'(\w+)\[main\]\((.*)\)$', k).groups()
            out.setdefault(rel, []).append(json.loads('[' + re.sub(r'(?<=,)([a-z_]\w*)$', r'"\1"', args) + ']'))
    return out

q = json.dumps
mode, args = sys.argv[1], sys.argv[2:]
if mode == 'engine':
    print(json.dumps({'rows': answers(args[0])['entry_kind']}), '{"rows":[]}', '{"rows":[]}', sep='\n')
    sys.exit()
refs = [a.split('=') for a in args]
snaps = [(ref, answers(path)) for ref, path in refs]
last = snaps[-1][1]
print(*(f'edb({r}).' for r in ['snapshot', 'fn_at', 'idle_at', 'entry_runs', 'ran_for', 'fn_lines']))
idle_now = {f for f, _ in last.get('idle', [])}
for n, (ref, a) in enumerate(snaps, 1):
    fns = {f: (file, line, end) for f, file, line, end in a['fn_span'] if '/tests/' not in file}
    print(f'snapshot({q(ref)}, {n}).')
    for f in fns: print(f'fn_at({q(ref)}, {q(f)}).')
    for f, who in a.get('idle', []):
        if f in fns: print(f'idle_at({q(ref)}, {q(f)}, {who}).')
    kind = {(d, n): k for d, n, k in a['entry_kind']}
    runs = sorted({(kind[d, w], w, f) for d, w, f in a['does'] if (d, w) in kind})
    if a is last:
        for k, w, f in runs: print(f'entry_runs({k}, {q(w)}, {q(f)}).')
        for f, (file, line, end) in fns.items(): print(f'fn_lines({q(f)}, {q(file)}, {line}, {end - line + 1}).')
    else:
        for k, w, f in runs:
            if f in idle_now: print(f'ran_for({q(ref)}, {k}, {q(w)}, {q(f)}).')
