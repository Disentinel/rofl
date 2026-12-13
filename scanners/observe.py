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
Not observed, nothing deterministic reads them: m_threads_no_gap (the working threads and their bets live in the
project's chat, not in a file or an API) and m_launch_list (its five items name a demo's length and a user's story)."""
import datetime, glob, json, os, re, subprocess, sys, tempfile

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

failed = []
for step in (pulse, clean_install, docs_contradict, docs_live, ci_day):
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
