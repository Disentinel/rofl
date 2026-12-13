#!/usr/bin/env python3
"""The package knowledge base of NuGet (.NET's packages) as facts, written into a checkout of Disentinel/rofl-packages
(KB below), the fifth ecosystem beside npm, PyPI, crates.io and Packagist (whose helpers it shares).
usage: scanners/nuget_kb.py top KB [N]       the N (100) most downloaded packages with code of their own -> KB/nuget/top/top.rofl
       scanners/nuget_kb.py osv KB           what OSV says of each package of top.rofl -> KB/nuget/<id>/osv.rofl
       scanners/nuget_kb.py derive KB WORK [ID...]   each package's source at the commit its latest .nupkg names, the C#
                                           of its project read by @csharp (domains/cs/software/code/csharp/packages/
                                           derive.rofl), dependencies first -> KB/nuget/<id>/<version>/{effects,kb}.rofl
       scanners/nuget_kb.py work KB          the largest levers of csharp/packages/work.rofl -> KB/work/nuget-wake.rofl
The ranking: nuget.org's search service ordered by total downloads (azuresearch, sortBy=totalDownloads-desc), all time:
NuGet publishes no downloads of a recent period. Left out, and listed in top.rofl: a package of .NET itself (its source
the VMR dotnet/dotnet or a repository it was built from before: runtime, aspnetcore, efcore, extensions, corefx,
maintenance-packages; what @csharp reads), and a package with no assembly under lib/ (SDK workload manifests, reference
and runtime packs, native binaries, analyzers, MSBuild targets, test adapters, meta-packages). A .nupkg holds IL, not C#:
the source is the repository and commit its nuspec names (SourceLink), else the projectUrl's repository at a tag of the
version; the project is the .csproj named as the package (or whose PackageId or AssemblyName is it), its directory and
the files it includes from outside. A member is a public method or constructor of a public type of the package's
namespaces, keyed as @graph keys C#'s rows: (Type, Method), (Type, "") its construction."""
import json, os, re, subprocess, sys, time, resource, zipfile, io, urllib.request
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from npm_kb import get, write, q, today

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
CS = os.path.join(ROOT, 'domains/cs/software/code/csharp')
DERIVE = os.path.join(CS, 'packages/derive.rofl')
WORKR = os.path.join(CS, 'packages/work.rofl')
TS_TREE = os.path.join(ROOT, 'domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree')
SEARCH = 'https://azuresearch-usnc.nuget.org/query?q=&prerelease=false&semVerLevel=2.0.0&sortBy=totalDownloads-desc'
FLAT = 'https://api.nuget.org/v3-flatcontainer'
DOTNET = re.compile(r'github\.com/dotnet/(dotnet|runtime|aspnetcore|efcore|extensions|corefx|maintenance-packages)(\.git)?/?$', re.I)
SKIP = {'test', 'tests', 'Test', 'Tests', 'benchmarks', 'Benchmarks', 'samples', 'Samples', 'obj', 'bin', 'examples'}


class Ranged(io.RawIOBase):
    """a remote zip read by HTTP ranges: a .nupkg's directory without the whole package"""
    def __init__(self, url):
        self.url, self.p = url, 0
        self.n = int(urllib.request.urlopen(urllib.request.Request(url, method='HEAD'), timeout=60).headers['Content-Length'])
    def seekable(self): return True
    def readable(self): return True
    def tell(self): return self.p
    def seek(self, o, w=0):
        self.p = {0: o, 1: self.p + o, 2: self.n + o}[w]
        return self.p
    def readinto(self, b):
        if self.p >= self.n or not len(b): return 0
        e = min(self.n, self.p + len(b)) - 1
        d = urllib.request.urlopen(urllib.request.Request(self.url, headers={'Range': f'bytes={self.p}-{e}'}), timeout=120).read()
        b[:len(d)] = d
        self.p += len(d)
        return len(d)


def nuspec(pid, ver):
    lo = pid.lower()
    return get(f'{FLAT}/{lo}/{ver.lower()}/{lo}.nuspec').decode('utf-8', 'replace')


def has_lib(pid, ver):
    lo, v = pid.lower(), ver.lower()
    z = zipfile.ZipFile(io.BufferedReader(Ranged(f'{FLAT}/{lo}/{v}/{lo}.{v}.nupkg'), 1 << 16))
    return any(f.lower().startswith('lib/') and f.lower().endswith('.dll') for f in z.namelist())


def attr(tag, name):
    m = re.search(name + r'="([^"]*)"', tag or '')
    return m.group(1) if m else ''


def spec_of(text):
    rep = re.search(r'<repository[^>]*>', text)
    proj = re.search(r'<projectUrl>([^<]*)</projectUrl>', text)
    deps = sorted({d.lower() for d in re.findall(r'<dependency id="([^"]+)"', text)})
    return {'url': attr(rep.group(0) if rep else '', 'url'), 'commit': attr(rep.group(0) if rep else '', 'commit'),
            'project': proj.group(1) if proj else '', 'deps': deps}


def top(kb, n):
    hits = json.loads(get(f'{SEARCH}&take={3 * n}'))['data']
    out, left = [], []
    for p in hits:
        pid, ver = p['id'], p['version']
        if len(out) == 2 * n: break
        s = spec_of(nuspec(pid, ver))
        if DOTNET.search(s['url']):
            left.append(f'top_left_out(nuget, {q(pid)}, dotnet, {p["totalDownloads"]}).')
        elif not has_lib(pid, ver):
            left.append(f'top_left_out(nuget, {q(pid)}, no_assembly, {p["totalDownloads"]}).')
        else:
            out.append(f'top_package(nuget, {len(out) // 2 + 1}, {q(pid.lower())}, {p["totalDownloads"]}, {q("all time to " + str(today))}).')
            out.append(f'nuget_id({q(pid.lower())}, {q(pid)}, {q(ver)}).')
    write(os.path.join(kb, 'nuget/top/top.rofl'),
          f'-- written by rofl/scanners/nuget_kb.py top; do not edit. The {n} most downloaded packages of NuGet, all time to\n'
          f'-- {today} (nuget.org search ordered by totalDownloads), less those of .NET itself (top_left_out dotnet: @csharp\n'
          '-- reads .NET from its sources) and those with no assembly of their own under lib/ (no_assembly).\n'
          '-- top_package(Ecosystem, Rank, Name, Downloads, Period); nuget_id(Name, Id, LatestVersion);\n'
          '-- top_left_out(Ecosystem, Id, Why, Downloads)\n', out + left)


def latest(pid):
    """a package outside the top list (a dependency work.rofl names): its latest stable version"""
    vs = json.loads(get(f'{FLAT}/{pid.lower()}/index.json'))['versions']
    return pid, next((v for v in reversed(vs) if '-' not in v), vs[-1])


def listed(kb):
    t = open(os.path.join(kb, 'nuget/top/top.rofl')).read()
    return re.findall(r'^nuget_id\("[^"]+", "([^"]+)", "([^"]+)"\)', t, re.M)


def osv(kb, pkgs):
    for pid, ver in pkgs:
        pkg = {'name': pid, 'ecosystem': 'NuGet'}
        ids = [v['id'] for v in json.loads(get('https://api.osv.dev/v1/query', {'package': pkg})).get('vulns', [])]
        now = {v['id'] for v in json.loads(get('https://api.osv.dev/v1/query', {'version': ver, 'package': pkg})).get('vulns', [])}
        name = pid.lower()
        out = [f'osv_checked(nuget, {q(name)}, {q(ver)}, {len(ids)}, {today}).']
        for i in sorted(ids):
            v = json.loads(get(f'https://api.osv.dev/v1/vulns/{i}'))
            sev = (v.get('database_specific') or {}).get('severity') or 'unrated'
            out.append(f'advisory(nuget, {q(name)}, {q(i)}, {sev.lower()}, {q(v.get("summary") or v.get("details", "")[:200])}).')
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
                out.append(f'affects_latest(nuget, {q(name)}, {q(ver)}, {q(i)}).')
        write(os.path.join(kb, 'nuget', name, 'osv.rofl'),
              '-- written by rofl/scanners/nuget_kb.py osv; do not edit. What OSV (api.osv.dev, ecosystem NuGet) says of\n'
              '-- this package: osv_checked(nuget, Name, LatestVersion, Advisories, Day), advisory(nuget, Name, Id, Severity,\n'
              '-- Summary), advisory_alias(Id, Alias), advisory_range(Id, Name, Introduced, Fixed) ("" not fixed, "<=V" last\n'
              '-- affected), affects_latest(nuget, Name, Version, Id).\n', out)
        print(pid, ver, len(ids), len(now), file=sys.stderr, flush=True)


def git(d, *a, timeout=600):
    return subprocess.run(['git', '-C', d, *a], capture_output=True, text=True, timeout=timeout)


def repo_of(s):
    for u in (s['url'], s['project']):
        m = re.match(r'https?://github\.com/([^/]+)/([^/#?]+)', u or '')
        if m: return f'https://github.com/{m.group(1)}/{m.group(2).removesuffix(".git")}'
    return None


def commit_of(repo, s, pid, ver):
    if s['commit'] and repo == repo_of({'url': s['url'], 'project': ''}): return s['commit'], 'nuspec'
    r = subprocess.run(['git', 'ls-remote', '--tags', repo], capture_output=True, text=True, timeout=120)
    tags = {}
    for l in r.stdout.splitlines():
        sha, ref = l.split('\t')
        t = ref.removeprefix('refs/tags/')
        if t.endswith('^{}'): tags[t[:-3]] = sha
        else: tags.setdefault(t, sha)
    for t in (f'v{ver}', ver, f'{pid}-{ver}', f'{pid}_{ver}', f'{pid}/{ver}', f'{pid}-v{ver}', f'release-{ver}', f'{ver}.0'):
        if t in tags: return tags[t], f'tag {t}'
    return None, None


def project_of(d, sha, pid):
    """the .csproj that builds the package: named as it, or naming it as PackageId or AssemblyName"""
    names = git(d, 'ls-tree', '-r', '--name-only', sha).stdout.splitlines()
    projs = [p for p in names if p.endswith('.csproj') and not any(x in SKIP for x in p.split('/')[:-1])]
    base = lambda p: os.path.basename(p)[:-7].lower()
    lo = pid.lower()
    exact = [p for p in projs if base(p) == lo]
    if exact: return min(exact, key=len), names
    near = [p for p in projs if base(p).startswith(lo + '.') and not re.search(r'test|bench|sample', base(p))]
    # a nuspec of the package's name beside a project: the project packed by it
    for n in names:
        if os.path.basename(n).lower() == lo + '.nuspec':
            beside = [p for p in projs if os.path.dirname(p) == os.path.dirname(n)]
            if len(beside) == 1: return beside[0], names
    segs = [x for x in lo.split('.') if len(x) > 2]
    cands = [p for p in projs if not re.search(r'test|bench|sample|example', p.lower())]
    if len(cands) > 300: cands = [p for p in cands if any(x in p.lower() for x in segs)]
    texts = subprocess.run(['git', '-C', d, 'cat-file', '--batch'], input=''.join(f'{sha}:{p}\n' for p in cands).encode(),
                           capture_output=True, timeout=600).stdout.decode('utf-8', 'replace') if cands else ''
    found = []
    for p, t in zip(cands, re.split(r'^[0-9a-f]{40} blob \d+$', texts, flags=re.M)[1:]):
        said = {x.strip().lower() for x in re.findall(r'<(?:PackageId|AssemblyName)>([^<$]+)</', t)}
        if lo in said: found.append(p)
    if found: return min(found, key=len), names
    return (min(near, key=len) if near else None), names


def includes(d, sha, proj, names):
    """the C# files the project compiles: its directory's, and those it includes from outside it"""
    pdir = os.path.dirname(proj)
    text = git(d, 'show', f'{sha}:{proj}', timeout=120).stdout
    removed = {os.path.normpath(os.path.join(pdir, x.replace('\\', '/'))) for x in re.findall(r'<Compile Remove="([^"*]+)"', text)}
    got = [n for n in names if n.endswith('.cs') and (pdir == '' or n.startswith(pdir + '/'))
           and not any(x in SKIP for x in n[len(pdir):].split('/')[:-1])]
    for inc in re.findall(r'<Compile Include="([^"]+)"', text):
        pat = os.path.normpath(os.path.join(pdir, inc.replace('\\', '/').replace('$(MSBuildThisFileDirectory)', '')))
        if pat.startswith('..'): continue
        rx = re.compile('^' + re.escape(pat).replace(r'\*\*/', '(?:.*/)?').replace(r'\*\*', '.*').replace(r'\*', '[^/]*') + '$')
        got += [n for n in names if n.endswith('.cs') and rx.match(n)]
    return sorted({g for g in got if g not in removed and '/obj/' not in g and '/bin/' not in g})


def fetch(work, pid, ver, s):
    """the package's C# at its commit, under WORK/<id>/<version>/src; .from says whence, or why none"""
    dest = os.path.join(work, pid.lower(), ver)
    frm = os.path.join(dest, '.from')
    if os.path.exists(frm): return dest, open(frm).read()
    os.makedirs(dest, exist_ok=True)
    repo = repo_of(s)
    if not repo:
        open(frm, 'w').write('none: no repository named')
        return dest, open(frm).read()
    sha, how = commit_of(repo, s, pid, ver)
    if not sha:
        open(frm, 'w').write(f'none: no commit of {ver} in {repo}')
        return dest, open(frm).read()
    g = os.path.join(work, 'git', re.sub(r'\W', '_', repo))
    if not os.path.isdir(g):
        os.makedirs(g)
        git(g, 'init', '-q')
        git(g, 'remote', 'add', 'origin', repo)
    r = git(g, 'fetch', '-q', '--depth', '1', '--filter=blob:none', 'origin', sha)
    if r.returncode:
        open(frm, 'w').write(f'none: {repo} {sha} not fetched: {r.stderr.strip()[-120:]}')
        return dest, open(frm).read()
    proj, names = project_of(g, sha, pid)
    if not proj:
        open(frm, 'w').write(f'none: no project of {pid} in {repo} {sha}')
        return dest, open(frm).read()
    srcs = includes(g, sha, proj, names)
    # a sparse checkout of just those files: git fetches their blobs in one batch
    subprocess.run(['git', '-C', g, 'sparse-checkout', 'set', '--no-cone', '--stdin'], input='\n'.join('/' + p for p in srcs),
                   text=True, capture_output=True, timeout=120)
    r = git(g, 'checkout', '-q', '--force', '--detach', sha, timeout=900)
    for p in srcs:
        if not os.path.isfile(os.path.join(g, p)): continue
        out = os.path.join(dest, 'src', p)
        os.makedirs(os.path.dirname(out), exist_ok=True)
        os.replace(os.path.join(g, p), out)
    open(frm, 'w').write(f'{repo} {sha} {how} {proj}')
    return dest, open(frm).read()


def files(dest):
    src = os.path.join(dest, 'src')
    for d, dirs, fs in os.walk(src):
        dirs[:] = sorted(dirs)
        for f in sorted(fs):
            if f.endswith('.cs'): yield os.path.relpath(os.path.join(d, f), src)


def held(kb, name):
    d = os.path.join(kb, 'nuget', name)
    vs = sorted((v for v in os.listdir(d) if os.path.isfile(os.path.join(d, v, 'effects.rofl'))),
                key=lambda v: [int(x) if x.isdigit() else x for x in re.split(r'[.-]', v)]) if os.path.isdir(d) else []
    return os.path.join(d, vs[-1], 'effects.rofl') if vs else None


SPEC = {}
def spec(pid, ver):
    if (pid, ver) not in SPEC: SPEC[(pid, ver)] = spec_of(nuspec(pid, ver))
    return SPEC[(pid, ver)]


def ordered(pkgs):
    by = {pid.lower(): (pid, ver) for pid, ver in pkgs}
    done, out = set(), []
    def visit(n, path=()):
        if n in done or n in path: return
        for d in spec(*by[n])['deps']:
            if d in by: visit(d, path + (n,))
        done.add(n)
        out.append(by[n])
    for n in by: visit(n)
    return out


def ask(query, fs, kept):
    r = subprocess.run(['rofl', 'ask', '--json', query, '--kept', kept, '@csharp', DERIVE] + fs, capture_output=True,
                       text=True, timeout=120, env={**os.environ, 'ROFL_CACHE_GB': '0'})
    got = json.loads(r.stdout) if r.returncode in (0, 5) and r.stdout.strip() else {}
    if r.returncode not in (0, 5) or got.get('partial'):
        raise RuntimeError(f'{query}: exit {r.returncode}{" partial" if got.get("partial") else ""}: {r.stderr[-300:]}')
    return [[json.loads(c) if c.startswith('"') else c for c in row] for row in got['rows']]


QUERIES = (('effect', 'pkg_effect(T, K, E)'), ('none', 'pkg_none(T, K)'), ('open', 'pkg_open(T, K, R, P)'),
           ('unplaced', 'pkg_unplaced_at(T, K, F, L)'), ('via', 'pkg_via(T, K, Q)'), ('types', 'pkg_type(S, T)'))


def derive(kb, work, pkgs):
    for pid, ver in ordered(pkgs):
        name = pid.lower()
        if os.path.exists(os.path.join(kb, 'nuget', name, ver, 'kb.rofl')) and '--again' not in sys.argv: continue
        s = spec(pid, ver)
        t0 = time.time()
        dest, frm = fetch(work, pid, ver, s)
        fetched = round(time.time() - t0, 1)
        fs = list(files(dest))
        res = {k: [] for k, _ in QUERIES}
        rows = [r for r in (held(kb, d) for d in s['deps']) if r]
        cost = {'fetch_s': fetched}
        if fs:
            code = os.path.join(work, name + '.code.rofl')
            ent = os.path.join(work, name + '.files.rofl')
            kept = os.path.join(work, name + '.vol')
            subprocess.run([TS_TREE, os.path.join(dest, 'src'), '--out', code, '--lang', 'csharp'], capture_output=True, timeout=300)
            open(ent, 'w').write(''.join(f'pkg_file({q(f)}).\n' for f in fs))
            t0 = time.time()
            try:
                for k, query in QUERIES:
                    res[k] = ask(query, [ent, code] + rows, kept)
            except (RuntimeError, subprocess.TimeoutExpired) as x:
                res['wall'] = str(x)[:300]
            cost.update(s=round(time.time() - t0, 1), mb=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss // 1024)
            for f in (code, kept): subprocess.run(['rm', '-rf', f])
        emit(kb, name, ver, frm, res, [os.path.relpath(r, os.path.join(kb, 'nuget')) for r in rows], s['deps'], len(fs))
        print(pid, ver, len(fs), {k: len(v) for k, v in res.items() if isinstance(v, list)}, cost, res.get('wall', ''),
              frm if frm.startswith('none') else '', file=sys.stderr, flush=True)


def emit(kb, name, ver, frm, r, used, deps, nfiles):
    eff = sorted({tuple(x) for x in r['effect']})
    has = {(s, k) for s, k, _ in eff}
    opened = {(s, k) for s, k, _, _ in r['open']} | {(s, k) for s, k, _, _ in r['unplaced']} | {(s, k) for s, k, _ in r['via']}
    none = sorted({tuple(x) for x in r['none']} - has - opened)
    members = sorted(has | {tuple(x) for x in r['none']} | opened)
    closed = (has | set(none)) - opened
    d = os.path.join(kb, 'nuget', name, ver)
    write(os.path.join(d, 'effects.rofl'),
          f'-- written by rofl/scanners/nuget_kb.py derive; do not edit. What the members of {name} {ver} do outside the\n'
          '-- program, read by @csharp from the package\'s own source (rofl: domains/cs/software/code/csharp/packages/derive.rofl):\n'
          '-- api_effect where a member\'s function reaches the effect, api_none where every call it reaches is placed and none\n'
          '-- has an effect. A member with no row is open (kb.rofl says why). Keyed as @graph keys C#: the type\'s name as the\n'
          '-- program writes it, (Type, Method), (Type, "") its construction.\n',
          [f'api_effect(csharp, {q(s)}, {q(k)}, {x}).' for s, k, x in eff if (s, k) not in opened] +
          [f'api_none(csharp, {q(s)}, {q(k)}).' for s, k in none])
    def per(rows, key):
        n = {}
        for x in {tuple(x) for x in rows}: n[key(x)] = n.get(key(x), 0) + 1
        return sorted(n.items())
    kbl = [f'pkg_derived(nuget, {q(name)}, {q(ver)}, {q(frm or "")}, {len(members)}, {len(closed)}, {today}).']
    kbl += [f'pkg_type(nuget, {q(name)}, {q(ver)}, {q(s)}, {q(t)}).' for s, t in sorted({tuple(x) for x in r['types']})]
    kbl += [f'pkg_depends(nuget, {q(name)}, {q(ver)}, {q(x)}).' for x in deps]
    kbl += [f'pkg_derived_with(nuget, {q(name)}, {q(ver)}, {q(u)}).' for u in used]
    kbl += [f'pkg_open_at(nuget, {q(name)}, {q(ver)}, {q(a)}, {q(b)}, {n}).' for (a, b), n in per(r['open'], lambda x: (x[2], x[3]))]
    kbl += [f'pkg_unplaced_at(nuget, {q(name)}, {q(ver)}, {q(w)}, {n}).' for (w,), n in per(r['unplaced'], lambda x: (f'{x[2]}:{x[3]}',))]
    kbl += [f'pkg_via(nuget, {q(name)}, {q(ver)}, {q(g)}, {n}).' for (g,), n in per(r['via'], lambda x: (x[2],))]
    if 'wall' in r: kbl.append(f'pkg_wall(nuget, {q(name)}, {q(ver)}, {q(r["wall"])}).')
    if frm.startswith('none'): kbl.append(f'pkg_no_source(nuget, {q(name)}, {q(ver)}, {q(frm[6:])}).')
    elif not nfiles: kbl.append(f'pkg_no_entry(nuget, {q(name)}, {q(ver)}).')
    write(os.path.join(d, 'kb.rofl'),
          f'-- written by rofl/scanners/nuget_kb.py derive; do not edit. How far @csharp read {name} {ver}:\n'
          '-- pkg_derived(nuget, Name, Version, From, Members, Closed, Day): From the source read (repository, commit, how it\n'
          '-- was found, the project), a member a public method or constructor of a public type of the package;\n'
          '-- pkg_type(nuget, Name, Version, Namespace, Type): a public type it declares, by which a root is known as the\n'
          '-- package\'s; pkg_depends: the packages its nuspec names; pkg_derived_with: the rows of other packages it was read\n'
          '-- with. Why the open members are open, counted: pkg_open_at(nuget, Name, Version, Root, Key, N): N members call\n'
          '-- Key of Root, which no row says; pkg_unplaced_at(nuget, Name, Version, "File:Line", N): N members make the call\n'
          '-- there the model could not place; pkg_via(nuget, Name, Version, Fn, N): N members call the package\'s function Fn,\n'
          '-- which is open; pkg_no_source: no C# found, and why; pkg_wall: the evaluation stopped.\n', kbl)


SAYS = {'derive': 'derive the NuGet package {w}: it holds {n} members of others open',
        'again': 'derive {w} again with the rows of its dependencies now held ({n} members)',
        'stdlib': "say what .NET's {w} does (@csharp, bcl-effects.rofl or graph/effects/csharp.rofl): {n} members wait on it",
        'model': '@csharp cannot place calls in {w}: {n} members wait on it'}


def work(kb, n=3):
    fs = [WORKR, os.path.join(CS, 'facts/bcl-surface.rofl'), os.path.join(kb, 'nuget/top/top.rofl')]
    fs += [os.path.join(d, f) for d, _, xs in os.walk(os.path.join(kb, 'nuget')) for f in xs if f in ('kb.rofl', 'osv.rofl')]
    parked = os.path.join(kb, 'work', 'nuget-parked.rofl')
    fs += [parked] if os.path.isfile(parked) else []
    r = subprocess.run(['rofl', 'ask', '--json', 'lever(K, W, N)'] + fs, capture_output=True, text=True, timeout=120,
                       env={**os.environ, 'ROFL_CACHE_GB': '0'})
    rows = [[json.loads(c) if c.startswith('"') else c for c in row] for row in json.loads(r.stdout)['rows']]
    rows = sorted(rows, key=lambda r: -int(r[2]))[:n]
    lines = [f'wake({q("NuGet package KB (Disentinel/rofl-packages, rofl scanners/nuget_kb.py): " + SAYS[k].format(w=w, n=c))}).'
             for k, w, c in rows]
    write(os.path.join(kb, 'work', 'nuget-wake.rofl'), '-- written by rofl/scanners/nuget_kb.py work; do not edit.\n'
          '-- The largest levers of domains/cs/software/code/csharp/packages/work.rofl over this KB.\n', lines)
    return lines


if __name__ == '__main__':
    cmd, rest = sys.argv[1], sys.argv[2:]
    if cmd == 'top': top(rest[0], int(rest[1]) if len(rest) > 1 else 100)
    elif cmd == 'osv': osv(rest[0], listed(rest[0]))
    elif cmd == 'derive':
        ids = [n.lower() for n in rest[2:] if n != '--again']
        top_ = {p[0].lower(): p for p in listed(rest[0])}
        derive(rest[0], rest[1], [top_.get(i) or latest(i) for i in ids] if ids else list(top_.values()))
    elif cmd == 'work': print('\n'.join(work(rest[0])))
    else: sys.exit(__doc__)
