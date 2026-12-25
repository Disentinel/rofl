// npm run engine:layers -- FACTS.rofl... [--lib F.files]... [--check]: a model over facts, its rules added layer by layer
// (docs/cli.md, *Which rule runs away*). The engine adds them so by itself; this watches the rows each relation gains,
// stops the run where models/engine/by-layers.rofl says one runs away, takes that relation's rules out of a copy of
// the model and goes on from the layers that were whole. `--check`: what is left, evaluated from the files, answers
// the same.
import { spawn, spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { parseProgram } from '../src/parser.ts';
import type { BodyElem, Clause, Lit } from '../src/unify.ts';

const ROOT = path.resolve(import.meta.dirname, '..');
const ENGINE = path.join(ROOT, 'rust/target', process.env.ROFL_PROFILE ?? 'release', 'rofl');
const MODEL = path.join(ROOT, 'models/engine/by-layers.rofl');

const args = process.argv.slice(2);
const check = args.includes('--check');
const code = path.join(ROOT, 'domains/cs/software/code');
const given_libs = args.filter((_, i) => args[i - 1] === '--lib');
const libs = given_libs.length ? given_libs.map((l) => path.resolve(l)) : [`${code}/roles/roles.files`, `${code}/js/js.files`];
const facts = args.filter((a, i) => !a.startsWith('--') && args[i - 1] !== '--lib').map((f) => path.resolve(f));
if (!facts.length) { console.error('usage: npm run engine:layers -- FACTS.rofl... [--lib F.files]... [--check]'); process.exit(1); }

const work = fs.mkdtempSync(path.join(os.tmpdir(), 'rofl-layers-'));
const cache = path.join(work, 'cache');
const log = path.join(work, 'log.rofl');

type Rule = { file: string; from: number; to: number; head: string; arity: number; reads: string[] };
const named = (l: Lit) => `${l.rel}[${l.persp.k === 'a' ? l.persp.name : 'main'}]`;
const readsOf = (b: BodyElem[]): string[] => b.flatMap((e) => (e.t === 'pos' || e.t === 'neg' ? [named(e.lit)] : 'body' in e ? readsOf(e.body as BodyElem[]) : []));

// the model in a copy of its own, each rule by where it is written
const list = new Set(libs.flatMap((lib) => fs.readFileSync(lib, 'utf8').split('\n').map((l) => l.trim()).filter((l) => l && !l.startsWith('--')).map((l) => path.resolve(path.dirname(lib), l))));
const files = [...list].map((f, i) => {
  const to = path.join(work, `${i}-${path.basename(f)}`);
  fs.copyFileSync(f, to);
  return { of: path.relative(ROOT, f), to };
});
const rules: Rule[] = files.flatMap(({ to }) => {
  const lines = fs.readFileSync(to, 'utf8').split('\n');
  const out: Rule[] = [];
  let from = -1;
  for (let i = 0; i < lines.length; i++) {
    if (from < 0 && /^\s*(--.*)?$/.test(lines[i])) continue;
    if (from < 0) from = i;
    let clauses: Clause[];
    try { clauses = parseProgram(lines.slice(from, i + 1).join('\n')); } catch { continue; }
    for (const c of clauses) if (c.body.length) out.push({ file: to, from, to: i, head: named(c.head), arity: c.head.args.length, reads: readsOf(c.body) });
    from = -1;
  }
  return out;
});

const every = path.join(work, 'every.rofl');
fs.writeFileSync(every, `sealed(provenance).\n${[...new Set(rules.map((r) => r.head.split('[')[0]))].map((r) => `asks(${r}).\n`).join('')}`);
const world = [...files.map((f) => f.to), ...facts, every];
const str = (s: string) => JSON.stringify(s);
const said: string[] = [...new Set(rules.flatMap((r) => r.reads.map((s) => `reads(${str(r.head)}, ${str(s)}).`)))];

/** The rows of a question over the log. */
function ask(q: string): Record<string, string>[] {
  fs.writeFileSync(log, `${said.join('\n')}\n`);
  const r = spawnSync(ENGINE, ['ask', q, '--json', MODEL, log], { encoding: 'utf8', env: { ...process.env, XDG_CACHE_HOME: path.join(work, 'log-cache') } });
  if (r.status !== 0) throw new Error(`${q}: ${r.stderr}${r.stdout}`);
  const a = JSON.parse(r.stdout);
  const { vars, rows } = a.answers?.[0] ?? a;
  return rows.map((row: string[]) => Object.fromEntries(vars.map((v: string, i: number) => [v, row[i].replace(/^"|"$/g, '')])));
}

/** Question `q` over the world as the copy has it now, watched where `t` is a try. */
function run(q: string, dir: string, t?: number): Promise<{ code: number; out: string; err: string; away?: Record<string, string> }> {
  return new Promise((done) => {
    const p = spawn(ENGINE, ['ask', q, ...world], { env: { ...process.env, XDG_CACHE_HOME: dir } });
    const sum = crypto.createHash('sha256');
    let err = '';
    let away: Record<string, string> | undefined;
    p.stdout.on('data', (d) => sum.update(d));
    p.stderr.on('data', (d) => { err += d; });
    let read = 0;
    const runs = path.join(dir, 'rofl/runs');
    const look = () => {
      const f = fs.existsSync(runs) && fs.readdirSync(runs).find((x) => x.endsWith(`-${p.pid}.jsonl`));
      if (t === undefined || away || !f) return;
      const lines = fs.readFileSync(path.join(runs, f), 'utf8').split('\n').slice(0, -1);
      if (lines.length === read) return;
      for (const l of lines.slice(read)) count(t, JSON.parse(l));
      read = lines.length;
      write(t);
      away = ask(`runs_away(${t}, Layer, Relation, Rows)`)[0];
      if (away) p.kill('SIGUSR1');
    };
    const timer = setInterval(look, 1000);
    p.on('close', (code) => { clearInterval(timer); look(); done({ code: code ?? 70, out: sum.digest('hex'), err, away }); });
  });
}

const rows = new Map<string, number>();
const given = new Map<string, number>();
const step0 = said.length;
// what a round still being made gained so far, until the round itself is told
const coming = new Map<string, number>();
/** A round of the engine's series: its news by relation (one worker's share, alike for every relation). */
function count(t: number, r: { layer?: number; top?: [string, number][]; coming?: [string, number][] }) {
  coming.clear();
  for (const [rel, n] of r.coming ?? []) coming.set(`${t}, ${r.layer}, ${str(rel)}`, n);
  for (const [rel, n] of r.top ?? []) {
    if (r.layer === 0) { if (t === 1) given.set(rel, (given.get(rel) ?? 0) + n); continue; }
    const k = `${t}, ${r.layer}, ${str(rel)}`;
    rows.set(k, (rows.get(k) ?? 0) + n);
  }
}
function write(_: number) {
  said.length = step0;
  for (const [r, n] of given) said.push(`given(${str(r)}, ${n}).`);
  for (const k of new Set([...rows.keys(), ...coming.keys()])) said.push(`grew(${k}, ${(rows.get(k) ?? 0) + (coming.get(k) ?? 0)}).`);
}

/** Every row of the relation this rule concludes. */
const all = (r: Rule) => `${r.head}(${Array.from({ length: r.arity }, (_, k) => `X${k}`).join(', ')})`;
const q = all(rules[0]);
const out: string[] = [];
for (let t = 1; ; t++) {
  const t0 = Date.now();
  const r = await run(q, cache, t);
  const took = `${((Date.now() - t0) / 1000).toFixed(0)} s`;
  const kept = r.err.split('\n').find((l) => /taken from it as it was|computed anew/.test(l));
  if (kept) console.log(`   ${kept}`);
  if (!r.away) {
    if (r.code !== 0) { console.error(`${r.err}\nthe run ended with ${r.code}; the copy of the model is ${work}`); process.exit(r.code); }
    console.log(`${t}. every layer whole, ${took}`);
    break;
  }
  const { Layer, Relation, Rows } = r.away;
  console.log(`${t}. layer ${Layer}: ${Relation} runs away, ${took}, ${Rows} rows of one worker so far; taken out:`);
  const its = rules.filter((x) => x.head === Relation);
  if (!its.length) { console.error(`no rule of the model concludes ${Relation}; ${work}`); process.exit(1); }
  for (const x of its) {
    const lines = fs.readFileSync(x.file, 'utf8').split('\n');
    console.log(`   ${files.find((f) => f.to === x.file)!.of}:${x.from + 1}  ${lines.slice(x.from, x.to + 1).join(' ').replace(/\s+/g, ' ')}`);
    for (let i = x.from; i <= x.to; i++) lines[i] = `-- ${lines[i]}`;
    fs.writeFileSync(x.file, lines.join('\n'));
  }
  for (const m of ask(`multiplies(${t}, ${str(Relation)}, Read, Rows)`)) console.log(`   it reads ${m.Read}: ${m.Rows} rows`);
  out.push(Relation);
}
console.log(out.length ? `runs away: ${out.join(', ')}` : 'nothing runs away');
if (check) {
  const most = ask('made(T, Relation, Rows)').filter((m) => !out.includes(m.Relation) && +m.Rows < 100_000).sort((a, b) => +b.Rows - +a.Rows);
  const asked = [...new Set(most.map((m) => m.Relation))].flatMap((m) => rules.find((r) => r.head === m) ?? []).slice(0, 12);
  const other: string[] = [];
  for (const r of asked) {
    const [here, anew] = [await run(all(r), cache), await run(all(r), path.join(work, 'fresh'))];
    if (here.code !== 0 || anew.code !== 0 || here.out !== anew.out) other.push(r.head);
  }
  if (other.length) { console.error(`answer otherwise than from the files: ${other.join(', ')}; the copy of the model is ${work}`); process.exit(1); }
  console.log(`${asked.length} of the largest relations answer as evaluated from the files`);
}
fs.rmSync(work, { recursive: true, force: true });
process.exit(0);
