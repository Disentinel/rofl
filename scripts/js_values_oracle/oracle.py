#!/usr/bin/env python3
"""scripts/js_values_oracle/oracle.py DIR (ROFL_PROFILE=fast for the fast build), e.g. domains/cs/software/code/js/fixtures/values-oracle/rt1: run every .js under DIR in node (sink(v) records the values a line passes), ask the JS model what
each sink argument may be, print per sink line: MISSED (a runtime literal the model neither has nor covers by an
open value) and EXTRA (a literal the model has that never occurred, on a line that ran)."""
import json, os, re, subprocess, sys, tempfile, glob
d = os.path.abspath(sys.argv[1]); here = os.path.dirname(os.path.abspath(__file__))
R = os.path.abspath(os.path.join(here, '..', '..')); env = dict(os.environ, PATH=R + '/rust/target/' + os.environ.get('ROFL_PROFILE', 'release') + ':' + os.environ['PATH'], ROFL_CACHE_GB='0')
seen = {}
for f in sorted(glob.glob(d + '/*.js')):
    out = tempfile.mktemp()
    p = subprocess.run(['node', '-r', here + '/pre.cjs', f], env=dict(env, SEEN=out), capture_output=True, text=True, timeout=30)
    if p.returncode: print('RUNTIME ERROR', f, p.stderr[-300:]); sys.exit(2)
    if os.path.exists(out): seen.update(json.load(open(out)))
code = tempfile.mktemp(suffix='.rofl')
subprocess.run(['node', '--experimental-strip-types', R + '/domains/cs/software/code/js/scanner/cli.ts', d, '--out', code], capture_output=True, check=True, timeout=100)
def ask(q):
    p = subprocess.run(['rofl', 'ask', '--json', q, '@js', code, here + '/sinkq.rofl'], env=env, capture_output=True, text=True, timeout=110, cwd=R)
    if p.returncode not in (0,): print('ASK', q, p.returncode, p.stderr[-400:])
    return json.loads(p.stdout or '{}')
def rows(q):
    j = ask(q); return [dict(zip(j['vars'], r)) for r in j.get('rows', [])]
lit, other, sites = {}, {}, set()
for r in rows('snk_lit(F, L, V)'):
    lit.setdefault(f"{json.loads(r['F'])}:{r['L']}", set()).add(r['V'])
for r in rows('snk_other(F, L, K)'): other.setdefault(f"{json.loads(r['F'])}:{r['L']}", set()).add(r['K'])
for r in rows('snk_site(F, L)'): sites.add(f"{json.loads(r['F'])}:{r['L']}")
missed = extra = 0
for k in sorted(sites | set(seen), key=lambda s: (s.split(':')[0], int(s.split(':')[1]))):
    rt = set(seen.get(k, [])); m = lit.get(k, set()); o = other.get(k, set())
    miss = [v for v in rt if not v.startswith('<') and v not in m and not o] + ([v for v in rt if v.startswith('<') and not o and not m] )
    ext = sorted(m - rt) if k in seen else []
    missed += len(miss); extra += len(ext)
    flag = ('MISSED ' + ','.join(miss) if miss else '') + (' EXTRA ' + ','.join(ext) if ext else '')
    print(f"{k:14} runtime={sorted(rt)} model={sorted(m)}{'+'+','.join(sorted(o)) if o else ''} {flag}")
print(f"TOTAL sinks={len(sites|set(seen))} missed={missed} extra={extra}")
sys.exit(1 if missed else 0)
