#!/usr/bin/env python3
"""The package knowledge base of Packagist (PHP's Composer packages) as facts, written into a checkout of
Disentinel/rofl-packages (KB below), the fourth ecosystem beside npm, PyPI and crates.io (whose helpers it shares).
usage: scanners/packagist_kb.py top KB [N]       the N (100) most downloaded packages of 30 days -> KB/packagist/top/top.rofl
       scanners/packagist_kb.py osv KB           what OSV says of each package of top.rofl -> KB/packagist/<v>/<p>/osv.rofl
       scanners/packagist_kb.py derive KB WORK [NAME...]   each package's latest stable dist unpacked under WORK, the PHP
                                           its composer.json autoloads read by @php (domains/cs/software/code/php/packages/
                                           derive.rofl), leaves of the dependency graph first
                                           -> KB/packagist/<v>/<p>/<version>/{effects,kb}.rofl
       scanners/packagist_kb.py work KB          the largest levers of php/packages/work.rofl -> KB/work/packagist-wake.rofl
The ranking: packagist.org/explore/popular.json, which orders by the downloads of the last 30 days (each package's
stats.json `monthly`, kept beside it). Metadata from repo.packagist.org (Composer v2); the dist zip it names is fetched
from the Tencent Composer mirror, which serves the same archive (its zip comment is the commit Packagist names; a
mismatch is refused). A member is a public name of the package's own namespaces: a class (its construction is
(Namespace, Class), its public methods the rows of "Namespace.Class") or a function (namespaced: (Namespace, f); global:
(f, "") and ("\\f", "") as graph/effects/php.rofl writes PHP's own)."""
import json, os, re, subprocess, sys, zipfile, io, time, resource
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from npm_kb import get, write, q, today

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
PHP = os.path.join(ROOT, 'domains/cs/software/code/php')
DERIVE = os.path.join(PHP, 'packages/derive.rofl')
WORKR = os.path.join(PHP, 'packages/work.rofl')
TS_TREE = os.path.join(ROOT, 'domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree')
POPULAR = 'https://packagist.org/explore/popular.json?per_page=100'
MIRROR = 'https://mirrors.tencent.com/repository/composer'
SKIP = {'tests', 'test', 'Tests', 'Test', 'docs', 'doc', 'examples', 'benchmarks', 'bench', 'fixtures', 'Fixtures',
        'stubs', 'vendor', 'bin'}

def top(kb, n):
    d = json.loads(get(POPULAR.replace('100', str(n))))
    out = []
    for i, p in enumerate(d['packages'][:n], 1):
        m = json.loads(get(f'https://packagist.org/packages/{p["name"]}/stats.json'))['downloads']['monthly']
        out.append(f'top_package(packagist, {i}, {q(p["name"])}, {m}, {q("30 days to " + str(today))}).')
    write(os.path.join(kb, 'packagist/top/top.rofl'),
          f'-- written by rofl/scanners/packagist_kb.py top; do not edit. The {n} most downloaded packages of Packagist\n'
          f'-- over the 30 days to {today} (packagist.org/explore/popular.json, ordered by them; Downloads is each\n'
          '-- package\'s stats.json `monthly`).\n-- top_package(Ecosystem, Rank, Name, Downloads, Period)\n', out)

def listed(kb):
    return re.findall(r'^top_package\(packagist, \d+, "([^"]+)"', open(os.path.join(kb, 'packagist/top/top.rofl')).read(), re.M)

def expand(vs):
    """Composer v2's minified list: each version states only what changed since the one before"""
    out, cur = [], {}
    for v in vs:
        cur = {**cur, **v}
        cur = {k: x for k, x in cur.items() if x != '__unset'}
        out.append(dict(cur))
    return out

META = {}
def meta(name):
    """the latest stable release (no -RC, -beta), as repo.packagist.org states it"""
    if name not in META:
        vs = expand(json.loads(get(f'https://repo.packagist.org/p2/{name}.json'))['packages'][name])
        META[name] = next((v for v in vs if '-' not in v['version_normalized']), vs[0])
    return META[name]

def vers(m):
    return m['version'].lstrip('v')

def osv(kb, names):
    for name in names:
        ver = vers(meta(name))
        pkg = {'name': name, 'ecosystem': 'Packagist'}
        ids = [v['id'] for v in json.loads(get('https://api.osv.dev/v1/query', {'package': pkg})).get('vulns', [])]
        now = {v['id'] for v in json.loads(get('https://api.osv.dev/v1/query', {'version': ver, 'package': pkg})).get('vulns', [])}
        out = [f'osv_checked(packagist, {q(name)}, {q(ver)}, {len(ids)}, {today}).']
        for i in sorted(ids):
            v = json.loads(get(f'https://api.osv.dev/v1/vulns/{i}'))
            sev = (v.get('database_specific') or {}).get('severity') or 'unrated'
            out.append(f'advisory(packagist, {q(name)}, {q(i)}, {sev.lower()}, {q(v.get("summary") or v.get("details", "")[:200])}).')
            out += [f'advisory_alias({q(i)}, {q(a)}).' for a in sorted(v.get('aliases', []))]
            for aff in v.get('affected', []):
                if aff.get('package', {}).get('name', '').lower() != name: continue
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
                out.append(f'affects_latest(packagist, {q(name)}, {q(ver)}, {q(i)}).')
        write(os.path.join(kb, 'packagist', name, 'osv.rofl'),
              '-- written by rofl/scanners/packagist_kb.py osv; do not edit. What OSV (api.osv.dev, ecosystem Packagist)\n'
              '-- says of this package: osv_checked(packagist, Name, LatestVersion, Advisories, Day), advisory(packagist,\n'
              '-- Name, Id, Severity, Summary), advisory_alias(Id, Alias), advisory_range(Id, Name, Introduced, Fixed) (""\n'
              '-- not fixed, "<=V" last affected), affects_latest(packagist, Name, Version, Id).\n', out)
        print(name, ver, len(ids), len(now), file=sys.stderr, flush=True)

def autoloaded(m):
    """the directories and files composer.json autoloads: psr-4, psr-0, classmap, files"""
    a = m.get('autoload') or {}
    out = []
    for kind in ('psr-4', 'psr-0'):
        for _, ds in (a.get(kind) or {}).items():
            out += ds if isinstance(ds, list) else [ds]
    out += a.get('classmap') or []
    out += a.get('files') or []
    return [x.strip('/') if x not in ('', '.', './') else '' for x in out]

def keep(rel, roots):
    parts = rel.split('/')
    return rel.endswith('.php') and '..' not in parts and not rel.startswith('/') \
        and not any(p in SKIP for p in parts[:-1]) \
        and any(r == '' or rel == r or rel.startswith(r + '/') for r in roots)

def fetch(url, tries=4):
    for i in range(tries):
        try:
            return get(url)
        except Exception:
            if i == tries - 1: raise
            time.sleep(2 ** i)

def unpack(work, name):
    m = meta(name)
    ver = vers(m)
    dest = os.path.join(work, name, ver)
    if not os.path.isdir(dest):
        dist = m.get('dist') or {}
        if not dist.get('reference'):
            os.makedirs(dest)
            return dest, ver, m, None
        z = zipfile.ZipFile(io.BytesIO(fetch(f'{MIRROR}/{name}/{m["version"]}/{name.replace("/", "-")}-{m["version"]}.zip')))
        said = z.comment.decode().strip()
        if said and said != dist['reference']:
            raise RuntimeError(f'{name} {ver}: the mirror\'s zip is of {said}, Packagist names {dist["reference"]}')
        roots = autoloaded(m)
        for n in z.namelist():
            if n.endswith('/'): continue
            rel = n.split('/', 1)[1] if '/' in n else n
            if not keep(rel, roots): continue
            p = os.path.join(dest, rel)
            os.makedirs(os.path.dirname(p), exist_ok=True)
            with open(p, 'wb') as w: w.write(z.read(n))
        open(os.path.join(dest, '.from'), 'w').write(f'{name} {m["version"]} {dist["reference"]}')
    frm = os.path.join(dest, '.from')
    return dest, ver, m, open(frm).read() if os.path.exists(frm) else None

def files(dest):
    for d, dirs, fs in os.walk(dest):
        dirs[:] = sorted(x for x in dirs if not x.startswith('.'))
        for f in sorted(fs):
            if f.endswith('.php'): yield os.path.relpath(os.path.join(d, f), dest)

def deps_of(m):
    return sorted(x.lower() for x in (m.get('require') or {}) if '/' in x)

def namespaces_of(m):
    """the namespaces composer.json autoloads by PSR-4 and PSR-0, as paths (`Monolog`, `Symfony/Polyfill/Mbstring`)"""
    a = m.get('autoload') or {}
    return sorted({k.strip('\\').replace('\\', '/') for kind in ('psr-4', 'psr-0') for k in (a.get(kind) or {}) if k.strip('\\')})

def held(kb, name):
    d = os.path.join(kb, 'packagist', name)
    vs = sorted((v for v in os.listdir(d) if os.path.isfile(os.path.join(d, v, 'effects.rofl'))),
                key=lambda v: [int(x) if x.isdigit() else x for x in re.split(r'[.-]', v)]) if os.path.isdir(d) else []
    return os.path.join(d, vs[-1], 'effects.rofl') if vs else None

def ordered(names):
    deps = {n: set(deps_of(meta(n))) & set(names) for n in names}
    done, out = set(), []
    def visit(n, path=()):
        if n in done or n in path: return
        for d in sorted(deps[n]): visit(d, path + (n,))
        done.add(n); out.append(n)
    for n in names: visit(n)
    return out

def ask(query, fs, kept):
    r = subprocess.run(['rofl', 'ask', '--json', query, '--kept', kept, '@php', DERIVE] + fs, capture_output=True,
                       text=True, timeout=120, env={**os.environ, 'ROFL_CACHE_GB': '0'})
    got = json.loads(r.stdout) if r.returncode in (0, 5) and r.stdout.strip() else {}
    if r.returncode not in (0, 5) or got.get('partial'):
        raise RuntimeError(f'{query}: exit {r.returncode}{" partial" if got.get("partial") else ""}: {r.stderr[-300:]}')
    return [[json.loads(c) if c.startswith('"') else c for c in row] for row in got['rows']]

QUERIES = (('effect', 'pkg_effect(S, K, E)'), ('none', 'pkg_none(S, K)'), ('open', 'pkg_open(S, K, R, P)'),
           ('unplaced', 'pkg_unplaced_at(S, K, F, L)'), ('via', 'pkg_via(S, K, Q)'), ('load', 'pkg_load(E)'))

def derive(kb, work, names):
    for name in ordered(names):
        dest, ver, m, frm = unpack(work, name)
        if os.path.exists(os.path.join(kb, 'packagist', name, ver, 'kb.rofl')) and '--again' not in sys.argv: continue
        fs = list(files(dest))
        res = {k: [] for k, _ in QUERIES}
        rows = [r for r in (held(kb, d) for d in deps_of(m)) if r]
        cost = {}
        if fs:
            flat = name.replace('/', '.')
            code = os.path.join(work, flat + '.code.rofl')
            ent = os.path.join(work, flat + '.files.rofl')
            kept = os.path.join(work, flat + '.vol')
            subprocess.run([TS_TREE, dest, '--out', code, '--lang', 'php'], capture_output=True, timeout=300)
            open(ent, 'w').write(''.join(f'pkg_file({q(f)}).\n' for f in fs))
            t0 = time.time()
            try:
                for k, query in QUERIES:
                    res[k] = ask(query, [ent, code] + rows, kept)
            except (RuntimeError, subprocess.TimeoutExpired) as x:
                res['wall'] = str(x)[:300]
            cost = {'s': round(time.time() - t0, 1), 'mb': resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss // 1024}
            for f in (code, kept): subprocess.run(['rm', '-rf', f])
        emit(kb, name, ver, frm, res, [os.path.relpath(r, os.path.join(kb, 'packagist')) for r in rows], deps_of(m), len(fs), namespaces_of(m))
        print(name, ver, len(fs), {k: len(v) for k, v in res.items() if isinstance(v, list)}, cost, res.get('wall', ''),
              file=sys.stderr, flush=True)

def rows_of(s, k):
    """a member as a row of the effect table: a global function is (f, "") and ("\\f", "")"""
    return [(k, ''), ('\\' + k, '')] if s == '' else [(s, k)]

def emit(kb, name, ver, frm, r, used, deps, nfiles, namespaces):
    eff = sorted({tuple(x) for x in r['effect']})
    has = {(s, k) for s, k, _ in eff}
    opened = {(s, k) for s, k, _, _ in r['open']} | {(s, k) for s, k, _, _ in r['unplaced']} | {(s, k) for s, k, _ in r['via']}
    none = sorted({tuple(x) for x in r['none']} - has - opened)
    members = sorted(has | {tuple(x) for x in r['none']} | opened)
    closed = (has | set(none)) - opened
    mods = sorted({s for s, _ in members if '.' not in s})
    d = os.path.join(kb, 'packagist', name, ver)
    write(os.path.join(d, 'effects.rofl'),
          f'-- written by rofl/scanners/packagist_kb.py derive; do not edit. What the members of {name} {ver} do outside\n'
          '-- the program, read by @php from the package\'s own code (rofl: domains/cs/software/code/php/packages/derive.rofl):\n'
          '-- api_effect where a member\'s function reaches the effect, api_none where every call it reaches is placed and\n'
          '-- none has an effect. A member with no row is open (kb.rofl says why). Roots are namespaces as paths (`A/B`); a\n'
          '-- class C of namespace N: constructing it is (N, C), its public methods the rows of the root "N.C".\n',
          [f'api_effect(php, {q(a)}, {q(b)}, {x}).' for s, k, x in eff if (s, k) not in opened for a, b in rows_of(s, k)] +
          [f'api_none(php, {q(a)}, {q(b)}).' for s, k in none for a, b in rows_of(s, k)])
    def per(rows, key):
        n = {}
        for x in {tuple(x) for x in rows}: n[key(x)] = n.get(key(x), 0) + 1
        return sorted(n.items())
    kbl = [f'pkg_derived(packagist, {q(name)}, {q(ver)}, {q(frm or "")}, {len(members)}, {len(closed)}, {today}).']
    kbl += [f'pkg_module(packagist, {q(name)}, {q(ver)}, {q(s)}).' for s in mods]
    kbl += [f'pkg_namespace(packagist, {q(name)}, {q(ver)}, {q(x)}).' for x in namespaces]
    kbl += [f'pkg_depends(packagist, {q(name)}, {q(ver)}, {q(x)}).' for x in deps]
    kbl += [f'pkg_derived_with(packagist, {q(name)}, {q(ver)}, {q(u)}).' for u in used]
    kbl += [f'pkg_open_at(packagist, {q(name)}, {q(ver)}, {q(a)}, {q(b)}, {n}).' for (a, b), n in per(r['open'], lambda x: (x[2], x[3]))]
    kbl += [f'pkg_unplaced_at(packagist, {q(name)}, {q(ver)}, {q(w)}, {n}).' for (w,), n in per(r['unplaced'], lambda x: (f'{x[2]}:{x[3]}',))]
    kbl += [f'pkg_via(packagist, {q(name)}, {q(ver)}, {q(g)}, {n}).' for (g,), n in per(r['via'], lambda x: (x[2],))]
    kbl += [f'pkg_load_effect(packagist, {q(name)}, {q(ver)}, {x}).' for (x,) in r['load']]
    if 'wall' in r: kbl.append(f'pkg_wall(packagist, {q(name)}, {q(ver)}, {q(r["wall"])}).')
    if not nfiles: kbl.append(f'pkg_no_entry(packagist, {q(name)}, {q(ver)}).')
    write(os.path.join(d, 'kb.rofl'),
          f'-- written by rofl/scanners/packagist_kb.py derive; do not edit. How far @php read {name} {ver}:\n'
          '-- pkg_derived(packagist, Name, Version, From, Members, Closed, Day): From the dist read (name, version, commit),\n'
          '-- a member a public class or function of a namespace the package declares; pkg_module: such a namespace;\n'
          '-- pkg_namespace: a namespace its composer.json autoloads (PSR-4, PSR-0), by which a root is known as the package\'s;\n'
          '-- pkg_depends: what it requires (packages, not php or ext-*); pkg_derived_with: the rows of other packages it\n'
          '-- was read with. Why the open members are open, counted: pkg_open_at(packagist, Name, Version, Root, Key, N): N\n'
          '-- members call Key of Root, which no row says; pkg_unplaced_at(packagist, Name, Version, "File:Line", N): N\n'
          '-- members make the call there the model could not place; pkg_via(packagist, Name, Version, Fn, N): N members\n'
          '-- call the package\'s function Fn, which is open; pkg_load_effect: what loading its files does (top-level\n'
          '-- code, Composer\'s `files`); pkg_no_entry: no PHP autoloaded.\n', kbl)

SAYS = {'derive': 'derive the Packagist package {w}: it holds {n} members of others open',
        'again': 'derive {w} again with the rows of its dependencies now held ({n} members)',
        'stdlib': "say what PHP's {w} does (@php, php-effects.rofl or graph/effects/php.rofl): {n} members wait on it",
        'model': '@php cannot place calls in {w}: {n} members wait on it'}

def work(kb, n=3):
    fs = [WORKR, os.path.join(PHP, 'facts/php-surface.rofl'), os.path.join(kb, 'packagist/top/top.rofl')]
    fs += [os.path.join(d, f) for d, _, xs in os.walk(os.path.join(kb, 'packagist')) for f in xs if f in ('kb.rofl', 'osv.rofl')]
    parked = os.path.join(kb, 'work', 'packagist-parked.rofl')
    fs += [parked] if os.path.isfile(parked) else []
    r = subprocess.run(['rofl', 'ask', '--json', 'lever(K, W, N)'] + fs, capture_output=True, text=True, timeout=120,
                       env={**os.environ, 'ROFL_CACHE_GB': '0'})
    rows = [[json.loads(c) if c.startswith('"') else c for c in row] for row in json.loads(r.stdout)['rows']]
    rows = sorted(rows, key=lambda r: -int(r[2]))[:n]
    lines = [f'wake({q("Packagist package KB (Disentinel/rofl-packages, rofl scanners/packagist_kb.py): " + SAYS[k].format(w=w, n=c))}).'
             for k, w, c in rows]
    write(os.path.join(kb, 'work', 'packagist-wake.rofl'), '-- written by rofl/scanners/packagist_kb.py work; do not edit.\n'
          '-- The largest levers of domains/cs/software/code/php/packages/work.rofl over this KB.\n', lines)
    return lines

if __name__ == '__main__':
    cmd, rest = sys.argv[1], sys.argv[2:]
    if cmd == 'top': top(rest[0], int(rest[1]) if len(rest) > 1 else 100)
    elif cmd == 'osv': osv(rest[0], rest[1:] or listed(rest[0]))
    elif cmd == 'derive': derive(rest[0], rest[1], [n for n in rest[2:] if n != '--again'] or listed(rest[0]))
    elif cmd == 'work': print('\n'.join(work(rest[0])))
    else: sys.exit(__doc__)
