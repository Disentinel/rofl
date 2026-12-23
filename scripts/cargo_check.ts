// scripts/cargo_check.ts — every cargo test of rust/rofl, each in a process of its own (npm run test:cargo).
//
//   node --experimental-strip-types scripts/cargo_check.ts [--only PATTERN] [--shard I/N] [--times FILE]
//
// The tests are asked of cargo (`--no-run`, then each binary's `--list`), so a new test file is run by being there: CI
// once named its test files in ci.yml, nine of fifty-nine, and eight tests of the others were red with nobody to see it.
// A test known to be red is named in KNOWN beside the item of facts/worklist.rofl that is to mend it, and the list is
// exact: a red beside it fails the run, and so does one of it that passes again, to be struck out.
import { spawn, spawnSync } from 'node:child_process';
import * as fs from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';

const ROOT = path.resolve(import.meta.dirname, '..');
const LIMIT_S = 240;
const KNOWN: Record<string, string[]> = {
  w_cargo_tests_ci_does_not_run: [
    'retract_set random_js_steps_1', 'retract_set random_js_steps_2', 'retract_set random_js_steps_3', 'retract_set random_js_steps_4', 'retract_set random_js_steps_5',
    'kept js_sources_edited_go_by_delta',
    'stages a_fact_read_only_above_the_cut_is_retracted_as_fresh', 'stages a_file_swapped_in_a_staged_world_is_the_world_evaluated_with_it',
  ],
};

// a sweep over every world, run in parts by a variable its test reads
const PARTS: Record<string, [string, number]> = { 'asks_cone every_derived_relation_asked_answers_as_the_whole_world_or_refuses': ['ASKS_SHARD', 3] };

const arg = (k: string) => { const i = process.argv.indexOf(k); return i > 0 ? process.argv[i + 1] : undefined; };
const only = arg('--only') && new RegExp(arg('--only')!);
const built = spawnSync('cargo', ['test', '--profile', process.env.ROFL_PROFILE ?? 'fast', '-p', 'rofl', '--no-run', '--message-format=json-render-diagnostics'],
  { cwd: path.join(ROOT, 'rust'), encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'inherit'] });
if (built.status !== 0) process.exit(built.status ?? 1);
type Artifact = { reason: string; executable: string | null; target: { name: string; kind: string[] }; profile: { test: boolean } };
const bins = built.stdout.split('\n').filter(Boolean).map((l) => JSON.parse(l) as Artifact).filter((a) => a.reason === 'compiler-artifact' && a.executable && a.profile.test)
  .map((a) => ({ exe: a.executable!, name: a.target.kind[0] === 'test' ? a.target.name : a.target.kind[0] }));
const cwd = path.join(ROOT, 'rust/rofl');
const list = (exe: string, ...more: string[]) => [...spawnSync(exe, ['--list', '--format', 'terse', ...more], { cwd, encoding: 'utf8' }).stdout.matchAll(/^(.+): test$/gm)].map((m) => m[1]);
const tests = bins.flatMap(({ exe, name }) => { const off = new Set(list(exe, '--ignored')); return list(exe).filter((t) => !off.has(t)).flatMap((t) => {
  const [v, n] = PARTS[`${name} ${t}`] ?? ['', 1];
  return Array.from({ length: n }, (_, i) => ({ exe, test: t, name: `${name} ${t}${v && ` ${i + 1}/${n}`}`, env: v ? { [v]: `${i}/${n}` } : {} }));
}); })
  .filter((t) => !only || only.test(t.name))
  // cargo names the binaries as it built them, another order on each machine: the parts are cut from one order
  .sort((x, y) => (x.name < y.name ? -1 : 1));
const [part, parts] = (arg('--shard') ?? '1/1').split('/').map(Number);
if (parts > 1) tests.splice(0, tests.length, ...tests.filter((_, i) => i % parts === part - 1));
if (!tests.length) { console.error('no test to run'); process.exit(2); }

const known = new Map(Object.entries(KNOWN).flatMap(([w, ts]) => ts.map((t) => [t, w] as const)));
const took: [string, number][] = [];
const red: string[] = [], held: string[] = [];
const t0 = Date.now();
const run = ({ exe, test, name, env }: typeof tests[number]) => new Promise<void>((done) => {
  const at = Date.now(), p = spawn(exe, ['--exact', test, '--nocapture'], { cwd, env: { ...process.env, ...env }, detached: true, stdio: ['ignore', 'pipe', 'pipe'] });
  let out = '', over = false;
  for (const s of [p.stdout, p.stderr]) s.on('data', (d: Buffer) => { out = (out + d).slice(-20000); });
  // (what the test itself started ends with it)
  const clock = setTimeout(() => { over = true; try { process.kill(-p.pid!, 'SIGKILL'); } catch { /* it ended */ } }, LIMIT_S * 1000);
  p.on('exit', (code) => {
    clearTimeout(clock);
    took.push([name, Date.now() - at]);
    const w = known.get(name);
    if (code === 0 && w) red.push(`${name}\n     passes again: strike it out of KNOWN (${w})`);
    else if (code !== 0 && w) held.push(`${name}: ${w}`);
    else if (code !== 0) red.push(`${name}\n     ${over ? `not done in ${LIMIT_S} s` : out.trim().split('\n').slice(-25).join('\n     ')}`);
    done();
  });
});
const queue = [...tests], jobs = Number(process.env.ROFL_JOBS) || os.availableParallelism();
await Promise.all(Array.from({ length: jobs }, async () => { for (let t; (t = queue.shift());) await run(t); }));

took.sort((a, b) => b[1] - a[1]);
if (arg('--times')) fs.writeFileSync(arg('--times')!, took.map(([n, ms]) => `${n}\t${ms}\n`).join(''));
for (const h of held.sort()) console.log(`known red  ${h}`);
for (const r of red.sort()) console.log(`FAIL ${r}`);
for (const k of only || parts > 1 ? [] : known.keys()) if (!tests.some((t) => t.name === k)) { red.push(k); console.log(`FAIL ${k}\n     is in KNOWN and no test is named so`); }
console.log(`${tests.length - red.length - held.length}/${tests.length} cargo tests of ${bins.length} binaries, ${held.length} known red, ${((Date.now() - t0) / 1000).toFixed(0)} s; slowest: ${took.slice(0, 5).map(([n, ms]) => `${n} ${(ms / 1000).toFixed(0)} s`).join(', ')}`);
process.exit(red.length ? 1 : 0);
