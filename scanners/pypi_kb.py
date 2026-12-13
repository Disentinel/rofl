#!/usr/bin/env python3
"""The package knowledge base of PyPI as facts, written into a checkout of Disentinel/rofl-packages (KB below), the
second ecosystem beside npm (scanners/npm_kb.py, whose helpers it shares).
usage: scanners/pypi_kb.py top KB [N]       the N (100) most downloaded projects of 30 days -> KB/pypi/top/top.rofl
       scanners/pypi_kb.py osv KB           what OSV says of each project of top.rofl -> KB/pypi/<name>/osv.rofl
       scanners/pypi_kb.py derive KB WORK [NAME...]   each project's latest wheel (its sdist where it has none) unpacked
                                           under WORK, its own Python read by @python
                                           (domains/cs/software/code/python/packages/derive.rofl), leaves of the
                                           dependency graph first -> KB/pypi/<name>/<version>/{effects,kb}.rofl
       scanners/pypi_kb.py work KB          the largest levers of python/packages/work.rofl -> KB/work/pypi-wake.rofl
The ranking: hugovk/top-pypi-packages (ClickHouse over PyPI's BigQuery downloads, 30 days), the snapshot of TOP.
A project is named as PyPI normalizes it (PEP 503); the modules it gives are named as an import writes them, `.` as
`/` (`yaml`, `dateutil/parser`), the roots of the rows of the effect table (graph/effects/python.rofl)."""
import json, os, re, subprocess, sys, zipfile, tarfile, io, time, resource
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from npm_kb import get, write, q, today

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
PY = os.path.join(ROOT, 'domains/cs/software/code/python')
DERIVE = os.path.join(PY, 'packages/derive.rofl')
WORKR = os.path.join(PY, 'packages/work.rofl')
TS_TREE = os.path.join(ROOT, 'domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree')
TOP = 'https://raw.githubusercontent.com/hugovk/top-pypi-packages/main/top-pypi-packages.min.json'
SKIP = {'tests', 'test', 'testing', 'docs', 'examples', 'benchmarks', '__pycache__'}

norm = lambda n: re.sub(r'[-_.]+', '-', n).lower()

def top(kb, n):
    d = json.loads(get(TOP))
    period = '30 days to ' + d['last_update'][:10]
    write(os.path.join(kb, 'pypi/top/top.rofl'),
          f'-- written by rofl/scanners/pypi_kb.py top; do not edit. The {n} most downloaded projects of PyPI over\n'
          f'-- {period} (hugovk/top-pypi-packages, {d["source"]} over PyPI\'s download log, updated {d["last_update"]}).\n'
          '-- top_package(Ecosystem, Rank, Name, Downloads, Period)\n',
          [f'top_package(pypi, {i}, {q(norm(r["project"]))}, {r["download_count"]}, {q(period)}).'
           for i, r in enumerate(d['rows'][:n], 1)])

def listed(kb):
    return re.findall(r'^top_package\(pypi, \d+, "([^"]+)"', open(os.path.join(kb, 'pypi/top/top.rofl')).read(), re.M)

def meta(name):
    return json.loads(get(f'https://pypi.org/pypi/{name}/json'))

def osv(kb, names):
    for name in names:
        ver = meta(name)['info']['version']
        pkg = {'name': name, 'ecosystem': 'PyPI'}
        ids = [v['id'] for v in json.loads(get('https://api.osv.dev/v1/query', {'package': pkg})).get('vulns', [])]
        now = {v['id'] for v in json.loads(get('https://api.osv.dev/v1/query', {'version': ver, 'package': pkg})).get('vulns', [])}
        out = [f'osv_checked(pypi, {q(name)}, {q(ver)}, {len(ids)}, {today}).']
        for i in sorted(ids):
            v = json.loads(get(f'https://api.osv.dev/v1/vulns/{i}'))
            sev = (v.get('database_specific') or {}).get('severity') or 'unrated'
            out.append(f'advisory(pypi, {q(name)}, {q(i)}, {sev.lower()}, {q(v.get("summary") or v.get("details", "")[:200])}).')
            out += [f'advisory_alias({q(i)}, {q(a)}).' for a in sorted(v.get('aliases', []))]
            for aff in v.get('affected', []):
                if norm(aff.get('package', {}).get('name', '')) != name: continue
                for r in aff.get('ranges', []):
                    if r.get('type') == 'GIT': continue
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
                out.append(f'affects_latest(pypi, {q(name)}, {q(ver)}, {q(i)}).')
        write(os.path.join(kb, 'pypi', name, 'osv.rofl'),
              '-- written by rofl/scanners/pypi_kb.py osv; do not edit. What OSV (api.osv.dev, ecosystem PyPI) says of\n'
              '-- this project: osv_checked(pypi, Name, LatestVersion, Advisories, Day), advisory(pypi, Name, Id, Severity,\n'
              '-- Summary), advisory_alias(Id, Alias), advisory_range(Id, Name, Introduced, Fixed) ("" not fixed, "<=V" last\n'
              '-- affected), affects_latest(pypi, Name, Version, Id).\n', out)
        print(name, ver, len(ids), len(now), file=sys.stderr, flush=True)

def wheel(m):
    """the file to read: a pure wheel, else one for CPython on 64-bit Linux, else the sdist"""
    files = m['urls']
    rank = lambda f: (0 if f['filename'].endswith('-none-any.whl') else
                      1 if f['packagetype'] == 'bdist_wheel' and 'manylinux' in f['filename'] and 'x86_64' in f['filename']
                      and re.search(r'-cp31[234]-', f['filename']) else
                      2 if f['packagetype'] == 'sdist' else 9)
    files = sorted(files, key=rank)
    return files[0] if files and rank(files[0]) < 9 else None

def keep(path):
    parts = path.split('/')
    return path.endswith('.py') and not any(p in SKIP or p.endswith('.dist-info') or p.endswith('.data') for p in parts[:-1]) \
        and '..' not in parts and not path.startswith('/')

def unpack(work, name):
    m = meta(name)
    ver = m['info']['version']
    dest = os.path.join(work, name, ver)
    if not os.path.isdir(dest):
        f = wheel(m)
        os.makedirs(dest)
        if f is None: return dest, ver, m, None
        data = get(f['url'])
        if f['filename'].endswith('.whl'):
            z = zipfile.ZipFile(io.BytesIO(data))
            members = [(n, lambda n=n: z.read(n)) for n in z.namelist()]
        else:
            t = tarfile.open(fileobj=io.BytesIO(data))
            raw = [x for x in t.getmembers() if x.isfile()]
            # an sdist: the tree below its top directory, below `src/` where it keeps its packages there
            strip = lambda n: n.split('/', 1)[1] if '/' in n else n
            names = [strip(x.name) for x in raw]
            src = any(n.startswith('src/') and n.endswith('/__init__.py') for n in names)
            members = [((n[4:] if src and n.startswith('src/') else n), lambda x=x: t.extractfile(x).read())
                       for n, x in zip(names, raw) if not src or n.startswith('src/')]
        for n, read in members:
            if not keep(n): continue
            p = os.path.join(dest, n)
            os.makedirs(os.path.dirname(p), exist_ok=True)
            with open(p, 'wb') as w: w.write(read())
        open(os.path.join(dest, '.from'), 'w').write(f['filename'])
    return dest, ver, m, open(os.path.join(dest, '.from')).read() if os.path.exists(os.path.join(dest, '.from')) else None

def modules(dest):
    """each public module the project gives, as an import names it (no part of its path private), and its file"""
    for d, dirs, fs in os.walk(dest):
        dirs[:] = sorted(x for x in dirs if x not in SKIP and not x.startswith(('.', '_')))
        rel = os.path.relpath(d, dest)
        parts = [] if rel == '.' else rel.split('/')
        for f in sorted(fs):
            if not f.endswith('.py') or f.startswith('_') and f != '__init__.py' or f in ('setup.py', 'conftest.py'): continue
            mod = parts + ([] if f == '__init__.py' else [f[:-3]])
            if mod: yield '/'.join(mod), os.path.join(rel, f) if parts else f

def deps_of(m):
    out = set()
    for r in m['info'].get('requires_dist') or []:
        if 'extra ==' in r or 'extra==' in r: continue
        out.add(norm(re.match(r'[A-Za-z0-9._-]+', r).group(0)))
    return sorted(out)

def held(kb, name):
    d = os.path.join(kb, 'pypi', name)
    vers = sorted((v for v in os.listdir(d) if os.path.isfile(os.path.join(d, v, 'effects.rofl'))),
                  key=lambda v: [int(x) if x.isdigit() else x for x in re.split(r'[.-]', v)]) if os.path.isdir(d) else []
    return os.path.join(d, vers[-1], 'effects.rofl') if vers else None

def ordered(work, names):
    deps = {n: set(deps_of(unpack(work, n)[2])) & set(names) for n in names}
    done, out = set(), []
    def visit(n, path=()):
        if n in done or n in path: return
        for d in sorted(deps[n]): visit(d, path + (n,))
        done.add(n); out.append(n)
    for n in names: visit(n)
    return out

def ask(query, files, kept):
    r = subprocess.run(['rofl', 'ask', '--json', query, '--kept', kept, '@python', DERIVE] + files, capture_output=True,
                       text=True, timeout=120, env={**os.environ, 'ROFL_CACHE_GB': '0'})
    got = json.loads(r.stdout) if r.returncode in (0, 5) and r.stdout.strip() else {}
    if r.returncode not in (0, 5) or got.get('partial'):
        raise RuntimeError(f'{query}: exit {r.returncode}{" partial" if got.get("partial") else ""}: {r.stderr[-300:]}')
    return [[json.loads(c) if c.startswith('"') else c for c in row] for row in got['rows']]

QUERIES = (('effect', 'pkg_effect(S, K, E)'), ('none', 'pkg_none(S, K)'), ('open', 'pkg_open(S, K, R, P)'),
           ('unplaced', 'pkg_unplaced_at(S, K, F, L)'), ('via', 'pkg_via(S, K, Q)'), ('load', 'pkg_load(E)'))

def derive(kb, work, names):
    for name in ordered(work, names):
        dest, ver, m, frm = unpack(work, name)
        if os.path.exists(os.path.join(kb, 'pypi', name, ver, 'kb.rofl')) and '--again' not in sys.argv: continue
        mods = list(modules(dest))
        res = {k: [] for k, _ in QUERIES}
        rows = [r for r in (held(kb, d) for d in deps_of(m)) if r]
        cost = {}
        if mods:
            code = os.path.join(work, name + '.code.rofl')
            ent = os.path.join(work, name + '.mods.rofl')
            kept = os.path.join(work, name + '.vol')
            subprocess.run([TS_TREE, dest, '--out', code, '--lang', 'python'], capture_output=True, timeout=300)
            open(ent, 'w').write(''.join(f'pkg_module({q(s)}, {q(f)}).\n' for s, f in mods))
            t0, r0 = time.time(), resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
            try:
                for k, query in QUERIES:
                    res[k] = ask(query, [ent, code] + rows, kept)
            except (RuntimeError, subprocess.TimeoutExpired) as x:
                res['wall'] = str(x)[:300]
            cost = {'s': round(time.time() - t0, 1), 'mb': resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss // 1024}
            for f in (code, kept): subprocess.run(['rm', '-rf', f])
        emit(kb, name, ver, frm, mods, res, [os.path.relpath(r, os.path.join(kb, 'pypi')) for r in rows], deps_of(m))
        print(name, ver, len(mods), {k: len(v) for k, v in res.items() if isinstance(v, list)}, cost, res.get('wall', ''),
              file=sys.stderr, flush=True)

def emit(kb, name, ver, frm, mods, r, used, deps):
    eff = sorted({tuple(x) for x in r['effect']})
    has = {(s, k) for s, k, _ in eff}
    opened = {(s, k) for s, k, _, _ in r['open']} | {(s, k) for s, k, _, _ in r['unplaced']} | {(s, k) for s, k, _ in r['via']}
    none = sorted({tuple(x) for x in r['none']} - has - opened)
    members = sorted(has | {tuple(x) for x in r['none']} | opened)
    closed = (has | set(none)) - opened
    d = os.path.join(kb, 'pypi', name, ver)
    write(os.path.join(d, 'effects.rofl'),
          f'-- written by rofl/scanners/pypi_kb.py derive; do not edit. What the members of {name} {ver} do outside the\n'
          '-- program, read by @python from the project\'s own code (rofl: domains/cs/software/code/python/packages/derive.rofl):\n'
          '-- api_effect where a member\'s function reaches the effect, api_none where every call it reaches is placed and\n'
          '-- none has an effect. A member with no row is open (kb.rofl says why). Roots are modules as an import names\n'
          '-- them (`a/b`); a class C of module M: constructing it is (M, C), its methods the rows of the root "M.C".\n',
          [f'api_effect(python, {q(s)}, {q(k)}, {x}).' for s, k, x in eff if (s, k) not in opened] +
          [f'api_none(python, {q(s)}, {q(k)}).' for s, k in none])
    def per(rows, key):
        n = {}
        for x in {tuple(x) for x in rows}: n[key(x)] = n.get(key(x), 0) + 1
        return sorted(n.items())
    kbl = [f'pkg_derived(pypi, {q(name)}, {q(ver)}, {q(frm or "")}, {len(members)}, {len(closed)}, {today}).']
    kbl += [f'pkg_module(pypi, {q(name)}, {q(ver)}, {q(s)}).' for s, _ in mods]
    kbl += [f'pkg_depends(pypi, {q(name)}, {q(ver)}, {q(x)}).' for x in deps]
    kbl += [f'pkg_derived_with(pypi, {q(name)}, {q(ver)}, {q(u)}).' for u in used]
    kbl += [f'pkg_open_at(pypi, {q(name)}, {q(ver)}, {q(a)}, {q(b)}, {n}).' for (a, b), n in per(r['open'], lambda x: (x[2], x[3]))]
    kbl += [f'pkg_unplaced_at(pypi, {q(name)}, {q(ver)}, {q(w)}, {n}).' for (w,), n in per(r['unplaced'], lambda x: (f'{x[2]}:{x[3]}',))]
    kbl += [f'pkg_via(pypi, {q(name)}, {q(ver)}, {q(g)}, {n}).' for (g,), n in per(r['via'], lambda x: (x[2],))]
    kbl += [f'pkg_load_effect(pypi, {q(name)}, {q(ver)}, {x}).' for (x,) in r['load']]
    if 'wall' in r: kbl.append(f'pkg_wall(pypi, {q(name)}, {q(ver)}, {q(r["wall"])}).')
    if not mods: kbl.append(f'pkg_no_entry(pypi, {q(name)}, {q(ver)}).')
    write(os.path.join(d, 'kb.rofl'),
          f'-- written by rofl/scanners/pypi_kb.py derive; do not edit. How far @python read {name} {ver}:\n'
          '-- pkg_derived(pypi, Name, Version, File, Members, Closed, Day): File the wheel or sdist read, a member a\n'
          '-- public name of a public module (one re-exported is a member of each module that gives it); pkg_module: such a\n'
          '-- module; pkg_depends: what it requires (no extras); pkg_derived_with: the rows of other projects it was read\n'
          '-- with. Why the open members are open, counted: pkg_open_at(pypi, Name, Version, Root, Key, N): N members call\n'
          '-- Key of Root, which no row says; pkg_unplaced_at(pypi, Name, Version, "File:Line", N): N members make the call\n'
          '-- there the model could not place; pkg_via(pypi, Name, Version, Fn, N): N members call the project\'s\n'
          '-- function Fn, which is open; pkg_load_effect: what importing its modules does; pkg_no_entry: no Python read.\n', kbl)

SAYS = {'derive': 'derive the PyPI project {w}: it holds {n} members of others open',
        'again': 'derive {w} again with the rows of its dependencies now held ({n} members)',
        'stdlib': "say what Python's {w} does (@python, stdlib-effects.rofl or graph/effects/python.rofl): {n} members wait on it",
        'model': '@python cannot place calls in {w}: {n} members wait on it'}

def work(kb, n=3):
    files = [WORKR, os.path.join(PY, 'facts/stdlib-surface.rofl'), os.path.join(kb, 'pypi/top/top.rofl')]
    files += [os.path.join(d, f) for d, _, fs in os.walk(os.path.join(kb, 'pypi')) for f in fs if f in ('kb.rofl', 'osv.rofl')]
    parked = os.path.join(kb, 'work', 'pypi-parked.rofl')
    files += [parked] if os.path.isfile(parked) else []
    r = subprocess.run(['rofl', 'ask', '--json', 'lever(K, W, N)'] + files, capture_output=True, text=True, timeout=120,
                       env={**os.environ, 'ROFL_CACHE_GB': '0'})
    rows = [[json.loads(c) if c.startswith('"') else c for c in row] for row in json.loads(r.stdout)['rows']]
    rows = sorted(rows, key=lambda r: -int(r[2]))[:n]
    lines = [f'wake({q("PyPI package KB (Disentinel/rofl-packages, rofl scanners/pypi_kb.py): " + SAYS[k].format(w=w, n=c))}).' for k, w, c in rows]
    write(os.path.join(kb, 'work', 'pypi-wake.rofl'), '-- written by rofl/scanners/pypi_kb.py work; do not edit. The largest\n'
          '-- levers of domains/cs/software/code/python/packages/work.rofl over this KB.\n', lines)
    return lines

if __name__ == '__main__':
    cmd, rest = sys.argv[1], sys.argv[2:]
    if cmd == 'top': top(rest[0], int(rest[1]) if len(rest) > 1 else 100)
    elif cmd == 'osv': osv(rest[0], rest[1:] or listed(rest[0]))
    elif cmd == 'derive': derive(rest[0], rest[1], [n for n in rest[2:] if n != '--again'] or listed(rest[0]))
    elif cmd == 'work': print('\n'.join(work(rest[0])))
    else: sys.exit(__doc__)
