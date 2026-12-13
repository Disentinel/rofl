#!/usr/bin/env python3
"""The cheap, deterministic observations of @mgmt, one batch, as facts the model reads.
usage: scanners/observe.py [--repo OWNER/NAME] [OBSERVED.rofl]      (default models/process/mgmt/observed.rofl)
Rewrites OBSERVED with `observed(M, Value, yyyymmdd, "source").`, one per measure per day: today's rows replace today's
rows, the days before stay (the history that moved/improved read). Reads nothing but the tree, `gh api` and, for the
pulse, api.npmjs.org; spends no tokens.
  m_stars m_outside_issues m_npm_day m_watchers m_forks   scanners/pulse.py
  m_clean_install    the step `npm packages` of job `node` in the last finished run of ci.yml on main (1 green, 0 red)
  m_docs_contradict  models/process/mgmt/tree.rofl over scanners/tree_says.py, in the pages of guide/ and docs/
  m_docs_live        guide chapters with output whose every output block is a scripts/guide.ts BEGIN/END block
  m_ci_waste_min m_ci_red_noise m_pr_to_main_min    models/process/ci/cost.rofl over `scanners/gh_runs.py --day`, for
                     the last full UTC day, dated by it: today's runs are still being made, and one in progress has
                     no conclusion yet, so a part of a day reads low and moves as it fills. A run counts on the day it
                     was created; a request on the day it landed.
A step that fails says so on stderr and the others still write; the run then exits 1.
  m_repeat_ms m_edit_overhead_ms   a kept world of the python_oracle fixture (31 files), in a scratch cache: the second `rofl ask`
                     over the same files, wall ms; then the median of three `rofl ask` after a comment appended to a file of
                     facts (the first edit starts the live world and is not counted), wall ms, no fact moving. A small
                     world, not the reference: the sources say so
  m_eval_pass m_eval_cover   the worlds of facts/checks.rofl that load a library's oracle.rofl, asked `oracle_score(P,U,W,N)`:
                     pass = the P that pass of the N they name, in percent; cover = the libraries of the stdlib (each
                     one with an oracle.rofl, and @js) that hold an oracle.rofl, in percent
  m_threads_no_gap   `on_no_gap(B, I)` of domains/econ/mgmt/mgmt.rofl over models/process/mgmt/intents.rofl and the pull
                     requests landed on main as `(#N)` in git log, as the node's scan of Git says them: the bets that run
                     where no gap is left
Not observed, nothing deterministic reads them here:
  m_edit_work m_edit_waste   the work and the overdelete of an edit by delta: mesh's reply to an edit says only facts out, in and
                     milliseconds (rust/rofl/src/mesh/live.rs, `touched` is 0 in serve.rs); the engine must count them first
  m_fresh_agent_solved m_fresh_agent_stumbles   need a run of a fresh agent
  m_launch_list      its five items name a demo's length and a user's story
  m_vadim_answers    the owner's own judgement"""
import datetime, glob, json, os, re, shutil, subprocess, sys, tempfile, time

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.dirname(here)
args = sys.argv[1:]
repo = args[args.index('--repo') + 1] if '--repo' in args else 'Disentinel/rofl'
rest = [a for i, a in enumerate(args) if not a.startswith('--') and (i == 0 or args[i - 1] != '--repo')]
out = rest[0] if rest else os.path.join(root, 'models/process/mgmt/observed.rofl')
today = int(datetime.date.today().strftime('%Y%m%d'))
rows = []   # (measure, value, source), today's; or (measure, value, yyyymmdd, source) of another day

def run(*cmd, **kw):
    return subprocess.run(cmd, check=True, capture_output=True, text=True, **kw).stdout

def pulse():
    with tempfile.TemporaryDirectory() as d:
        run(sys.executable, os.path.join(here, 'pulse.py'), '--repo', repo, os.path.join(d, 'pulse.rofl'))
        for l in open(os.path.join(d, 'pulse.rofl')):
            m = re.match(r'observed\((m_\w+), (\d+), %d, (gh|npm)\)\.' % today, l)
            if m: rows.append((m[1], int(m[2]), m[3]))

def clean_install():
    runs = json.loads(run('gh', 'api', f'repos/{repo}/actions/workflows/ci.yml/runs', '-X', 'GET', '-f', 'branch=main',
                          '-f', 'status=completed', '-f', 'per_page=20'))['workflow_runs']
    for r in runs:
        jobs = json.loads(run('gh', 'api', f'repos/{repo}/actions/runs/{r["id"]}/jobs', '-X', 'GET', '-f', 'per_page=100'))['jobs']
        steps = [s['conclusion'] for j in jobs if j['name'] == 'node' for s in j['steps'] if s['name'] == 'npm packages']
        if any(c in ('success', 'failure') for c in steps):
            ok = 'success' in steps
            return rows.append(('m_clean_install', int(ok), f'ci.yml run {r["id"]}, job node, step npm packages: {"success" if ok else "failure"}'))

def engine():
    for p in [os.environ.get('ROFL', ''), *(os.path.join(root, 'rust/target', t, 'rofl') for t in ('release', 'fast'))]:
        if p and os.access(p, os.X_OK): return p
    raise OSError('no rofl binary (set ROFL, or build rust/target/release or fast)')

def ask(q, *files, cache=None):
    env = dict(os.environ, XDG_CACHE_HOME=cache) if cache else None
    return run(engine(), 'ask', q, *files, env=env)

def check_files(world):
    return re.findall(r'check_file\("%s", "([^"]+)"\)' % world, open(os.path.join(root, 'facts/checks.rofl')).read())

def docs_contradict():
    with tempfile.TemporaryDirectory() as d:
        says = os.path.join(d, 'says.rofl')
        open(says, 'w').write(run(sys.executable, os.path.join(here, 'tree_says.py'), root))
        got = run(engine(), 'ask', 'observed_now(m_docs_contradict, N)', os.path.join(root, 'models/process/mgmt/tree.rofl'), says)
    n = re.findall(r'\b(\d+)\b', got)
    rows.append(('m_docs_contradict', int(n[-1]) if n else 0, 'scanners/tree_says.py + models/process/mgmt/tree.rofl: a written-off word in guide/ or docs/'))

BLOCK = re.compile(r'<!-- BEGIN (?:run\+exit|run|file|draw) .*?<!-- END (?:run\+exit|run|file|draw) -->', re.S)
def hand_output(doc):
    """a fenced block outside a BEGIN/END block, with no language, that holds a line which is not a typed command; or a picture not drawn by one"""
    doc = BLOCK.sub('', doc)
    n, fence, lang, out = len(re.findall(r'!\[[^\]]*\]\(', doc)), None, '', False
    for l in doc.splitlines():
        m = re.match(r'\s*(`{3,})\s*(\S*)', l)
        if fence is None and m: fence, lang, out = m[1], m[2], False
        elif fence and m and m[1].startswith(fence) and not m[2]: n += out and not lang; fence = None
        elif fence: out = out or bool(l.strip()) and not l.lstrip().startswith(('$', '#'))
    return n

def docs_live():
    live = total = 0
    for f in sorted(glob.glob(os.path.join(root, 'guide/*.md'))):
        doc = open(f).read()
        if not BLOCK.search(doc) and not re.search(r'^`{3,}[ \t]*$', doc, re.M): continue
        total += 1
        live += not hand_output(doc)
    rows.append(('m_docs_live', live, f'guide/*.md: {live} of {total} chapters with output hold no output outside a scripts/guide.ts block'))

def ci_day():
    day = datetime.datetime.now(datetime.timezone.utc).date() - datetime.timedelta(days=1)
    when = int(day.strftime('%Y%m%d'))
    model = os.path.join(root, 'models/process/ci/cost.rofl')
    with tempfile.TemporaryDirectory() as d:
        facts = os.path.join(d, 'day.rofl')
        open(facts, 'w').write(run(sys.executable, os.path.join(here, 'gh_runs.py'), repo, '--day', day.isoformat()))
        read = open(facts).readline().strip('- \n')
        ask = lambda q: run(engine(), 'ask', q, model, facts)
        now = dict(re.findall(r'^M = (m_\w+), N = (-?\d+)$', ask('observed_now(M, N)'), re.M))
        by = ', '.join(f'{k} {int(t) // 60}' for k, t in sorted(re.findall(r'^K = (\w+), T = (\d+)$', ask('waste_by(K, T)'), re.M)))
    if 'm_ci_waste_min' not in now: raise ValueError(f'models/process/ci/cost.rofl gave no m_ci_waste_min over {read}')
    src = f'models/process/ci/cost.rofl over scanners/gh_runs.py --day {day}'
    if 'm_ci_waste_min' in now: rows.append(('m_ci_waste_min', int(now['m_ci_waste_min']), when, f'{src} ({read}): runner minutes by kind: {by}'))
    if 'm_ci_red_noise' in now: rows.append(('m_ci_red_noise', int(now['m_ci_red_noise']), when, f'{src}: red runs with no failed job'))
    if 'm_pr_to_main_min' in now: rows.append(('m_pr_to_main_min', int(now['m_pr_to_main_min']), when, f'{src}: lower median, queue label to landing'))

def timed(*cmd, cache):
    t = time.perf_counter()
    run(*cmd, env=dict(os.environ, XDG_CACHE_HOME=cache))
    return round((time.perf_counter() - t) * 1000)

def repeat_edit():
    files = [os.path.join(root, f) for f in check_files('python_oracle')]
    with tempfile.TemporaryDirectory() as d:
        c = os.path.join(d, 'cache')
        copy = []
        for f in files:   # a copy, so that an edit never touches the tree
            g = os.path.join(d, os.path.relpath(f, root)); os.makedirs(os.path.dirname(g), exist_ok=True); shutil.copy(f, g); copy.append(g)
        q = ['ask', 'oracle_score(P,U,W,N)', *copy]
        timed(engine(), *q, cache=c)
        again = timed(engine(), *q, cache=c)
        facts = next(g for g in copy if g.endswith('python/oracle/expected.rofl'))
        ms = []
        for i in range(4):
            open(facts, 'a').write(f'-- observe {i}\n')
            ms.append(timed(engine(), *q, cache=c))
    rows.append(('m_repeat_ms', again, 'the second `rofl ask oracle_score` over the 31 files of world python_oracle, kept world, wall ms (a small world, not the reference)'))
    rows.append(('m_edit_overhead_ms', sorted(ms[1:])[1], f'median of 3 `rofl ask` after a comment appended to examples/python/oracle/expected.rofl, wall ms, world python_oracle (the first edit, {ms[0]} ms, starts the live world)'))

CODE = os.path.join(root, 'domains/cs/software/code')

def stdlib():
    """A language's library of builtins is one with an oracle.rofl, and @js, whose builtins came first without one."""
    have = sorted(os.path.relpath(os.path.dirname(f), CODE) for f in glob.glob(os.path.join(CODE, '**/oracle.rofl'), recursive=True))
    return sorted(set(have) | {'js'}), have

def oracle_worlds(have):
    """The checks of facts/checks.rofl that load a library's oracle.rofl."""
    text = open(os.path.join(root, 'facts/checks.rofl')).read()
    return sorted({w for l in have for w in re.findall(r'check_file\("(\w+)", "domains/cs/software/code/%s/oracle\.rofl"\)' % re.escape(l), text)})

def evals():
    with tempfile.TemporaryDirectory() as d:
        libs, have = stdlib()
        got = [(w, ask('oracle_score(P,U,W,N)', *(os.path.join(root, f) for f in check_files(w)), cache=d)) for w in oracle_worlds(have)]
    score = {w: [int(x) for x in re.findall(r'[PUWN] = (\d+)', g)] for w, g in got}
    for w, v in score.items():
        if len(v) != 4: raise ValueError(f'oracle_score of {w} gave no P, U, W, N')
    p, n = sum(v[0] for v in score.values()), sum(v[3] for v in score.values())
    rows.append(('m_eval_pass', round(100 * p / n), 'oracle_score of ' + ', '.join(f'{w} {v[0]} pass, {v[1]} unknown, {v[2]} wrong of {v[3]}' for w, v in score.items())))
    rows.append(('m_eval_cover', round(100 * len(have) / len(libs)), f'{len(have)} of {len(libs)} stdlib libraries hold an oracle.rofl: ' + ', '.join(have)))

def no_gap():
    log = run('git', '-C', root, 'log', '--format=%cs %s', 'origin/main' if subprocess.run(['git', '-C', root, 'rev-parse', '-q', '--verify', 'origin/main'], capture_output=True).returncode == 0 else 'HEAD')
    landed = {}
    for l in log.splitlines():
        m = re.match(r'(\d{4})-(\d\d)-(\d\d) .*\(#(\d+)\)$', l)
        if m: landed.setdefault(m[4], m[1] + m[2] + m[3])
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, 'landed.rofl')
        open(f, 'w').write('edb(landed).\n' + ''.join(f'landed(pr_{n}, {w}).\n' for n, w in landed.items()))
        got = ask('on_no_gap(B, I)', os.path.join(root, 'domains/econ/mgmt/mgmt.rofl'), os.path.join(root, 'models/process/mgmt/intents.rofl'), f, cache=d)
    bets = re.findall(r'^B = (\w+)', got, re.M)
    rows.append(('m_threads_no_gap', len(bets), f'on_no_gap of domains/econ/mgmt/mgmt.rofl over models/process/mgmt/intents.rofl and {len(landed)} landed pull requests of git log: ' + (', '.join(bets) or 'none')))

failed = []
for step in (pulse, clean_install, docs_contradict, docs_live, ci_day, repeat_edit, evals, no_gap):
    try: step()
    except (subprocess.CalledProcessError, OSError, KeyError, ValueError) as e:
        failed.append(step.__name__)
        print(f'observe.py: {step.__name__} failed, its measures not written: {e}' + (f'\n{e.stderr.strip()[-400:]}' if getattr(e, 'stderr', None) else ''), file=sys.stderr)
rows = [r if len(r) == 4 else (r[0], r[1], today, r[2]) for r in rows]

old = open(out).read().splitlines() if os.path.exists(out) else ['-- observed(M, Value, yyyymmdd, "source"): the measures no one types, written by scanners/observe.py, a day each, the days before kept']
old = [l for l in old if not any(l.startswith(f'observed({m}, ') and f', {w}, ' in l for m, _, w, _ in rows)]
q = lambda s: '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'
open(out, 'w').write('\n'.join(old) + '\n' + ''.join(f'observed({m}, {v}, {w}, {q(s)}).\n' for m, v, w, s in rows))
print(f'{today}: ' + ', '.join(f'{m}={v}' + ('' if w == today else f' (of {w})') for m, v, w, _ in rows))
sys.exit(1 if failed else 0)
