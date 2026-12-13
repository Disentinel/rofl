// test/pulse-denied.test.ts — scanners/pulse.py under a token that may read `repos/R` and not its lists. A fine-grained
// token gets 403 on /stargazers (anonymous 401), and the pulse failed the whole of scanners/observe.py on the server.
// The numbers m_stars, m_watchers, m_forks come from `repos/R` alone; a denied list skips its names with one line on
// stderr and keeps the names the run before wrote. `gh` is a fake on PATH, npm a file served by ROFL_NPM_API.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as fs from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import { spawnSync } from 'node:child_process';

const ROOT = path.resolve(import.meta.dirname, '..');

function pulse(denied: string[]): { status: number | null; stderr: string; hist: string; people: string } {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'pulse-denied-'));
  const deny = denied.map((l) => `  *${l}*) echo "gh: Resource not accessible by personal access token (HTTP 403)" >&2; exit 1;;`).join('\n');
  fs.writeFileSync(path.join(d, 'gh'), `#!/bin/sh
case "$2" in
${deny}
  repos/o/r\\?*) echo '{"stargazers_count": 7, "subscribers_count": 2, "forks_count": 3}';;
  *stargazers*) echo '[{"starred_at": "2026-12-01T00:00:00Z", "user": {"login": "new"}}]';;
  *issues*) echo '[{"number": 5, "title": "t", "created_at": "2026-12-02T00:00:00Z", "user": {"login": "outsider"}}]';;
  *) echo "fake gh: $2" >&2; exit 2;;
esac
`, { mode: 0o755 });
  fs.mkdirSync(path.join(d, 'npm/downloads/point/last-day/pkg'), { recursive: true });
  fs.writeFileSync(path.join(d, 'npm/downloads/point/last-day/pkg/index'), '{"downloads": 11}');
  fs.writeFileSync(path.join(d, 'people.rofl'), 'starred("before", 20261101).\nissue_from(1, "x", 20261101, "old").\n');
  const r = spawnSync('python3', [path.join(ROOT, 'scanners/pulse.py'), '--repo', 'o/r', '--npm', 'pkg/index', path.join(d, 'hist.rofl')],
    { encoding: 'utf8', env: { ...process.env, PATH: `${d}:${process.env.PATH}`, ROFL_NPM_API: `file://${d}/npm` } });
  const read = (f: string): string => fs.existsSync(path.join(d, f)) ? fs.readFileSync(path.join(d, f), 'utf8') : '';
  return { status: r.status, stderr: r.stderr, hist: read('hist.rofl'), people: read('people.rofl') };
}
const value = (hist: string, m: string): number | undefined => { const x = new RegExp(`observed\\(${m}, (\\d+), `).exec(hist); return x ? +x[1] : undefined; };

test('a 403 on the lists still gives the three numbers, skips the names and keeps the old ones', () => {
  const r = pulse(['stargazers', 'issues']);
  assert.equal(r.status, 0, r.stderr);
  assert.deepEqual(['m_stars', 'm_watchers', 'm_forks', 'm_npm_day'].map((m) => value(r.hist, m)), [7, 2, 3, 11]);
  assert.equal(value(r.hist, 'm_outside_issues'), undefined, 'a denied issue list is not a count of 0');
  assert.equal(r.stderr.match(/names skipped/g)?.length, 2, r.stderr);
  assert.match(r.people, /^starred\("before", 20261101\)\.$/m);
  assert.match(r.people, /^issue_from\(1, "x", 20261101, "old"\)\.$/m);
});

test('readable lists: names rewritten, outside issues counted', () => {
  const r = pulse([]);
  assert.equal(r.status, 0, r.stderr);
  assert.equal(value(r.hist, 'm_outside_issues'), 1);
  assert.match(r.people, /^starred\("new", 20261201\)\.$/m);
  assert.doesNotMatch(r.people, /"before"/);
  assert.equal(r.stderr, '');
});

test('a denied repos/R is still a failure: the numbers are not invented', () => {
  const r = pulse(['repos/o/r?']);
  assert.notEqual(r.status, 0);
  assert.equal(r.hist, '');
});
