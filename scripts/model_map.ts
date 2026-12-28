// npm run model:map -- [MODEL] [EXPLAINED.json ...] [--ask L]: what a model written in ROFL is made of, read from its rules by
// models/engine/model-map.rofl and model-twice.rofl over the lint of rules (domains/cs/software/lint). MODEL is a library with the
// roles below it (js by itself; rust, python, react), as in `npm run lint:met`. An EXPLAINED.json is what `rofl explain --json @MODEL FACTS`
// said over real code: with some, the rules that concluded nothing over any of them are counted too, by file.
// `--ask L` prints the answer to one literal instead, `--ask 'for_nothing(Q)'`, as `rofl ask` does.
import { execFileSync, spawnSync } from 'node:child_process';
import * as fs from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import { worlds, PROFILE } from './goldens.ts';

const ROOT = path.resolve(import.meta.dirname, '..'), RUST = path.join(ROOT, 'rust/target', PROFILE, 'rofl');
const argv = process.argv.slice(2), at = argv.indexOf('--ask'), asked = at < 0 ? null : argv.splice(at, 2)[1];
const model = argv[0] && !argv[0].endsWith('.json') ? argv.shift()! : 'js';
const world = worlds().find((w) => w.name === `lint_${model}`);
if (!world) throw new Error(`no model ${model}: a library of domains/ with the roles below it, by its name (js, rust, python)`);
const rel = world.files.map((f) => path.relative(ROOT, path.resolve(ROOT, f)));
let own = path.dirname(rel.at(-1)!);
while (!fs.existsSync(path.join(ROOT, own, 'library.rofl'))) own = path.dirname(own);
const files = rel.filter((f) => f.startsWith(`${own}/`) && !/\/(lint|met)\.rofl$/.test(f));

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'model-map-')), facts = path.join(tmp, 'facts.rofl');
const said = (cmd: string, args: string[]) => execFileSync(cmd, args, { cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 30 });
const fired = [...new Set(argv.flatMap((f) => (JSON.parse(fs.readFileSync(f, 'utf8')).by_rule as [string, number, number, number, string | null, string][])
  .map((r) => `ran(${r[5].replace(/_v\d+$/, '')}, ${r[3] > 0 ? 'fired' : 'silent'}).`)))];
fs.writeFileSync(facts, [
  said(process.execPath, ['--experimental-strip-types', '--no-warnings', 'scanners/rules_at.ts', ...files]),
  said('python3', ['scanners/model_asked.py', ...files]), ...fired].join('\n'));
const all = [...rel, 'models/engine/model-map.rofl', 'models/engine/model-twice.rofl', facts];
type Row = string[];
const short = (x: string) => x.replace(/^r\((\w+), ?(\w+)\)$/, '$1[$2]').replace(`"${own}/`, '').replace(/"/g, '');
const count = (rows: Row[]) => rows.sort((a, b) => +b.at(-1)! - +a.at(-1)!);
if (asked) {
  process.exitCode = spawnSync(RUST, ['ask', asked, ...all], { cwd: ROOT, stdio: 'inherit' }).status ?? 70;
} else {
  // a question and how its answer is headed: one evaluation answers them all
  const silent = `rules that concluded nothing over ${argv.length} projects, of how many`;
  const parts: [title: string, question: string, sorted: boolean, most: number][] = [
    [`@${model} by book: relations, rules`, 'area(B, Q, N)', true, 30],
    ['what the columns hold, relations', 'entity_in(S, N)', true, 12],
    ['the relations most rules read', 'read_by(Q, N)', true, 20],
    ['steps, made by one rule for one rule', 'step(Q)', false, 0],
    ['other names for the same rows', 'alias(Q, P)', false, 50],
    ['rules another rule of the relation covers', 'covered_at(F, L, F2, L2)', false, 50],
    ['rules written twice', 'twice_at(R, F, L)', false, 50],
    ['rules that differ in constants alone: relation, first of the group, how many', 'table_at(Q, F, L, N)', true, 12],
    ['rules nothing outside the model leads to', 'lost_in(F, N)', true, 30],
    ['rules only a test or an example leads to', 'tested_in(F, N)', true, 30],
    ...(fired.length > 0 ? [[silent, 'silent_in(F, M, N)', true, 80] as [string, string, boolean, number]] : []),
  ];
  const answers = said(RUST, ['load', '--json', ...parts.flatMap(([, q]) => ['--ask', q]), ...all]).trim().split('\n').map((l) => JSON.parse(l));
  parts.forEach(([title, , sorted, most], i) => {
    if (answers[i].ok !== true || answers[i].partial) throw new Error(`${parts[i][1]}: ${JSON.stringify(answers[i]).slice(0, 300)}`);
    const all = (answers[i].rows as Row[]).map((r) => r.map(short)), rows = (sorted ? count(all.filter((r) => r.at(-1) !== '0')) : all).slice(0, most);
    console.log(`\n${title} (${all.length})`);
    for (const r of rows) console.log(`  ${r.join('  ')}`);
    if (most > 0 && all.length > most) console.log(`  .. ${all.length - most} more`);
  });
}
fs.rmSync(tmp, { recursive: true });
