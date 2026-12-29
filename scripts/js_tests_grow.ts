// npm run test:js:grow [-- N] [--tree DIR]: no relation of the JS model may grow as a product of code by tests. A program with its
// tests is written at two sizes, N parts and 2N (each part a class handed a callback, made in one place every test goes
// through; each test with functions of its own), and @js evaluated over both. Twice the program is twice the rows of a
// relation said of the code, and four times of one said of each test and each function: over the middle of the two,
// 2 * sqrt(2), a relation is red by its name, unless KNOWN names it; one of KNOWN that grows so no more is red too.
// `--tree DIR` asks the model of another checkout.
import { execFileSync, spawnSync } from 'node:child_process';
import * as fs from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import { PROFILE } from './goldens.ts';

const ROOT = path.resolve(import.meta.dirname, '..'), argv = process.argv.slice(2), at = argv.indexOf('--tree');
const TREE = at < 0 ? ROOT : path.resolve(argv.splice(at, 2)[1]), N = Number(argv[0] ?? 40), RED = 2 * Math.SQRT2;
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'rofl-grow-')), each = (n: number, f: (i: number) => string): string => Array.from({ length: n }, (_, i) => f(i)).join('\n');

/** What grows so today, by cause; w_js_walk_tests_in_time of facts/worklist.rofl. */
const KNOWN: [string, string][] = [
  ['each test and what runs on its way', 'ran_in[walk] ran_near[walk] met_in[walk] new_in[walk] one_was_made[walk]'],
  ['each function and each file of tests that leads to it', 'leads_in[walk] home_fn[walk]'],
  ['one shared `await work()` waits for the work of every test', 'awaited[walk] open_at[effect] open_call[effect] one_of[effect] over_ring[walk]'],
  ['each thing one shared function makes, for each call of it', 'made_there[walk] handed_fn[flow]'],
  ['each caller and each effect under it', 'eff_comes_to[code]'],
];

const program = (n: number): Record<string, string> => ({
  'src/parts.ts': each(n, (i) => `export class Part${i} {
  private left = 0;
  constructor(readonly log: (s: string) => void, opts: { step: number }) { this.left = opts.step; }
  run(v: number) { return step${i}(v, this.left); }
}
export function step${i}(v: number, by: number) { return v > by ? ${i ? `step${i - 1}(v - by, by)` : 'v'} : by; }`),
  'src/all.ts': `import { ${each(n, (i) => `Part${i},`)} } from './parts';
export class Box {
  constructor(private readonly work: () => Promise<number>, private readonly log: (s: string) => void) {}
  async open() { this.log('open'); return await this.work(); }
}
export function setup(log: (s: string) => void) {
  log('start');
  return { ${each(n, (i) => `p${i}: new Part${i}(log, { step: ${i} }),`)} };
}
export async function settle(work: () => Promise<number>) { return await work(); }`,
  ...Object.fromEntries(Array.from({ length: n }, (_, i) => [`src/test/part${i}.test.ts`, `import { Box, setup, settle } from '../all';
import { step${i} } from '../parts';
suite('part ${i}', () => {
${each(4, (t) => `  test('runs ${t}', async () => {
    const seen: string[] = [];
    function note(s: string) { seen.push(s); }
    const all = setup(note);
    all.p${i}.run(${t});
    await settle(async () => step${i}(${t}, all.p${(i + t) % n}.run(1)));
    await new Box(async () => ${t}, s => note(s)).open();
  });`)}
});`])),
});

const rows = (n: number): { facts: number; of: Map<string, number>; s: string } => {
  const dir = path.join(tmp, String(n)), facts = `${dir}.rofl`, seal = path.join(tmp, 'seal.rofl');
  for (const [f, text] of Object.entries(program(n))) { fs.mkdirSync(path.dirname(path.join(dir, f)), { recursive: true }); fs.writeFileSync(path.join(dir, f), text); }
  fs.writeFileSync(seal, 'sealed(provenance).\n');
  execFileSync(process.execPath, ['--experimental-strip-types', '--no-warnings', 'domains/cs/software/code/js/scanner/cli.ts', dir, '--out', facts], { cwd: ROOT, stdio: 'ignore' });
  const r = spawnSync(path.join(ROOT, 'rust/target', PROFILE, 'rofl'), ['mesh', '--world', '@js', facts, seal], { cwd: TREE, env: { ...process.env, ROFL_HOME: TREE }, maxBuffer: 1 << 28, encoding: 'utf8' });
  if (r.status !== 0) throw new Error(`the model over ${n} parts: exit ${r.status}\n${r.stderr.slice(-800)}`);
  const of = new Map(r.stdout.split('\n').map((l) => l.split('\t')).filter((c) => c.length > 1).map((c) => [c[0], Number(c[1])]));
  return { facts: of.get('at[tree]') ?? 0, of, s: /evaluated: ([\d.]+ s)/.exec(r.stderr)?.[1] ?? '' };
};

try {
  const a = rows(N), b = rows(2 * N), floor = b.facts / 100;
  if (!a.facts || !b.of.get('runs[walk]')) throw new Error('the model answered nothing');
  const grown = new Map([...b.of].filter(([r, n]) => !r.startsWith('$') && n > floor && n / Math.max(1, a.of.get(r) ?? 0) > RED));
  const known = new Set(KNOWN.flatMap(([, rs]) => rs.split(' '))), fresh = [...grown.keys()].filter((r) => !known.has(r)), gone = [...known].filter((r) => !grown.has(r));
  console.log(`${N} parts and ${2 * N}: ${a.facts} nodes and ${b.facts} (x${(b.facts / a.facts).toFixed(2)}), ${a.s} and ${b.s}; ${grown.size} relations over x${RED.toFixed(2)}, ${grown.size - fresh.length} known`);
  for (const r of fresh) console.log(`  GROWS AS CODE BY TESTS  ${r}  ${a.of.get(r) ?? 0} -> ${grown.get(r)}: a rule writes a row for each pair; say it once for what all tests share, or name it in KNOWN with its cause`);
  for (const r of gone) console.log(`  KNOWN, GROWS SO NO MORE  ${r}: take it out of KNOWN`);
  process.exitCode = fresh.length + gone.length ? 1 : 0;
} finally { fs.rmSync(tmp, { recursive: true, force: true }); }
