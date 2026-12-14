#!/usr/bin/env python3
"""The package knowledge base of crates.io as facts, written into a checkout of Disentinel/rofl-packages (KB below), the
third ecosystem beside npm and PyPI (scanners/npm_kb.py, scanners/pypi_kb.py, whose helpers it shares).
usage: scanners/crates_kb.py top KB [N]       the N (100) crates of the most recent downloads -> KB/crates/top/top.rofl
       scanners/crates_kb.py osv KB           what OSV says of each crate of top.rofl -> KB/crates/<name>/osv.rofl
       scanners/crates_kb.py derive KB WORK [NAME...]   each crate's latest .crate unpacked under WORK, its library read
                                           by @rust with @rust_std (domains/cs/software/code/rust/packages/derive.rofl),
                                           leaves of the dependency graph first -> KB/crates/<name>/<version>/{effects,kb}.rofl
       scanners/crates_kb.py work KB          the largest levers of rust/packages/work.rofl -> KB/work/crates-wake.rofl
The ranking: crates.io's own `recent_downloads` (its last 90 days), read the day `top` runs: what is built now, not
what was built in 2016. A crate's rows are keyed as a program that depends on it writes the path: its library's name
(`regex_syntax`) and the public module or type a function is reached by (`serde_json`, `serde_json::Value`)."""
import json, os, re, subprocess, sys, tarfile, io, time, resource, tomllib, datetime
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from npm_kb import write, q, today
import urllib.request

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
RS = os.path.join(ROOT, 'domains/cs/software/code/rust')
DERIVE = os.path.join(RS, 'packages/derive.rofl')
WORKR = os.path.join(RS, 'packages/work.rofl')
RS_TREE = os.path.join(RS, 'scanner/rs_tree/target/release/rs_tree')
API = 'https://crates.io/api/v1'
UA = {'User-Agent': 'rofl-packages-kb (https://github.com/Disentinel/rofl)'}

def get(url, body=None):
    h = dict(UA, **({'Content-Type': 'application/json'} if body else {}))
    req = urllib.request.Request(url, data=json.dumps(body).encode() if body else None, headers=h)
    for i in range(4):
        try:
            with urllib.request.urlopen(req, timeout=120) as r:
                return r.read()
        except OSError:
            if i == 3: raise
            time.sleep(2 ** i)

def top(kb, n):
    rows = []
    for page in range(1, (n + 99) // 100 + 1):
        rows += json.loads(get(f'{API}/crates?sort=recent-downloads&per_page=100&page={page}'))['crates']
        time.sleep(1)
    day = datetime.date.today().isoformat()
    period = f'90 days to {day}'
    write(os.path.join(kb, 'crates/top/top.rofl'),
          f'-- written by rofl/scanners/crates_kb.py top; do not edit. The {n} crates of crates.io with the most downloads\n'
          f'-- over its last 90 days (crates.io API, sort=recent-downloads), read {day}.\n'
          '-- top_package(Ecosystem, Rank, Name, Downloads, Period)\n',
          [f'top_package(crates, {i}, {q(c["name"])}, {c["recent_downloads"]}, {q(period)}).' for i, c in enumerate(rows[:n], 1)])

def listed(kb):
    return re.findall(r'^top_package\(crates, \d+, "([^"]+)"', open(os.path.join(kb, 'crates/top/top.rofl')).read(), re.M)

_meta = {}
def meta(name):
    if name not in _meta:
        _meta[name] = json.loads(get(f'{API}/crates/{name}'))['crate']
        time.sleep(1)
    return _meta[name]

def latest(name):
    m = meta(name)
    return m.get('max_stable_version') or m['max_version']

def osv(kb, names):
    for name in names:
        ver = latest(name)
        pkg = {'name': name, 'ecosystem': 'crates.io'}
        ids = [v['id'] for v in json.loads(get('https://api.osv.dev/v1/query', {'package': pkg})).get('vulns', [])]
        now = {v['id'] for v in json.loads(get('https://api.osv.dev/v1/query', {'version': ver, 'package': pkg})).get('vulns', [])}
        out = [f'osv_checked(crates, {q(name)}, {q(ver)}, {len(ids)}, {today}).']
        for i in sorted(ids):
            v = json.loads(get(f'https://api.osv.dev/v1/vulns/{i}'))
            sev = (v.get('database_specific') or {}).get('severity') or (v.get('database_specific') or {}).get('informational') or 'unrated'
            out.append(f'advisory(crates, {q(name)}, {q(i)}, {q(str(sev).lower())}, {q(v.get("summary") or v.get("details", "")[:200])}).')
            out += [f'advisory_alias({q(i)}, {q(a)}).' for a in sorted(v.get('aliases', []))]
            for aff in v.get('affected', []):
                if aff.get('package', {}).get('name') != name: continue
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
                out.append(f'affects_latest(crates, {q(name)}, {q(ver)}, {q(i)}).')
        write(os.path.join(kb, 'crates', name, 'osv.rofl'),
              '-- written by rofl/scanners/crates_kb.py osv; do not edit. What OSV (api.osv.dev, ecosystem crates.io, which\n'
              '-- carries RustSec) says of this crate: osv_checked(crates, Name, LatestVersion, Advisories, Day), advisory(crates,\n'
              '-- Name, Id, Severity, Summary), advisory_alias(Id, Alias), advisory_range(Id, Name, Introduced, Fixed) ("" not\n'
              '-- fixed, "<=V" last affected), affects_latest(crates, Name, Version, Id).\n', out)
        print(name, ver, len(ids), len(now), file=sys.stderr, flush=True)

def unpack(work, name):
    ver = latest(name)
    dest = os.path.join(work, name, ver)
    if not os.path.isdir(dest):
        t = tarfile.open(fileobj=io.BytesIO(get(f'https://static.crates.io/crates/{name}/{name}-{ver}.crate')))
        os.makedirs(dest)
        for x in t.getmembers():
            n = x.name.split('/', 1)[1] if '/' in x.name else ''
            if not x.isfile() or '..' in n.split('/') or not (n.endswith('.rs') or n == 'Cargo.toml'): continue
            p = os.path.join(dest, n)
            os.makedirs(os.path.dirname(p), exist_ok=True)
            with open(p, 'wb') as w: w.write(t.extractfile(x).read())
    return dest, ver, tomllib.load(open(os.path.join(dest, 'Cargo.toml'), 'rb'))

def lib_of(name, toml):
    """the library's name as a path writes it, its root file, and whether it is a procedural macro"""
    lib = toml.get('lib') or {}
    return (lib.get('name') or name).replace('-', '_'), lib.get('path') or 'src/lib.rs', bool(lib.get('proc-macro') or lib.get('proc_macro'))

def deps_of(toml):
    """each crate the library depends on (not dev, not build): crates.io name -> the name its code writes"""
    tables = [toml.get('dependencies') or {}] + [t.get('dependencies') or {} for t in (toml.get('target') or {}).values()]
    out = {}
    for t in tables:
        for k, v in t.items():
            out[v.get('package', k) if isinstance(v, dict) else k] = k.replace('-', '_')
    return dict(sorted(out.items()))

def held(kb, name):
    d = os.path.join(kb, 'crates', name)
    vers = sorted((v for v in os.listdir(d) if os.path.isfile(os.path.join(d, v, 'effects.rofl'))),
                  key=lambda v: [int(x) if x.isdigit() else x for x in re.split(r'[.+-]', v)]) if os.path.isdir(d) else []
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
    r = subprocess.run(['rofl', 'ask', '--json', query, '--kept', kept, '@rust_std', DERIVE] + files, capture_output=True,
                       text=True, timeout=120, env={**os.environ, 'ROFL_CACHE_GB': '0'})
    got = json.loads(r.stdout) if r.returncode in (0, 5) and r.stdout.strip() else {}
    if r.returncode not in (0, 5) or got.get('partial'):
        raise RuntimeError(f'{query}: exit {r.returncode}{" partial" if got.get("partial") else ""}: {r.stderr[-300:]}')
    return [[json.loads(c) if c.startswith('"') else c for c in row] for row in got['rows']]

QUERIES = (('effect', 'pkg_effect(R, K, E)'), ('none', 'pkg_none(R, K)'), ('open', 'pkg_open(R, K, A, B)'),
           ('ffi', 'pkg_ffi(R, K)'), ('via', 'pkg_via(R, K, Q)'))

def derive(kb, work, names):
    for name in ordered(work, names):
        dest, ver, toml = unpack(work, name)
        if os.path.exists(os.path.join(kb, 'crates', name, ver, 'kb.rofl')) and '--again' not in sys.argv: continue
        lib, path, macro = lib_of(name, toml)
        deps = deps_of(toml)
        res = {k: [] for k, _ in QUERIES}
        rows = [r for r in (held(kb, d) for d in deps) if r]
        cost = {}
        root = os.path.join(dest, path)
        if os.path.isfile(root) and not macro:
            code = os.path.join(work, name + '.code.rofl')
            ent = os.path.join(work, name + '.crate.rofl')
            kept = os.path.join(work, name + '.vol')
            src = os.path.dirname(root)
            subprocess.run([RS_TREE, src, '', '--out', code], capture_output=True, timeout=300)
            open(ent, 'w').write(f'crate_name({q(os.path.basename(root))}, {q(lib)}).\n' +
                                 ''.join(f'dep_crate({q(k)}, {q(v)}).\n' for k, v in deps.items()))
            t0, r0 = time.time(), resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
            try:
                for k, query in QUERIES:
                    res[k] = ask(query, [ent, code] + rows, kept)
            except (RuntimeError, subprocess.TimeoutExpired) as x:
                res['wall'] = str(x)[:300]
            cost = {'s': round(time.time() - t0, 1), 'mb': resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss // 1024}
            for f in (code, kept): subprocess.run(['rm', '-rf', f])
        emit(kb, name, ver, lib, macro, os.path.isfile(root), res, [os.path.relpath(r, os.path.join(kb, 'crates')) for r in rows], deps)
        print(name, ver, {k: len(v) for k, v in res.items() if isinstance(v, list)}, cost, res.get('wall', ''),
              file=sys.stderr, flush=True)

def emit(kb, name, ver, lib, macro, has_lib, r, used, deps):
    eff = sorted({tuple(x) for x in r['effect']})
    has = {(a, k) for a, k, _ in eff}
    opened = {(a, k) for a, k, _, _ in r['open']} | {(a, k) for a, k, _ in r['via']} | {tuple(x) for x in r['ffi']}
    none = sorted({tuple(x) for x in r['none']} - has - opened)
    members = sorted(has | {tuple(x) for x in r['none']} | opened)
    closed = (has | set(none)) - opened
    d = os.path.join(kb, 'crates', name, ver)
    write(os.path.join(d, 'effects.rofl'),
          f'-- written by rofl/scanners/crates_kb.py derive; do not edit. What the public functions of {name} {ver} do\n'
          '-- outside the program, read by @rust with @rust_std from the crate\'s own source (rofl:\n'
          '-- domains/cs/software/code/rust/packages/derive.rofl): api_effect where a function reaches the effect, api_none\n'
          '-- where every call it reaches is placed and none has an effect. A function with no row is open (kb.rofl says\n'
          '-- why). Roots are paths as a program writes them: a module (`serde_json`) or a type (`serde_json::Value`).\n',
          [f'api_effect(rust, {q(a)}, {q(k)}, {x}).' for a, k, x in eff if (a, k) not in opened] +
          [f'api_none(rust, {q(a)}, {q(k)}).' for a, k in none])
    def per(rows, key):
        n = {}
        for x in {tuple(x) for x in rows}: n[key(x)] = n.get(key(x), 0) + 1
        return sorted(n.items())
    kbl = [f'pkg_derived(crates, {q(name)}, {q(ver)}, {q(lib)}, {len(members)}, {len(closed)}, {today}).']
    kbl += [f'pkg_depends(crates, {q(name)}, {q(ver)}, {q(x)}).' for x in deps]
    kbl += [f'pkg_dep_as(crates, {q(name)}, {q(x)}, {q(a)}).' for x, a in deps.items()]
    kbl += [f'pkg_derived_with(crates, {q(name)}, {q(ver)}, {q(u)}).' for u in used]
    kbl += [f'pkg_open_at(crates, {q(name)}, {q(ver)}, {q(a)}, {q(b)}, {n}).' for (a, b), n in per(r['open'], lambda x: (x[2], x[3]))]
    kbl += [f'pkg_via(crates, {q(name)}, {q(ver)}, {q(g)}, {n}).' for (g,), n in per(r['via'], lambda x: (x[2],))]
    if r['ffi']: kbl.append(f'pkg_ffi(crates, {q(name)}, {q(ver)}, {len({tuple(x) for x in r["ffi"]})}).')
    if 'wall' in r: kbl.append(f'pkg_wall(crates, {q(name)}, {q(ver)}, {q(r["wall"])}).')
    if macro: kbl.append(f'pkg_proc_macro(crates, {q(name)}, {q(ver)}).')
    elif not has_lib: kbl.append(f'pkg_no_entry(crates, {q(name)}, {q(ver)}).')
    write(os.path.join(d, 'kb.rofl'),
          f'-- written by rofl/scanners/crates_kb.py derive; do not edit. How far @rust read {name} {ver}:\n'
          '-- pkg_derived(crates, Name, Version, Lib, Members, Closed, Day): Lib the library\'s name as a path writes it, a\n'
          '-- member a public function (a method of a public type: its root is the type\'s path); pkg_depends: the crates its\n'
          '-- library depends on (pkg_dep_as: the name its code writes it by); pkg_derived_with: the rows of other crates it was read\n'
          '-- with. Why the open members are open, counted: pkg_open_at(crates, Name, Version, Root, Key, N): N members call\n'
          '-- Key of Root, which no row says ("?" a method of a value of no known type); pkg_via(crates, Name, Version, Fn, N):\n'
          '-- N members call the crate\'s function Fn, which is open; pkg_ffi: N members are foreign (extern) functions, said\n'
          '-- by the C beneath them; pkg_proc_macro: a procedural macro, run by the compiler and never by the program;\n'
          '-- pkg_no_entry: no library read.\n', kbl)

SAYS = {'derive': 'derive the crate {w}: it holds {n} members of others open',
        'again': 'derive {w} again with the rows of its dependencies now held ({n} members)',
        'stdlib': "say what Rust's {w} does (@rust_std, std-effects.rofl): {n} members wait on it",
        'untyped': '@rust cannot say what a call named `{w}` reaches (a method of a value of no known type): {n} members wait on it'}

def work(kb, n=3):
    files = [WORKR, os.path.join(RS, 'std/facts/std-surface.rofl'), os.path.join(kb, 'crates/top/top.rofl')]
    files += [os.path.join(d, f) for d, _, fs in os.walk(os.path.join(kb, 'crates')) for f in fs if f in ('kb.rofl', 'osv.rofl')]
    parked = os.path.join(kb, 'work', 'crates-parked.rofl')
    files += [parked] if os.path.isfile(parked) else []
    r = subprocess.run(['rofl', 'ask', '--json', 'lever(K, W, N)'] + files, capture_output=True, text=True, timeout=120,
                       env={**os.environ, 'ROFL_CACHE_GB': '0'})
    rows = [[json.loads(c) if c.startswith('"') else c for c in row] for row in json.loads(r.stdout)['rows']]
    rows = sorted(rows, key=lambda r: -int(r[2]))[:n]
    lines = [f'wake({q("crates.io KB (Disentinel/rofl-packages, rofl scanners/crates_kb.py): " + SAYS[k].format(w=w, n=c))}).' for k, w, c in rows]
    write(os.path.join(kb, 'work', 'crates-wake.rofl'), '-- written by rofl/scanners/crates_kb.py work; do not edit. The largest\n'
          '-- levers of domains/cs/software/code/rust/packages/work.rofl over this KB.\n', lines)
    return lines

if __name__ == '__main__':
    cmd, rest = sys.argv[1], sys.argv[2:]
    if cmd == 'top': top(rest[0], int(rest[1]) if len(rest) > 1 else 100)
    elif cmd == 'osv': osv(rest[0], rest[1:] or listed(rest[0]))
    elif cmd == 'derive': derive(rest[0], rest[1], [n for n in rest[2:] if n != '--again'] or listed(rest[0]))
    elif cmd == 'work': print('\n'.join(work(rest[0])))
    else: sys.exit(__doc__)
