#!/usr/bin/env python3
"""The package knowledge base of npm as facts, written into a checkout of Disentinel/rofl-packages (KB below).
usage: scanners/npm_kb.py top KB [N]       the N (100) most downloaded packages of a month -> KB/npm/top/top.rofl
       scanners/npm_kb.py osv KB           what OSV says of each package of top.rofl -> KB/npm/<name>/osv.rofl
       scanners/npm_kb.py derive KB WORK [NAME...]   each package's latest tarball unpacked under WORK, its own code read
                                           by the JS model (domains/cs/software/code/js/packages/derive.rofl), leaves of
                                           the dependency graph first -> KB/npm/<name>/<version>/{effects,kb}.rofl
       scanners/npm_kb.py work KB          the largest levers of packages/work.rofl -> KB/work/wake.rofl, the wakes
                                           the node (library.ts watch, prefix pkgwork) turns into intents to the agent
The ranking: npm-high-impact's `npmTopDownloads` (its 300 first) ranked by api.npmjs.org's downloads over MONTH.
Security is read from api.osv.dev, never guessed. A package's effects are derived with the rows of the packages it
depends on that the KB already holds, so a dependency derived first closes members of its dependents."""
import json, os, re, subprocess, sys, tarfile, io, urllib.request, datetime

DERIVE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'domains/cs/software/code/js/packages/derive.rofl')
SCAN = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'domains/cs/software/code/js/scanner/cli.ts')
MONTH = '2026-11-01:2026-11-30'
CANDIDATES = 'npm-high-impact@1.14.0'
q = lambda s: '"' + s.replace('\\', '\\\\').replace('"', '\\"').replace('\n', ' ') + '"'
today = int(datetime.date.today().strftime('%Y%m%d'))

def get(url, body=None):
    req = urllib.request.Request(url, data=json.dumps(body).encode() if body else None,
                                 headers={'Content-Type': 'application/json'} if body else {})
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read()

def tarball(name, version):
    return get(f'https://registry.npmjs.org/{name}/-/{name.split("/")[-1]}-{version}.tgz')

def write(path, head, lines):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'w') as f:
        f.write(head + '\n'.join(lines) + '\n')

def top(kb, n):
    pkg, ver = CANDIDATES.split('@')
    t = tarfile.open(fileobj=io.BytesIO(tarball(pkg, ver)))
    names = re.findall(r"'([^']+)'", t.extractfile('package/lib/top-download.js').read().decode())[:300]
    got = {}
    plain = [x for x in names if not x.startswith('@')]
    for i in range(0, len(plain), 100):
        for k, v in json.loads(get(f'https://api.npmjs.org/downloads/point/{MONTH}/{",".join(plain[i:i + 100])}')).items():
            if v: got[k] = v['downloads']
    for x in names:
        if x.startswith('@'):
            got[x] = json.loads(get(f'https://api.npmjs.org/downloads/point/{MONTH}/{x}'))['downloads']
    ranked = sorted(got.items(), key=lambda kv: -kv[1])[:n]
    write(os.path.join(kb, 'npm/top/top.rofl'),
          f'-- written by rofl/scanners/npm_kb.py top; do not edit. The {n} most downloaded packages of npm over {MONTH}\n'
          f'-- (api.npmjs.org/downloads) of the candidates {CANDIDATES} names (npmTopDownloads, first 300).\n'
          f'-- top_package(Ecosystem, Rank, Name, Downloads, Period)\n',
          [f'top_package(npm, {i}, {q(k)}, {v}, {q(MONTH)}).' for i, (k, v) in enumerate(ranked, 1)])

def listed(kb):
    return re.findall(r'^top_package\(npm, \d+, "([^"]+)"', open(os.path.join(kb, 'npm/top/top.rofl')).read(), re.M)

def latest(name):
    return json.loads(get(f'https://registry.npmjs.org/{name}/latest'))

def osv(kb, names):
    for name in names:
        ver = latest(name)['version']
        ids = [v['id'] for v in json.loads(get('https://api.osv.dev/v1/query', {'package': {'name': name, 'ecosystem': 'npm'}})).get('vulns', [])]
        now = {v['id'] for v in json.loads(get('https://api.osv.dev/v1/query', {'version': ver, 'package': {'name': name, 'ecosystem': 'npm'}})).get('vulns', [])}
        out = [f'osv_checked(npm, {q(name)}, {q(ver)}, {len(ids)}, {today}).']
        for i in sorted(ids):
            v = json.loads(get(f'https://api.osv.dev/v1/vulns/{i}'))
            sev = (v.get('database_specific') or {}).get('severity') or 'unrated'
            out.append(f'advisory(npm, {q(name)}, {q(i)}, {sev.lower()}, {q(v.get("summary") or "")}).')
            out += [f'advisory_alias({q(i)}, {q(a)}).' for a in sorted(v.get('aliases', []))]
            for aff in v.get('affected', []):
                if aff.get('package', {}).get('name') != name: continue
                for r in aff.get('ranges', []):
                    intro = None
                    for e in r.get('events', []):
                        if 'introduced' in e: intro = e['introduced']
                        if 'fixed' in e or 'last_affected' in e:
                            fixed = e.get('fixed') or ('<=' + e['last_affected'])
                            out.append(f'advisory_range({q(i)}, {q(name)}, {q(intro or "0")}, {q(fixed)}).')
                            intro = None
                    if intro is not None:
                        out.append(f'advisory_range({q(i)}, {q(name)}, {q(intro)}, "").')
            if i in now:
                out.append(f'affects_latest(npm, {q(name)}, {q(ver)}, {q(i)}).')
        write(os.path.join(kb, 'npm', name, 'osv.rofl'),
              '-- written by rofl/scanners/npm_kb.py osv; do not edit. What OSV (api.osv.dev) says of this package:\n'
              '-- osv_checked(npm, Name, LatestVersion, Advisories, Day), advisory(npm, Name, Id, Severity, Summary) (the GitHub\n'
              '-- database\'s rating, `unrated` where it has none), advisory_alias(Id, Alias), advisory_range(Id, Name, Introduced,\n'
              '-- Fixed) ("" not fixed, "<=V" last affected), affects_latest(npm, Name, Version, Id).\n', out)

def unpack(work, name):
    meta = latest(name)
    dest = os.path.join(work, name.replace('/', '__'), meta['version'])
    if not os.path.exists(os.path.join(dest, 'package.json')):
        t = tarfile.open(fileobj=io.BytesIO(get(meta['dist']['tarball'])))
        for m in t.getmembers():
            parts = m.name.split('/', 1)
            if len(parts) < 2 or not m.isfile() or '..' in parts[1].split('/'): continue
            p = os.path.join(dest, parts[1])
            os.makedirs(os.path.dirname(p), exist_ok=True)
            with open(p, 'wb') as w: w.write(t.extractfile(m).read())
    return dest, meta['version']

def pick(e):
    if isinstance(e, str): return e
    if isinstance(e, list): return next((p for p in map(pick, e) if p), None)
    if isinstance(e, dict):
        if '.' in e: return pick(e['.'])
        for c in ('node', 'require', 'default', 'import'):
            if c in e and pick(e[c]): return pick(e[c])
    return None

def entry(dest):
    meta = json.load(open(os.path.join(dest, 'package.json')))
    for c in (pick(meta.get('exports')), meta.get('main'), 'index.js'):
        if not c: continue
        c = os.path.normpath(c[2:] if c.startswith('./') else c)
        for p in (c.replace('.min.js', '.js'), c, c + '.js', os.path.join(c, 'index.js')):
            if os.path.isfile(os.path.join(dest, p)) and re.search(r'\.(c|m)?js$', p) and not p.endswith('.min.js'):
                return p
    return None

def subpaths(dest):
    """node's subpath imports (`#name` in package.json `imports`), each to the file it means"""
    for k, v in (json.load(open(os.path.join(dest, 'package.json'))).get('imports') or {}).items():
        t = pick(v)
        if k.startswith('#') and '*' not in k and t and os.path.isfile(os.path.join(dest, t)):
            yield k, os.path.normpath(t[2:] if t.startswith('./') else t)

def ask(query, files, cache):
    # a cache of its own per package: the first question evaluates, the rest are answered from the kept world
    r = subprocess.run(['rofl', 'ask', '--json', query, '@js', DERIVE] + files, capture_output=True, text=True,
                       timeout=120, env={**os.environ, 'XDG_CACHE_HOME': cache})
    if r.returncode not in (0, 5): raise RuntimeError(f'{query}: exit {r.returncode}: {r.stderr[-300:]}')
    got = json.loads(r.stdout)
    return [[json.loads(c) if c.startswith('"') else c for c in row] for row in got['rows']]

def held(kb, name):
    """the effects.rofl of the newest version of NAME the KB holds"""
    d = os.path.join(kb, 'npm', name)
    vers = sorted((v for v in os.listdir(d) if os.path.isfile(os.path.join(d, v, 'effects.rofl'))), key=lambda v: [int(x) if x.isdigit() else x for x in re.split(r'[.-]', v)]) if os.path.isdir(d) else []
    return os.path.join(d, vers[-1], 'effects.rofl') if vers else None

def deps_of(dest):
    return sorted(json.load(open(os.path.join(dest, 'package.json'))).get('dependencies', {}))

def ordered(kb, work, names):
    deps = {n: set(deps_of(unpack(work, n)[0])) & set(names) for n in names}
    done, out = set(), []
    def visit(n, path=()):
        if n in done or n in path: return
        for d in sorted(deps[n]): visit(d, path + (n,))
        done.add(n); out.append(n)
    for n in names: visit(n)
    return out

def derive(kb, work, names):
    for name in ordered(kb, work, names):
        dest, ver = unpack(work, name)
        if os.path.exists(os.path.join(kb, 'npm', name, ver, 'kb.rofl')) and '--again' not in sys.argv: continue
        e = entry(dest)
        res = {'effect': [], 'none': [], 'open': [], 'unplaced': [], 'load': []}
        rows = [held(kb, d) for d in deps_of(dest)]
        rows = [r for r in rows if r]
        if e:
            code = os.path.join(work, name.replace('/', '__') + '.code.rofl')
            ent = os.path.join(work, name.replace('/', '__') + '.entry.rofl')
            subprocess.run(['node', '--experimental-strip-types', SCAN, dest, '--out', code], capture_output=True, timeout=300)
            open(ent, 'w').write(f'pkg_entry({q(e)}).\n' + ''.join(f'pkg_subpath({q(k)}, {q(t)}).\n' for k, t in subpaths(dest)))
            try:
                for k, query in (('effect', 'pkg_effect(K, E)'), ('none', 'pkg_none(K)'), ('open', 'pkg_open(K, R, P)'),
                                 ('unplaced', 'pkg_unplaced_at(K, F, L)'), ('load', 'pkg_load(E)')):
                    res[k] = ask(query, [ent, code] + rows, os.path.join(work, '.cache'))
            except (RuntimeError, subprocess.TimeoutExpired) as x:
                res['wall'] = str(x)[:300]
            os.remove(code)
            subprocess.run(['rm', '-rf', os.path.join(work, '.cache')])
        emit(kb, name, ver, e, res, [os.path.relpath(r, os.path.join(kb, 'npm')) for r in rows], deps_of(dest))
        print(name, ver, e, {k: len(v) for k, v in res.items() if isinstance(v, list)}, res.get('wall', ''), file=sys.stderr, flush=True)

def emit(kb, name, ver, e, r, used, deps):
    def at(k):
        if '.' not in k: return name, k
        cls, m = k.split('.', 1)
        return (f'{name}.{cls}' if cls else name), m
    eff = sorted({(*at(k), x) for k, x in r['effect']})
    has = {(a, b) for a, b, _ in eff}
    none = sorted({at(k) for (k,) in r['none']} - has)
    members = sorted({k for k, _ in r['effect']} | {k for (k,) in r['none']} | {k for k, _, _ in r['open']} | {k for k, _, _ in r['unplaced']})
    closed = {k for k, _ in r['effect']} | {k for (k,) in r['none']}
    closed -= {k for k, _, _ in r['open']} | {k for k, _, _ in r['unplaced']}
    d = os.path.join(kb, 'npm', name, ver)
    write(os.path.join(d, 'effects.rofl'),
          f'-- written by rofl/scanners/npm_kb.py derive; do not edit. What the members of {name} {ver} do outside the program,\n'
          '-- read by the JS model from the package\'s own code (rofl: domains/cs/software/code/js/packages/derive.rofl):\n'
          '-- api_effect where a member\'s function reaches the effect, api_none where every call it reaches is placed and\n'
          '-- none has an effect. A member with no row is open (kb.rofl says why). A class exported as K: its methods are\n'
          '-- the rows of the root "Package.K", the value `new` made.\n',
          [f'api_effect(javascript, {q(a)}, {q(b)}, {x}). api_effect(typescript, {q(a)}, {q(b)}, {x}).' for a, b, x in eff] +
          [f'api_none(javascript, {q(a)}, {q(b)}). api_none(typescript, {q(a)}, {q(b)}).' for a, b in none])
    kbl = [f'pkg_derived(npm, {q(name)}, {q(ver)}, {q(e or "")}, {len(members)}, {len(closed)}, {today}).']
    kbl += [f'pkg_depends(npm, {q(name)}, {q(ver)}, {q(x)}).' for x in deps]
    kbl += [f'pkg_derived_with(npm, {q(name)}, {q(ver)}, {q(u)}).' for u in used]
    kbl += [f'pkg_member(npm, {q(name)}, {q(ver)}, {q(k)}).' for k in members]
    kbl += [f'pkg_open(npm, {q(name)}, {q(ver)}, {q(k)}, {q(a)}, {q(b)}).' for k, a, b in sorted(r['open'])]
    kbl += [f'pkg_unplaced(npm, {q(name)}, {q(ver)}, {q(k)}, {q(f)}, {l}).' for k, f, l in sorted({tuple(x) for x in r['unplaced']})]
    kbl += [f'pkg_load_effect(npm, {q(name)}, {q(ver)}, {x}).' for (x,) in r['load']]
    if 'wall' in r: kbl.append(f'pkg_wall(npm, {q(name)}, {q(ver)}, {q(r["wall"])}).')
    if not e: kbl.append(f'pkg_no_entry(npm, {q(name)}, {q(ver)}).')
    write(os.path.join(d, 'kb.rofl'),
          f'-- written by rofl/scanners/npm_kb.py derive; do not edit. How far the JS model read {name} {ver}:\n'
          '-- pkg_derived(npm, Name, Version, Entry, Members, Closed, Day); pkg_depends: what its package.json depends on;\n'
          '-- pkg_derived_with: the rows of other packages it\n'
          '-- was read with; pkg_open(npm, Name, Version, Member, Root, Key): the outside call no row says that keeps the\n'
          '-- member open; pkg_unplaced(npm, Name, Version, Member, File, Line): a call the model could not place;\n'
          '-- pkg_load_effect: what loading the entry does; pkg_no_entry: no JS entry (types or a binary only).\n', kbl)

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
WORK = os.path.join(ROOT, 'domains/cs/software/code/js/packages/work.rofl')
SAYS = {'derive': 'derive the npm package {w}: it holds {n} members of others open',
        'again': 'derive {w} again with the rows of its dependencies now held ({n} members)',
        'stdlib': "say what node's {w} does in effects/typescript.rofl: {n} package members wait on it",
        'model': 'the JS model cannot place calls in {w}: {n} package members wait on it'}

def work(kb, n=3):
    """the N largest levers of work.rofl, written to KB/work/wake.rofl: each a wake the node sends to the agent"""
    js = os.path.join(ROOT, 'domains/cs/software/code/js/facts')
    files = [WORK, os.path.join(js, 'js-host.rofl'), os.path.join(js, 'js-host-surface.rofl'), os.path.join(kb, 'npm/top/top.rofl')]
    files += [os.path.join(d, f) for d, _, fs in os.walk(os.path.join(kb, 'npm')) for f in fs if f in ('kb.rofl', 'osv.rofl')]
    parked = os.path.join(kb, 'work', 'parked.rofl')
    files += [parked] if os.path.isfile(parked) else []
    r = subprocess.run(['rofl', 'ask', '--json', 'lever(K, W, N)'] + files, capture_output=True, text=True, timeout=120,
                       env={**os.environ, 'ROFL_CACHE_GB': '0'})
    rows = [[json.loads(c) if c.startswith('"') else c for c in row] for row in json.loads(r.stdout)['rows']]
    rows = sorted(rows, key=lambda r: -int(r[2]))[:n]
    lines = [f'wake({q("npm package KB (Disentinel/rofl-packages, rofl scanners/npm_kb.py): " + SAYS[k].format(w=w, n=c))}).' for k, w, c in rows]
    write(os.path.join(kb, 'work', 'wake.rofl'), '-- written by rofl/scanners/npm_kb.py work; do not edit. The largest levers of\n'
          '-- domains/cs/software/code/js/packages/work.rofl over this KB; the node sends each as a wake to the agent.\n', lines)
    return lines

if __name__ == '__main__':
    cmd, rest = sys.argv[1], sys.argv[2:]
    if cmd == 'top': top(rest[0], int(rest[1]) if len(rest) > 1 else 100)
    elif cmd == 'osv': osv(rest[0], rest[1:] or listed(rest[0]))
    elif cmd == 'derive': derive(rest[0], rest[1], [n for n in rest[2:] if n != '--again'] or listed(rest[0]))
    elif cmd == 'work': print('\n'.join(work(rest[0])))
    else: sys.exit(__doc__)
