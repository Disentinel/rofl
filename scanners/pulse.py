#!/usr/bin/env python3
"""The project's pulse as facts of @mgmt: stars, issues from outside, npm downloads, watchers, forks.
usage: scanners/pulse.py [--repo OWNER/NAME] [--npm PKG] HISTORY.rofl
Appends today's `observed` rows to HISTORY (once a day) and rewrites PEOPLE.rofl beside it: who starred and which issues came
from outside, with dates; models/process/mgmt/pulse.rofl says what is new since the run before. Needs `gh` signed in."""
import json, subprocess, sys, urllib.request, datetime, os, re

args = sys.argv[1:]
repo = args[args.index('--repo') + 1] if '--repo' in args else 'Disentinel/rofl'
pkg = args[args.index('--npm') + 1] if '--npm' in args else '@grafema/rofl'
hist = [a for i, a in enumerate(args) if not a.startswith('--') and (i == 0 or args[i - 1] not in ('--repo', '--npm'))][-1]
owner = repo.split('/')[0]
today = int(datetime.date.today().strftime('%Y%m%d'))
day = lambda s: int(s[:10].replace('-', ''))
q = lambda s: '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'

def gh(path, accept=None):
    out, page = [], 1
    while True:
        cmd = ['gh', 'api', f'{path}{"&" if "?" in path else "?"}per_page=100&page={page}'] + (['-H', f'Accept: {accept}'] if accept else [])
        got = json.loads(subprocess.run(cmd, check=True, capture_output=True, text=True).stdout)
        if isinstance(got, dict): return got
        out += got
        if len(got) < 100: return out
        page += 1

outside = lambda login: login != owner and not login.endswith('[bot]')
meta = gh(f'repos/{repo}')
stars = gh(f'repos/{repo}/stargazers', 'application/vnd.github.star+json')
issues = [i for i in gh(f'repos/{repo}/issues?state=all') if 'pull_request' not in i and outside(i['user']['login'])]
npm = json.load(urllib.request.urlopen(f'https://api.npmjs.org/downloads/point/last-day/{pkg}', timeout=20))

rows = [('m_stars', meta['stargazers_count'], 'gh'), ('m_outside_issues', len(issues), 'gh'),
        ('m_npm_day', npm['downloads'], 'npm'), ('m_watchers', meta['subscribers_count'], 'gh'), ('m_forks', meta['forks_count'], 'gh')]
old = open(hist).read() if os.path.exists(hist) else '-- the pulse of the project, appended once a day by scanners/pulse.py\n'
old = '\n'.join(l for l in old.splitlines() if not re.search(rf', {today}, (gh|npm)\)\.$', l)) + '\n'
open(hist, 'w').write(old + ''.join(f'observed({m}, {v}, {today}, {s}).\n' for m, v, s in rows))
people = os.path.join(os.path.dirname(os.path.abspath(hist)), 'people.rofl')
open(people, 'w').write('-- who starred and which issues came from outside, rewritten by scanners/pulse.py\n'
    + ''.join(f'starred({q(s["user"]["login"])}, {day(s["starred_at"])}).\n' for s in stars)
    + ''.join(f'issue_from({i["number"]}, {q(i["user"]["login"])}, {day(i["created_at"])}, {q(i["title"])}).\n' for i in issues))
print(f'{today}: ' + ', '.join(f'{m}={v}' for m, v, _ in rows))
