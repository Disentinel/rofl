// npm run lint:met -- [MODEL] [FACTS.rofl | X.world.rofl | EXPLAINED.json ...] [--write]: what the rules the lint names
// (domains/cs/software/lint) cost over real code. Each world is evaluated once by `rofl explain --json` (or the answer of one, kept in a
// file, is read). Of a rule is kept its largest join at one key, N asks by M rows, and what it read for nothing, its
// steps past 50 for each new fact, in 10 000 of the world's: `shape_met(Rule, N, M, S)` in the model's met.rofl, which excuses it
// while both are small (shapes.rofl, `lint_small`). The most over what was measured before and now is kept, so records of
// foreign code are added by whoever has them. With no world named, those of this tree (HERE).
// It also names each rule that is new or changed against origin/main (or `--since REF`) and whose two sides never shared a
// value in any of them: a case of examples/checks shows it, or it is stale.
//   red (exit 1): a rule the lint names with no number; one whose join came to twice its number and past lint_small; a
//   finding owed to no open work, or more of them than at REF.
import { execFile, execFileSync } from 'node:child_process';
import * as fs from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import { promisify } from 'node:util';
import { worlds, PROFILE } from './goldens.ts';

const ROOT = path.resolve(import.meta.dirname, '..'), RUST = path.join(ROOT, 'rust/target', PROFILE, 'rofl'), run = promisify(execFile);
const HERE: Record<string, (tmp: string) => string[]> = {
  js: (tmp) => ['src', 'examples/checks'].map((d) => {
    const out = path.join(tmp, `${d.replace('/', '-')}.rofl`);
    execFileSync(process.execPath, ['--experimental-strip-types', '--no-warnings', 'domains/cs/software/code/js/scanner/cli.ts', d, '--out', out], { cwd: ROOT, stdio: 'ignore' });
    return out;
  }),
  rust: () => ['models/engine/code.world.rofl'],
};
type Met = { n: number; m: number; s: number; text: string };
const argv = process.argv.slice(2), write = argv.includes('--write'), names = argv.filter((a) => !a.startsWith('--'));
const model = names[0] && !/\.(rofl|json)$/.test(names[0]) ? names.shift()! : 'js';
const world = worlds().find((w) => w.name === `lint_${model}`);
if (!world) throw new Error(`no model ${model}: a library of domains/ with the roles below it, by its name (react, rust, python)`);
let own = path.dirname(path.relative(ROOT, world.files.at(-1)!));
while (!fs.existsSync(path.join(ROOT, own, 'library.rofl'))) own = path.dirname(own);
const file = path.join(ROOT, own, 'met.rofl'), row = /^shape_met\((\w+), (\d+), (\d+), (\d+)\)\.(?:  -- (.*))?$/gm;
const read = (f: string): Map<string, Met> => {
  const out = new Map<string, Met>();
  for (const [, r, n, m, s, text] of fs.existsSync(f) ? fs.readFileSync(f, 'utf8').matchAll(row) : []) out.set(r, most(out.get(r), { n: +n, m: +m, s: +s, text: text ?? '' }));
  return out;
};
function most(a: Met | undefined, b: Met): Met {
  if (!a) return b;
  const x = a.n * a.m >= b.n * b.m ? a : b;
  return { n: x.n, m: x.m, s: Math.max(a.s, b.s), text: b.text || a.text };
}

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'lint-met-'));
const [asked, written, ...costs] = await Promise.all([
  run(RUST, ['ask', '--json', 'shape_hit_head(S, R, H)', ...world.files], { cwd: ROOT, maxBuffer: 1 << 30 }),
  run(RUST, ['ask', '--json', 'premise_lit(R, 1, _)', ...world.files], { cwd: ROOT, maxBuffer: 1 << 30 }),
  ...split(names.length > 0 ? names : HERE[model]?.(tmp) ?? [], 2).map(async (files) => {
    const out: { steps: number; by_rule: [string, number, number, number, string | null, string, number, number, number][] }[] = [];
    for (const f of files) {
      if (f.endsWith('.json')) { out.push(JSON.parse(fs.readFileSync(f, 'utf8'))); continue; }
      const { stdout } = await run(RUST, ['explain', '--json', ...(f.endsWith('world.rofl') ? [f] : [`@${model}`, f])], { cwd: ROOT, maxBuffer: 1 << 30, env: { ...process.env, ROFL_JOBS: String(Math.max(1, os.availableParallelism() >> 1)) } });
      out.push(JSON.parse(stdout));
    }
    return out;
  }),
]);
fs.rmSync(tmp, { recursive: true });
function split<T>(xs: T[], k: number): T[][] { return Array.from({ length: k }, (_, i) => xs.filter((_, j) => j % k === i)); }

// what the models below have measured is theirs to say
const below = new Set(world.files.filter((f) => f.endsWith('/met.rofl') && f !== file).flatMap((f) => [...read(f).keys()]));
const { rows, places } = JSON.parse(asked.stdout) as { rows: string[][]; places: Record<string, { file: string; text: string }> };
const hits = new Map(rows.filter(([, r]) => !below.has(r) && !places[r]?.file.includes('/software/lint/')).map(([, r, h]) => [r, places[r]?.text ?? h]));
const now = new Map<string, Met>();
for (const w of costs.flat()) for (const [, steps, fresh, , , r, n, m] of w.by_rule) if (hits.has(r)) {
  // (of a small world it says little: most of its steps are the front of any)
  now.set(r, most(now.get(r), { n, m, s: w.steps < 1e7 ? 0 : Math.round(Math.max(0, steps - 50 * fresh) / w.steps * 1e4), text: hits.get(r)! }));
}
const was = read(file), red: string[] = [];
const met = new Map([...hits].map(([r, h]) => [r, most(was.get(r), now.get(r) ?? { n: 0, m: 0, s: 0, text: h })]));
for (const [r, h] of hits) {
  const a = was.get(r), b = now.get(r);
  if (!a) red.push(`${r} ${h}: no number yet`);
  else if (b && b.n >= 8 && b.m >= 8 && b.n * b.m >= 1000 && b.n * b.m >= 2 * a.n * a.m) red.push(`${r} ${h}: ${b.n} asks by ${b.m} rows at one key, ${a.n} by ${a.m} when it was measured`);
}
function text(f: string): string { return fs.existsSync(path.join(ROOT, f)) ? fs.readFileSync(path.join(ROOT, f), 'utf8') : ''; }
const since = argv.find((a) => a.startsWith('--since='))?.slice(8) ?? 'origin/main', work = text('facts/worklist.rofl');
const git = (...a: string[]) => { try { return execFileSync('git', a, { cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'ignore'] }); } catch { return null; } };
// what waits for work: each of an open item, and never more of them than SINCE owes, over all the models
let owed = 0;
for (const f of git('ls-files', '*/lint.rofl')!.trim().split('\n')) for (const [, r, w] of text(f).matchAll(/^shape_owed\((\w+), \w+, (\w+)\)/gm)) {
  owed++;
  if (!work.includes(`work_state(${w}, open)`)) red.push(`${r}: owed to ${w}, which is no open item of facts/worklist.rofl`);
}
// (the declaration of shape_owed is a row more: a REF from before it says nothing)
const then = git('grep', '-hE', '^(edb\\()?shape_owed[()]', since, '--', 'domains/*.rofl')?.trim().split('\n').length;
if (then && owed > then - 1) red.push(`${owed} findings owed, ${then - 1} at ${since}: mend one for each new one`);
if (write) {
  fs.writeFileSync(file, `-- ${own}/met.rofl — WHAT EACH RULE THE LINT NAMES COST WHERE IT WAS MEASURED. Written by \`npm run lint:met -- ${model} --write\`:\n`
    + '-- shape_met(Rule, N, M, S): at one key N asks by M rows, and S of 10 000 steps past 50 for each new fact, the most over the worlds measured; 0 by 0: it never ran there.\n'
    + [...met].sort(([a], [b]) => (a < b ? -1 : 1)).map(([r, x]) => `shape_met(${r}, ${x.n}, ${x.m}, ${x.s}).  -- ${x.text.slice(0, 150)}\n`).join(''));
}

// a rule on a line of the change, with a premise that was asked and never met
const fresh = new Set<string>(), diff = git('diff', '-U0', '--no-prefix', since, '--', own);
if (diff === null) console.log(`no ${since} here: which rules are new, and how many findings it owes, is not said`);
else {
  let f = '';
  for (const l of diff.split('\n')) {
    if (l.startsWith('+++ ')) f = l.slice(4);
    const at = /^@@ \S+ \+(\d+)(?:,(\d+))? @@/.exec(l);
    for (let i = 0; at && i < +(at[2] ?? 1); i++) fresh.add(`${f}:${+at[1] + i}`);
  }
}
const ran = costs.flat().flatMap((w) => w.by_rule), concluded = new Set(ran.filter((r) => r[3] > 0).map((r) => r[5]));
const unmet = new Map(ran.filter((r) => r[8] > 0 && !concluded.has(r[5])).map((r) => [r[5], r]));
for (const [r, [text, , , , at, , , , k]] of unmet) {
  const where = path.relative(ROOT, path.resolve(ROOT, at ?? '-'));
  if (fresh.has(where)) console.log(`never met: premise ${k} of ${text.slice(0, 160)}  (${r}, ${where})`);
}

const left = write ? red.filter((l) => /no open item|findings owed/.test(l)) : red;
console.log(`${hits.size} rules of ${model} named by the lint, ${now.size} of them ran over ${costs.flat().length} worlds${write ? `; written to ${path.relative(ROOT, file)}` : ''}`);
for (const l of left) console.log(`  ${l}`);
if (left.length > 0) { if (!write) console.log(`read each, mend it or measure it: npm run lint:met -- ${model} --write`); process.exit(1); }
