#!/usr/bin/env python3
"""git_scan.py — the scanner of @repo: it scans what a world asks for and nothing else.

    python3 domains/cs/software/repo/scanner/git_scan.py --out FACTS.rofl WORLD_FILE...

Asks the world (with FACTS.rofl and domains/cs/software/repo/scan.rofl among its files) for scan_intent(Kind, Id, Url),
scans each, writes FACTS.rofl and asks again, until nothing is wanted or a round brings nothing new. The kinds and the
facts written are scan.rofl's. Clones are kept under $XDG_CACHE_HOME/rofl/repo-scan (else ~/.cache): a history as a
shallow clone of the window with no trees, the tags as each tag's own commit with no trees, a tree as one commit with no
blobs, a library's sources as one commit checked out (or a release tarball, where the project keeps no public git), read by
domains/cs/software/code/c/scanner/clib.ts.
"""
import argparse, collections, hashlib, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))))
BIN = os.path.join(ROOT, 'rust', 'target', os.environ.get('ROFL_PROFILE', 'release'), 'rofl')
CACHE = os.path.join(os.environ.get('XDG_CACHE_HOME', os.path.expanduser('~/.cache')), 'rofl', 'repo-scan')
ROBOTS = ('[bot]', 'bot@', 'copilot', 'autoroll', 'robot', 'build server', 'bors', 'luci', 'space team', 'v8-scoped')
SKIP_DIRS = {'test', 'tests', 'testdata', 'testing', 'doc', 'docs', 'Doc', 'Misc', 'benchmark', 'benchmarks', 'examples'}
CLIB = os.path.join(ROOT, 'domains', 'cs', 'software', 'code', 'c', 'scanner', 'clib.ts')
BIND = re.compile(r'(\w+) = ("(?:[^"\\]|\\.)*"|[^,]+)')


def ask(files, q):
    out = subprocess.run([BIN, 'ask', q, *files], capture_output=True, text=True)
    if out.returncode not in (0, 5):
        sys.exit(f'git_scan: rofl ask {q} exited {out.returncode}: {out.stderr.strip()[-400:]}')
    rows = []
    for line in out.stdout.splitlines():
        b = {k: v.strip() for k, v in BIND.findall(line)}
        if b: rows.append({k: v[1:-1].replace('\\"', '"') if v.startswith('"') else v for k, v in b.items()})
    return rows


def git(*args, cwd=None):
    return subprocess.run(['git', *args], cwd=cwd, capture_output=True, text=True)


def clone(url, kind, since=None):
    d = os.path.join(CACHE, kind, hashlib.sha1(url.encode()).hexdigest()[:16])
    if os.path.isdir(d): return d
    os.makedirs(os.path.dirname(d), exist_ok=True)
    if kind == 'api' and re.search(r'\.(tar\.gz|tgz|tar\.xz)$', url):
        os.makedirs(d)
        r = subprocess.run(f'curl -sfL {url!r} | tar -x -C {d!r} --strip-components=1 -' +
                           ('J' if url.endswith('xz') else 'z') + 'f -', shell=True)
        if r.returncode: subprocess.run(['rm', '-rf', d]); return None
        return d
    args = ['clone', '-q'] + ({'history': ['--bare', '--filter=tree:0', f'--shallow-since={since}'],
                               'paths': ['--bare', '--filter=blob:none', '--depth', '1'], 'api': ['--depth', '1']}[kind])
    r = git(*args, url, d)
    if r.returncode == 0: return d
    return 'empty' if 'error processing shallow info' in r.stderr else None


def robot(*names):
    return any(t in n.lower() for n in names for t in ROBOTS)


def history(rid, url, since, until):
    d = clone(url, 'history', since)
    if not d: return []
    if d == 'empty': return [f'scanned(history, {rid}).']
    log = git('log', '--all', f'--since={since}', f'--until={until}', '--format=%an\t%ae\t%cn', cwd=d).stdout.splitlines()
    authors, pushers = collections.Counter(), collections.Counter()
    for line in log:
        an, ae, cn = line.split('\t')
        if robot(an, ae): continue
        authors[an] += 1
        if cn not in ('GitHub', 'GitHub Enterprise') and not robot(cn): pushers[cn] += 1
    total = sum(authors.values())
    if not total: return [f'scanned(history, {rid}).']
    half, s = 0, 0
    for _, k in authors.most_common():
        s += k; half += 1
        if 2 * s >= total: break
    top, n = authors.most_common(1)[0]
    pct = round(100 * n / total)
    return [f'git_history({rid}, {total}, {len(authors)}, {half}, {len(pushers)}, {q(top)}, {pct}).', f'scanned(history, {rid}).']


def tags(rid, url, since, until):
    d = os.path.join(CACHE, 'tags', hashlib.sha1(url.encode()).hexdigest()[:16])
    if not os.path.isdir(d):
        os.makedirs(d)
        git('init', '-q', '--bare', cwd=d)
        if git('fetch', '-q', '--filter=tree:0', '--depth=1', url, '+refs/tags/*:refs/tags/*', cwd=d).returncode:
            subprocess.run(['rm', '-rf', d])
            return []
    n = sum(since <= day <= until for day in
        git('for-each-ref', 'refs/tags', '--format=%(creatordate:short)', cwd=d).stdout.split())
    return [f'git_tags({rid}, {n}).', f'scanned(tags, {rid}).']


def api(rid, url, defines):
    d = clone(url, 'api')
    if not d or d == 'empty': return []
    r = subprocess.run(['node', '--experimental-strip-types', CLIB, d, '--id', rid,
                        *[a for x in defines.get(rid, ()) for a in ('--define', x)]], capture_output=True, text=True)
    if r.returncode != 0:
        print(f'  clib.ts {rid}: {r.stderr.strip()[-300:]}', file=sys.stderr)
        return []
    return [l for l in r.stdout.splitlines() if l.strip()] + [f'scanned(api, {rid}).']


SOURCE = re.compile(r'\.(c|cc|cpp|h|hh|hpp|S|s)$')


def sources(url):
    d = clone(url, 'paths')
    if not d or d == 'empty': return set()
    return {p.rsplit('/', 1)[-1] for p in git('ls-tree', '-r', '--name-only', 'HEAD', cwd=d).stdout.splitlines()
            if SOURCE.search(p)}


def paths(rid, url, tokens, twins):
    d = clone(url, 'paths')
    if not d: return []
    hits = collections.defaultdict(set)
    prefixes = [(t, ks) for t, ks in tokens.items() if '/' in t]
    tree = git('ls-tree', '-r', '--name-only', 'HEAD', cwd=d).stdout.splitlines()
    for p in tree:
        parts = p.split('/')
        if SKIP_DIRS & set(parts[:-1]): continue
        for i, c in enumerate(parts):
            for key in tokens.get(c, ()): hits[key].add('/'.join(parts[:i + 1]))
        for t, ks in prefixes:
            if p == t or p.startswith(t + '/'):
                for key in ks: hits[key].add(t)
    # of the paths that name a library, the one holding most source files named as in the library's own tree (a copy
    # holds some, a wrapper of the system's library none), then the shortest
    def shared(k, v):
        if k not in twins: return 0
        return len({p.rsplit('/', 1)[-1] for p in tree if (p == v or p.startswith(v + '/')) and SOURCE.search(p)} & twins[k])
    files = set(tree)
    out = []
    for k, vs in hits.items():
        n, v = max((shared(k, v), -len(v), v) for v in vs)[0::2]
        out.append(f'path_found({rid}, {k}, {q(v)}).')
        if k in twins:
            total = 1 if v in files else sum(1 for p in tree if p.startswith(v + '/') and SOURCE.search(p))
            out.append(f'path_shares({rid}, {k}, {n}, {total}, {"file" if v in files else "dir"}).')
    return out + [f'scanned(paths, {rid}).']


def owned(line, kind, rid):
    heads = {'history': ('git_history(',), 'paths': ('path_found(', 'path_shares('), 'tags': ('git_tags(',),
             'api': ('lib_api(', 'lib_eff(')}[kind] + (f'scanned({kind}, ',)
    return any(line.startswith(h) and line[len(h):].split(',')[0].strip(' ).') == rid for h in heads)


def q(s):
    return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', required=True)
    ap.add_argument('--rounds', type=int, default=6)
    ap.add_argument('files', nargs='+')
    a = ap.parse_args()
    files = list(dict.fromkeys(a.files + [a.out]))
    facts = set()
    if os.path.exists(a.out):
        facts = {l for l in open(a.out) if l.strip() and not l.startswith('--')} - {''}
        facts = {l.rstrip('\n') for l in facts}
    for rnd in range(a.rounds):
        write(a.out, facts)
        todo = ask(files, 'scan_intent(K, I, U)')
        if not todo: break
        win = ask(files, 'scan_window(F, T)')
        since, until = (win[0]['F'], win[0]['T']) if win else ('1970-01-01', '2999-01-01')
        tokens = collections.defaultdict(set)
        for r in ask(files, 'scan_token(X, T)'): tokens[r['T']].add(r['X'])
        twin_urls = {r['X']: r['U'] for r in ask(files, 'scan_twin(X, U)')}
        print(f'  {len(twin_urls)} libraries to compare a found path with', file=sys.stderr)
        with ThreadPoolExecutor(8) as ex:
            twins = dict(zip(twin_urls, ex.map(sources, twin_urls.values()))) if any(t['K'] == 'paths' for t in todo) else {}
        defines = collections.defaultdict(list)
        for r in ask(files, 'scan_define(I, N)'): defines[r['I']].append(r['N'])
        print(f'round {rnd + 1}: {len(todo)} scans', file=sys.stderr)
        def one(t):
            k, i, u = t['K'], t['I'], t['U']
            if k == 'history': return history(i, u, since, until)
            if k == 'tags': return tags(i, u, since, until)
            if k == 'api': return api(i, u, defines)
            return paths(i, u, tokens, twins)
        with ThreadPoolExecutor(8) as ex:
            new = [l for ls in ex.map(one, todo) for l in ls]
        failed = [t['I'] for t in todo if f"scanned({t['K']}, {t['I']})." not in new]
        if failed: print(f'  not reached: {" ".join(failed)}', file=sys.stderr)
        if set(new) <= facts: break
        done = {(t['K'], t['I']) for t in todo if f"scanned({t['K']}, {t['I']})." in new}
        facts = {l for l in facts if not any(owned(l, k, i) for k, i in done)} | set(new)
    write(a.out, facts)


def write(out, facts):
    head = ('-- written by domains/cs/software/repo/scanner/git_scan.py from the scan_intent of the world it was given;\n'
            '-- do not edit: run it again\n')
    with open(out, 'w') as f:
        f.write(head + ''.join(l + '\n' for l in sorted(facts)))


if __name__ == '__main__':
    main()
