#!/usr/bin/env python3
"""The project's pulse as facts of @mgmt: stars, issues from outside, npm downloads, watchers, forks.
usage: scanners/pulse.py [--repo OWNER/NAME] [--npm PKG] HISTORY.rofl
Appends today's `observed` rows to HISTORY (once a day) and rewrites PEOPLE.rofl beside it: who starred and which issues came
from outside, with dates; models/process/mgmt/pulse.rofl says what is new since the run before. Needs `gh` signed in.
The numbers come from `GET repos/R` (stargazers_count, subscribers_count, forks_count), which a fine-grained token may read;
the lists (stargazers, issues) only name people and count issues from outside. A list the token may not read (401/403) is
skipped with one line on stderr: its names stay as the last run wrote them, its count is not observed, and the run goes on.
ROFL_NPM_API replaces https://api.npmjs.org (the test serves a file)."""
import json, subprocess, sys, urllib.request, datetime, os, re

args = sys.argv[1:]
repo = args[args.index('--repo') + 1] if '--repo' in args else 'Disentinel/rofl'
pkg = args[args.index('--npm') + 1] if '--npm' in args else '@grafema/rofl'
hist = [a for i, a in enumerate(args) if not a.startswith('--') and (i == 0 or args[i - 1] not in ('--repo', '--npm'))][-1]
owner = repo.split('/')[0]
today = int(datetime.date.today().strftime('%Y%m%d'))
day = lambda s: int(s[:10].replace('-', ''))
q = lambda s: '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'

class Denied(Exception): pass

def gh(path, accept=None):
    out, page = [], 1
    while True:
        cmd = ['gh', 'api', f'{path}{"&" if "?" in path else "?"}per_page=100&page={page}'] + (['-H', f'Accept: {accept}'] if accept else [])
        p = subprocess.run(cmd, capture_output=True, text=True)
        if p.returncode and re.search(r'HTTP 40[13]\b', p.stderr): raise Denied(path.split('?')[0])
        if p.returncode: raise subprocess.CalledProcessError(p.returncode, cmd, p.stdout, p.stderr)
        got = json.loads(p.stdout)
        if isinstance(got, dict): return got
        out += got
        if len(got) < 100: return out
        page += 1

outside = lambda login: login != owner and not login.endswith('[bot]')
meta = gh(f'repos/{repo}')
def names(path, accept=None):
    try: return gh(path, accept)
    except Denied as e: print(f'pulse.py: {e} not readable with this token (401/403): its names skipped', file=sys.stderr)

stars = names(f'repos/{repo}/stargazers', 'application/vnd.github.star+json')
issues = names(f'repos/{repo}/issues?state=all')
issues = None if issues is None else [i for i in issues if 'pull_request' not in i and outside(i['user']['login'])]
npm = json.load(urllib.request.urlopen(f'{os.environ.get("ROFL_NPM_API", "https://api.npmjs.org")}/downloads/point/last-day/{pkg}', timeout=20))

rows = [('m_stars', meta['stargazers_count'], 'gh'), *([('m_outside_issues', len(issues), 'gh')] if issues is not None else []),
        ('m_npm_day', npm['downloads'], 'npm'), ('m_watchers', meta['subscribers_count'], 'gh'), ('m_forks', meta['forks_count'], 'gh')]
old = open(hist).read() if os.path.exists(hist) else '-- the pulse of the project, appended once a day by scanners/pulse.py\n'
old = '\n'.join(l for l in old.splitlines() if not re.search(rf', {today}, (gh|npm)\)\.$', l)) + '\n'
open(hist, 'w').write(old + ''.join(f'observed({m}, {v}, {today}, {s}).\n' for m, v, s in rows))
people = os.path.join(os.path.dirname(os.path.abspath(hist)), 'people.rofl')
was = open(people).read().splitlines() if os.path.exists(people) else []
kept = lambda rel: [l + '\n' for l in was if l.startswith(rel + '(')]
open(people, 'w').write('-- who starred and which issues came from outside, rewritten by scanners/pulse.py\n'
    + (''.join(f'starred({q(s["user"]["login"])}, {day(s["starred_at"])}).\n' for s in stars) if stars is not None else ''.join(kept('starred')))
    + (''.join(f'issue_from({i["number"]}, {q(i["user"]["login"])}, {day(i["created_at"])}, {q(i["title"])}).\n' for i in issues) if issues is not None else ''.join(kept('issue_from'))))
print(f'{today}: ' + ', '.join(f'{m}={v}' for m, v, _ in rows))
