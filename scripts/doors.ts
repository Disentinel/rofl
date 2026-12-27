// scripts/doors.ts — ONE WORLD ASKED BY EVERY DOOR GIVES ONE ANSWER (npm run test:doors).
//
// A golden asks one world one way. Here each small world made at random (scripts/doors_worlds.ts) is evaluated once,
// `rofl load` on four workers, and then asked by every other way there is to it: the DOORS below. A door returns what it
// says otherwise, in words, and one that says anything is a red with the world's number, by which it comes again.
// With `--tree`, the worlds `npm test` loads instead, those with walls, ticks and retractions too, on one worker and on four.
//
//   node --experimental-strip-types scripts/doors.ts [--worlds N] [--from N] [--door D]... [--show SEED] | --tree
//
// Each door is seen to fail: scripts/agg_breaks.ts plants faults behind it (`door_NAME`), and a run of it with `--first`,
// which stops at the first red, must find one.
import { spawn, spawnSync, type ChildProcess } from 'node:child_process';
import * as fs from 'node:fs';
import * as net from 'node:net';
import * as os from 'node:os';
import * as path from 'node:path';
import * as readline from 'node:readline';
import { Rofl } from '../src/api.ts';
import { belowArgs, declared, expectedRefusal, placed, worlds, type World } from './goldens.ts';
import { made, nameOf, Random, type Made } from './doors_worlds.ts';


const ROOT = path.resolve(import.meta.dirname, '..');
const ENDS_MS = 20_000, TREE_MS = 60_000;
const args = process.argv.slice(2);
const opt = (k: string, d: string) => (args.includes(k) ? args[args.indexOf(k) + 1] : d);
const every = (k: string) => args.flatMap((a, i) => (a === k ? [args[i + 1]] : []));
const BIN = process.env.DOORS_BIN ?? path.join(ROOT, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');
const SCRATCH = path.join(os.tmpdir(), `rofl-doors-${process.env.DOORS_RUN ?? process.pid}`);

interface Said { code: number; out: string; err: string }
type Rows = Set<string>;
type Env = Record<string, string>;

const minus = (a: Rows, b: Rows): string[] => [...a].filter((x) => !b.has(x));
const same = (a: Rows, b: Rows): boolean => a.size === b.size && !minus(a, b).length;
const but = (a: Rows, drop: RegExp): Rows => new Set([...a].filter((l) => !drop.test(l)));
const UNKNOWN = /^(hole|shrug)\[/;
const known = (a: Rows): Rows => but(a, UNKNOWN);
const first = (xs: string[]): string => xs.sort().slice(0, 4).join(' | ') || 'nothing';
const differ = (what: string, whole: Rows, other: Rows): string[] =>
  same(whole, other) ? [] : [`${what}\n     the world whole alone: ${first(minus(whole, other))}\n     this way alone: ${first(minus(other, whole))}`];
const base = (fact: string): string => fact.replace(/\.$/, '');
const text = (xs: string[]): string => xs.join('\n') + '\n';

/** A directory taken away; a world lowered may still be writing itself there, so what came since goes too. */
function gone(dir: string): void {
  for (let i = 0; ; i++) {
    try { return fs.rmSync(dir, { recursive: true, force: true }); }
    catch (e) { if (i === 50) throw e; Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 100); }
  }
}

/** A directory a world is asked in, with a cache of kept worlds of its own. */
class Place {
  readonly dir: string;
  constructor(name: string) {
    this.dir = path.join(SCRATCH, name);
    gone(this.dir);
    fs.mkdirSync(this.dir, { recursive: true });
  }
  env(more: Env = {}): NodeJS.ProcessEnv { return { ...process.env, ROFL_JOBS: '4', XDG_CACHE_HOME: path.join(this.dir, 'cache'), ...more }; }
  write(file: string, ...statements: string[][]): string { fs.writeFileSync(path.join(this.dir, file), text(statements.flat())); return file; }
  /** `rofl ARGS`: its output goes to files, since a world raised to stay live holds what it was started with. */
  rofl(a: string[], more: Env = {}): Said {
    const at = (f: string) => path.join(this.dir, f), [out, err] = ['said.out', 'said.err'].map((f) => fs.openSync(at(f), 'w'));
    const p = spawnSync(BIN, a, { cwd: this.dir, env: this.env(more), stdio: ['ignore', out, err], timeout: ENDS_MS, killSignal: 'SIGKILL' });
    fs.closeSync(out); fs.closeSync(err);
    if (p.status === null) throw new Error(`rofl ${a.join(" ")} does not end: ${p.error ?? p.signal}`);
    const said = { code: p.status, out: fs.readFileSync(at('said.out'), 'utf8'), err: fs.readFileSync(at('said.err'), 'utf8') };
    if (p.status === 70 || said.err.includes('panicked')) throw new Error(`rofl ${a.join(' ')} met a defect: ${said.err.slice(-400)}`);
    return said;
  }
  json(a: string[], more: Env = {}): Record<string, any> {
    const s = this.rofl(a, more);
    try { return { ...JSON.parse(s.out), code: s.code }; } catch { throw new Error(`rofl ${a.join(' ')} exits ${s.code} and says no JSON: ${s.out.slice(0, 200)}${s.err.slice(-200)}`); }
  }
  end(): void { this.rofl(['down']); gone(this.dir); }
}

/** `rofl serve` over one file, a request at a time. */
class Served {
  private readonly p: ChildProcess;
  private readonly lines: AsyncIterator<string>;
  constructor(place: Place, file: string) {
    this.p = spawn(BIN, ['serve', file], { cwd: place.dir, env: place.env(), stdio: ['pipe', 'pipe', 'ignore'] });
    this.lines = readline.createInterface({ input: this.p.stdout! })[Symbol.asyncIterator]();
  }
  async told(op: string, more: object = {}): Promise<Record<string, any>> {
    this.p.stdin!.write(JSON.stringify({ op, session: 1, ...more }) + '\n');
    let clock: NodeJS.Timeout;
    const late = new Promise<never>((_, no) => { clock = setTimeout(() => no(new Error(`rofl serve does not answer ${op} ${JSON.stringify(more)}`)), ENDS_MS); });
    const said = await Promise.race([this.lines.next(), late]).finally(() => clearTimeout(clock));
    if (said.done) throw new Error(`rofl serve died at ${op} ${JSON.stringify(more)}`);
    return JSON.parse(said.value);
  }
  async says(op: string, more: object = {}): Promise<Record<string, any>> {
    const v = await this.told(op, more);
    if (!v.ok) throw new Error(`rofl serve refuses ${op} ${JSON.stringify(more)}: ${JSON.stringify(v).slice(0, 300)}`);
    return v;
  }
  async state(session = 1): Promise<Rows> {
    await this.says('evaluate', { session });
    return rowsOf((await this.says('state', { session })).state);
  }
  end(): void { this.p.kill('SIGKILL'); }
}

/** What a printed state says of the world's own relations, and what it says is unknown. */
let own = new Set<string>();
const STAMP = / (tick|timeless) (drv|base).*/;
const rowsOf = (state: string): Rows => new Set(state.split('\n').map((l) => l.replace(STAMP, '')).filter((l) => {
  const head = /^(\w+)(\[[^\]]*\])?\(/.exec(l);
  return head && (UNKNOWN.test(l) || own.has(head[1]) && head[2] !== '[$kernel]');
}));

/** One world under test: made, brought down to what loads, evaluated once. */
interface Asked { w: Made; r: Random; place: Place; file: string; said: string[]; whole: Rows; steps: number; ticks: string[]; reference?: Rofl | string }
const loaded = (a: Asked, more: string[] = [], env: Env = {}, files = [a.file]): Rows => {
  const s = a.place.rofl(['load', ...a.ticks, ...more, ...files], env);
  if (s.code !== 0) throw new Error(`rofl load ${[...more, ...files].join(' ')} exits ${s.code}: ${s.err.slice(-300)}`);
  return rowsOf(s.out);
};
const headOf = (a: Asked, rel: string): string => rel + (a.w.relations.get(rel)!.book || '[main]');
const literal = (a: Asked, rel: string, xs: string[]): string => `${rel}${a.w.relations.get(rel)!.book}(${xs.join(', ')})`;
const open = (a: Asked, rel: string): string[] => ['A', 'B', 'C'].slice(0, a.w.relations.get(rel)!.arity);
const concluded = (a: Asked): string[] => [...new Set(a.w.rules.map(nameOf))];
/** What holds of `rel` where it is stored; a relation answered on demand (a view, a rule only a question binds) has none. */
const rowsIn = (a: Asked, rel: string): string[][] => [...a.whole].filter((l) => l.startsWith(headOf(a, rel) + '(')).map((l) => argumentsOf(l.slice(headOf(a, rel).length + 1, -1)));

/** The arguments of a printed row, at its own commas. */
function argumentsOf(s: string): string[] {
  const out: string[] = [];
  let depth = 0, quoted = false, cur = '';
  for (let i = 0; i < s.length; i++) {
    const c = s[i];
    if (quoted && c === '\\') { cur += c + s[++i]; continue; }
    if (c === '"') quoted = !quoted;
    if (!quoted) depth += c === '(' || c === '[' ? 1 : c === ')' || c === ']' ? -1 : 0;
    if (c === ',' && !depth && !quoted) { out.push(cur); cur = ''; } else cur += c;
  }
  return [...out, cur];
}

/** Whether a state says of a row that it is not known: by a shrug of it, a value of it left open or not. */
function unsure(state: Rows): (row: string) => boolean {
  const said = [...state].flatMap((l) => {
    const atom = l.startsWith('shrug[$kernel](') ? argumentsOf(l.slice(15, -1))[0] : '', placed = /^in\((\w+),(.*)\)$/.exec(atom), it = /^(\w+)(?:\((.*)\))?$/.exec(placed ? placed[2] : atom);
    return it ? [{ head: `${it[1]}[${placed ? placed[1] : 'main'}]`, args: argumentsOf(it[2] ?? '') }] : [];
  });
  return (row) => {
    const at = row.indexOf('('), args = argumentsOf(row.slice(at + 1, -1));
    return said.some((s) => s.head === row.slice(0, at) && s.args.every((v, i) => v.includes('$unknown_value') || v === args[i]));
  };
}

/** The state of a sealed world without its saying that it is sealed. */
const unsealed = (a: Rows): Rows => new Set([...but(a, /^\w+\[\$kernel\]\(\$sealed/)].map((l) => l.replace('$cons($sealed(provenance),$nil)', '$nil')));

/** A question of `rel`: each place open, twice the same variable, or given a value a row holds or one made up. */
function question(a: Asked, rel: string, ground = false): string[] {
  const rows = rowsIn(a, rel).filter((x) => !x.some((v) => v.includes('$'))), row = rows.length && a.r.chance(0.7) ? a.r.of(rows) : null;
  return open(a, rel).map((v, i) => {
    const x = ground ? 1 : a.r.next();
    return x < 0.4 ? v : x < 0.5 ? 'A' : row ? row[i] : a.w.more.constant().replace(/, /g, ',');
  });
}
function answers(a: Asked, rel: string, q: string[]): Rows {
  const fits = (row: string[]) => {
    const given = new Map<string, string>();
    return row.every((v, i) => (/^[ABC]$/.test(q[i]) ? (given.has(q[i]) ? given.get(q[i]) === v : !!given.set(q[i], v)) : q[i] === v));
  };
  const rows = rowsIn(a, rel);
  // (a relation answered on demand: asked of src/api.ts, which answers the call as it is asked)
  if (['guarded', 'view'].includes(a.w.feature)) {
    const r = reference(a);
    const said = typeof r === 'string' ? [] : r.query(literal(a, rel, q)).rows;
    return new Set(said.map((x) => `${headOf(a, rel)}(${q.map((v) => x.bindings[v] ?? v).join(',')})`));
  }
  return new Set(rows.filter(fits).map((row) => `${headOf(a, rel)}(${row.join(',')})`));
}

/** The world with one fact or rule less, evaluated anew. */
function without(a: Asked, gone: string): Rows {
  a.place.write('less.rofl', a.w.heads, a.said.filter((x) => x !== gone));
  return loaded(a, [], {}, ['less.rofl']);
}

const BOOT = fs.readFileSync(path.join(ROOT, 'boot.rofl'), 'utf8');
/** The world as src/api.ts evaluates it, or why it refuses it. */
function reference(a: Asked): Rofl | string {
  if (a.reference) return a.reference;
  const r = new Rofl({}), budget = { budget: 2_000_000 };
  r.load(BOOT, budget);
  const x = r.load(text([...a.w.heads, ...a.said]), budget);
  if (!x.ok) return a.reference = x.diagnostics[0];
  for (let i = 0; i < a.w.ticks; i++) r.tickAdvance(budget);
  r.evaluate(budget.budget);
  return a.reference = r;
}

/** A state a wall cut: it holds nothing the whole one does not, and where it holds less it says it was cut. */
function cut(a: Asked, wall: string[], env: Env = {}): string[] {
  const s = a.place.rofl(['load', ...a.ticks, ...wall, a.file], env), here = rowsOf(s.out);
  if (![0, 3, 5].includes(s.code)) return [`${wall.join(' ')} exits ${s.code}: ${s.err.slice(-300)}`];
  // (a cell of a lattice cut short is no answer yet, and its hole says so)
  const unsettled = [...here].flatMap((l) => (l.includes('_exhausted') ? [...l.matchAll(/\$lattice\((\w+)\)/g)].map((m) => m[1]) : []));
  const settled = (x: Rows) => but(known(x), new RegExp(`^(${['-', ...unsettled].join('|')})\\[`));
  // (a tick cut short hands the next one less, and a negation there then holds more)
  const more = a.ticks.length ? [] : minus(settled(here), settled(a.whole));
  return [...(more.length ? [`${wall.join(' ')} says what does not hold: ${first(more)}`] : []),
    ...(s.code === 0 && !same(here, a.whole) && !s.out.includes('_exhausted') ? differ(`${wall.join(' ')} is short and says nothing`, a.whole, here) : [])];
}

const VERBS = ['ask', 'why', 'whynot', 'excise'] as const;

type Door = (a: Asked) => string[] | Promise<string[]>;
export const DOORS: Record<string, Door> = {
  workers: (a) => ['1', '2'].flatMap((n) => differ(`on ${n} workers`, a.whole, loaded(a, [], { ROFL_JOBS: n }))),

  order: (a) => {
    const moved = a.r.shuffled(a.said), at = a.r.below(moved.length + 1);
    return differ('in another order, in two files', a.whole, loaded(a, [], { ROFL_JOBS: '3' }, [a.place.write('one.rofl', a.w.heads, moved.slice(0, at)), a.place.write('two.rofl', moved.slice(at))]));
  },

  // no derivation kept: what a fact taken out leaves standing is then sought by the rules
  sealed: async (a) => {
    const file = a.place.write('sealed.rofl', ['sealed(provenance).'], a.w.heads, a.said), out = differ('no derivation kept', a.whole, unsealed(loaded(a, [], {}, [file])));
    if (a.ticks.length) return out;
    const s = new Served(a.place, file);
    try {
      await s.state();
      for (const f of a.r.some(a.w.facts, 2)) {
        await s.says('retract', { query: base(f) });
        out.push(...differ(`no derivation kept, ${f} taken out`, without(a, f), unsealed(await s.state())));
        await s.says('assert', { rofl: f + '\n' });
      }
      return [...out, ...differ('no derivation kept, all given back', a.whole, unsealed(await s.state()))];
    } finally { s.end(); }
  },

  // (how far a hole reaches is each engine's to say; what one holds the other holds or says it does not know)
  typescript: (a) => {
    const r = reference(a);
    if (typeof r === 'string') return [`src/api.ts refuses it: ${r}`];
    const there = rowsOf(r.store.canonicalState());
    if ([...there].some((l) => l.includes('_exhausted'))) return [];
    const [mine, its] = [unsure(a.whole), unsure(there)];
    return differ('by src/api.ts', new Set(minus(known(a.whole), there).filter((l) => !its(l))), new Set(minus(known(there), a.whole).filter((l) => !mine(l))));
  },

  // (with facts enough that a relation of its own is a column the disk takes)
  spilled: (a) => {
    const file = a.place.write('wide.rofl', a.w.heads, a.said, Array.from({ length: 160 }, (_, i) => `e(k${i % 23}, k${i * 7 % 41}).`)), whole = loaded(a, [], {}, [file]);
    return ['1', '3'].flatMap((n) => differ(`spilled to disk on ${n} workers`, whole, loaded(a, [], { ROFL_JOBS: n, ROFL_MEMORY: '1M', ROFL_SPILL_MIN: '1', ROFL_SPILL_RESERVE: '0', ROFL_WATCH_MS: '1' }, [file])));
  },

  walls: (a) => {
    const out = [...cut(a, ['--budget', String(a.r.between(1, a.steps))]), ...cut(a, ['--budget', String(a.r.between(1, a.steps))], { ROFL_JOBS: '1' }), ...cut(a, ['--space', String(a.r.between(40, 400))])];
    if (a.ticks.length) return out;
    const rel = a.r.of(concluded(a)), q = literal(a, rel, open(a, rel)), n = String(a.r.between(1, a.steps));
    const s = a.place.json(['ask', q, '--json', '--budget', n, a.file]), here = new Set<string>(s.keys ?? []), all = answers(a, rel, open(a, rel));
    if (!s.ok) return out;
    if (minus(here, all).length) out.push(`ask ${q} --budget ${n} says what does not hold: ${first(minus(here, all))}`);
    if (minus(all, here).length && !s.partial) out.push(`ask ${q} --budget ${n} is short and says nothing: ${first(minus(all, here))}`);
    return out;
  },

  // the world kept and raised with nothing changed: what it holds, and why it holds it
  again: (a) => {
    if (a.ticks.length) return [];
    const here = [...a.whole].filter((l) => !UNKNOWN.test(l) && !l.includes('$')), q = here.length ? a.r.of(here).replace('[main]', '') : null;
    const twice = (verb: string[]) => [0, 1].map(() => a.place.rofl([...verb, a.file]).out);
    const rel = a.r.of(concluded(a));
    return [...(q ? [['why', q]] : []), ['ask', literal(a, rel, open(a, rel))]].flatMap((v) => { const [one, two] = twice(v); return one === two ? [] : [`${v.join(' ')} of a world raised as it was\n     first: ${one.slice(0, 500)}\n     again: ${two.slice(0, 500)}`]; });
  },

  // each question over the world kept for the one before, whole or its cone, with some arguments given
  asked: (a) => a.ticks.length ? [] : Array.from({ length: 6 }, () => {
    const rel = a.r.of([...a.w.relations.keys()]), q = question(a, rel), l = literal(a, rel, q);
    const s = a.place.json(['ask', l, '--json', a.file]), all = answers(a, rel, q);
    return s.ok || all.size ? differ(`ask ${l}`, all, new Set(s.keys ?? [])) : [];
  }).flat(),

  taken: (a) => a.ticks.length ? [] : a.r.some(a.w.facts, 2).flatMap((f) => {
    const less = without(a, f), s = a.place.json(['excise', base(f), '--json', a.file]);
    if (!s.ok) return [`excise ${f} is refused: ${JSON.stringify(s).slice(0, 200)}`];
    const [lost, came] = [s.removed, s.added].map((x: string[]) => known(rowsOf(x.join('\n'))));
    return [...differ(`--retract ${f}`, less, loaded(a, ['--retract', base(f)])),
      ...differ(`excise ${f}, what goes`, new Set(minus(known(a.whole), less)), lost), ...differ(`excise ${f}, what comes`, new Set(minus(known(less), a.whole)), came)];
  }),

  volume: (a) => a.ticks.length ? [] : a.r.some(concluded(a), 1).flatMap((rel) => {
    const q = literal(a, rel, open(a, rel)), all = answers(a, rel, open(a, rel)), s = a.place.rofl(['ask', q, '--out', 'v.rofl', a.file]);
    if (!all.size) return [];
    if (s.code === 4 && s.err.includes('holds no rows as they stand')) return []; // (answered on demand: no rows to write, and it says so)
    if (s.code !== 0 && s.code !== 5) return [`ask ${q} --out exits ${s.code}: ${s.err.slice(-200)}`];
    return differ(`${q} written as a volume and read back`, all, new Set(a.place.json(['ask', q, '--json', 'v.rofl']).keys ?? []));
  }),

  // stopped by a wall, or killed as a layer of it is written, and taken up again till it is whole
  stopped: (a) => {
    if (a.ticks.length) return [];
    for (let i = 1; i <= 3; i++) a.place.rofl(['load', '--kept', 'K', '--budget', String(a.r.between(1, a.steps)), a.file], { ROFL_JOBS: a.r.of(['1', '4']) });
    a.place.rofl(['load', '--kept', 'K', a.file]);
    const at = String(a.r.between(2, 14)), up = ['load', '--kept', 'L', a.file];
    a.place.rofl(up, { MESH_CHECKPOINT_AT: at, MESH_CHECKPOINT_STOP: '1' });
    const again = differ(`taken up at layer ${at}`, a.whole, rowsOf(a.place.rofl(['load', '--state', '--kept', 'L', a.file]).out));
    return again.concat(concluded(a).flatMap((rel) => {
      const s = a.place.json(['ask', literal(a, rel, open(a, rel)), '--json', '--kept', 'K']);
      return differ(`${rel} of a world stopped and taken up`, answers(a, rel, open(a, rel)), new Set(s.keys ?? []));
    }));
  },

  // its files edited on disk between the questions: what is kept takes the edit, beside a run that kept nothing
  edited: (a) => {
    if (a.ticks.length) return [];
    let rules = a.w.rules.slice(), facts = a.w.facts.slice();
    const gone: string[] = [], log: string[] = [], files = ['r.rofl', 'f.rofl'];
    const put = () => { a.place.write('r.rofl', a.w.heads, rules); a.place.write('f.rofl', facts); };
    put();
    a.place.rofl(['ask', literal(a, 'e', open(a, 'e')), ...files]);
    for (let step = 0; step < 4; step++) {
      const x = a.r.next(), pool = x < 0.25 ? facts : rules, went = a.r.below(pool.length);
      if (x < 0.4 && pool.length > 1) { log.push(`- ${pool[went]}`); gone.push(...pool.splice(went, 1)); }
      else {
        const s = x < 0.6 && gone.length ? gone.splice(a.r.below(gone.length), 1)[0] : x < 0.85 ? a.w.more.fact() : a.w.more.rule();
        log.push(`+ ${s}`);
        if (s.includes(':-')) rules = [...rules, s]; else facts = [...new Set([...facts, s])];
      }
      put();
      if (a.place.rofl(['load', ...files]).code !== 0) { rules = rules.filter((r) => `+ ${r}` !== log.at(-1)); put(); continue; }
      const verb = a.r.of(VERBS), rel = a.r.of(verb === 'excise' ? facts.map(nameOf) : concluded(a));
      const q = verb === 'excise' ? base(a.r.of(facts)) : literal(a, rel, question(a, rel, verb === 'why'));
      const [kept, fresh] = ([{}, { XDG_CACHE_HOME: path.join(a.place.dir, `fresh${step}`) }] as Env[]).map((env) => a.place.rofl([verb, q, ...files], env));
      a.place.rofl(['down'], { XDG_CACHE_HOME: path.join(a.place.dir, `fresh${step}`) });
      if (kept.code !== fresh.code || kept.out !== fresh.out) return [`${verb} ${q} after ${log.join(' ')}\n     kept ${kept.code}: ${kept.out.slice(0, 500)}\n     anew ${fresh.code}: ${fresh.out.slice(0, 500)}`];
    }
    return [];
  },

  // a part of it served, the rest told a statement at a time, some of them out and in again
  served: async (a) => {
    if (a.ticks.length) return [];
    const moved = a.r.shuffled(a.said), at = a.r.below(moved.length + 1), log: string[] = [];
    const s = new Served(a.place, a.place.write('part.rofl', a.w.heads, moved.slice(0, at)));
    try {
      for (const x of moved.slice(at)) {
        await s.says('load', { rofl: x + '\n' });
        log.push(x);
        if (a.r.chance(0.3)) await s.says('evaluate');
        if (!x.includes(':-') && a.r.chance(0.3)) { await s.says('retract', { query: base(x) }); await s.says('assert', { rofl: x + '\n' }); log.push('(out and in)'); }
        if (x.includes(':-') && a.r.chance(0.3)) { await s.says('edit', { out: [x] }); await s.says('edit', { out: [], rofl: x + '\n' }); log.push('(out and in)'); }
      }
      const out = differ(`served from ${at} statements, then ${log.join(' ')}`, a.whole, await s.state());
      const rule = a.r.of(a.w.rules);
      await s.says('edit', { out: [rule] });
      out.push(...differ(`served, ${rule} taken out`, without(a, rule), await s.state()));
      await s.says('edit', { out: [], rofl: rule + '\n' });
      out.push(...differ(`served, ${rule} given back`, a.whole, await s.state()));
      // the verbs there, beside the command line's
      for (let i = 0; i < 3; i++) {
        const verb = a.r.of(['why', 'whynot'] as const), rel = a.r.of(concluded(a)), q = literal(a, rel, question(a, rel, verb === 'why'));
        const here = await s.told(verb, { query: q }), there = a.place.rofl([verb, q, a.file]);
        const [x, y] = [here.text ?? here.error ?? '', there.out.trim() || there.err.trim()].map((t: string) => t.trim());
        if (x !== y) out.push(`${verb} ${q} in serve\n     ${x.slice(0, 500)}\n     on the command line\n     ${y.slice(0, 500)}`);
      }
      // a fact excised beside a fork it is retracted from, and the world kept and opened beside itself
      const f = a.r.of(a.w.facts), cutOut = await s.says('excise', { query: base(f) }), fork = (await s.says('fork')).session;
      await s.says('retract', { session: fork, query: base(f) });
      const less = await s.state(fork);
      out.push(...differ(`excise ${f} in serve, what goes`, new Set(minus(known(a.whole), less)), known(rowsOf(cutOut.removed.join('\n')))));
      out.push(...await reopened(s, a, a.whole, 1));
      return out;
    } finally { s.end(); }
  },

  ticks: async (a) => {
    if (!a.ticks.length) return [];
    const s = new Served(a.place, a.file), out: string[] = [];
    try {
      for (let t = 1; t <= a.w.ticks && !out.length; t++) {
        await s.says('tick');
        const here = await s.state(), there = rowsOf(a.place.rofl(['load', '--ticks', String(t), a.file]).out);
        out.push(...differ(`tick ${t} in serve`, there, here), ...await reopened(s, a, here, t));
      }
      return out;
    } finally { s.end(); }
  },

  processes: async (a) => {
    const out = differ('by two processes', a.whole, rowsOf(await together(a, ['load', ...a.ticks, a.file])));
    if (a.ticks.length) return out;
    const rel = a.r.of(concluded(a)), q = question(a, rel), l = literal(a, rel, q), s = JSON.parse(await together(a, ['ask', l, '--json', a.file]));
    return [...out, ...differ(`ask ${l} of two processes`, answers(a, rel, q), new Set(s.keys ?? []))];
  },
};

async function reopened(s: Served, a: Asked, whole: Rows, n: number): Promise<string[]> {
  const out: string[] = [];
  for (const [volume, as] of [[false, 'keptPath'], [true, 'volumePath']] as const) {
    const at = path.join(a.place.dir, `kept${n}${volume}`);
    await s.says('keep', { path: at, volume });
    out.push(...differ(`kept and opened as ${volume ? 'a volume' : 'a world'}`, whole, await s.state((await s.says('open', { [as]: at })).session)));
  }
  return out;
}

/** A port free with the one after it, below those the system gives to connections, and no other part's. */
let ports = 0;
async function port(): Promise<number> {
  const free = (p: number) => new Promise<boolean>((yes) => { const l = net.createServer().on('error', () => yes(false)).listen(p, '127.0.0.1', () => l.close(() => yes(true))); });
  for (;;) {
    const p = 20_000 + (process.env.DOORS_PART ? Number(process.env.DOORS_PART.split(' ')[0]) % 12 : 0) * 1_000 + (ports = (ports + 2) % 1_000);
    if (await free(p) && await free(p + 1)) return p;
  }
}
/** One verb run by two processes that evaluate the world together: what the first says, which is all of it. */
async function together(a: Asked, verb: string[]): Promise<string> {
  const at = `tcp://${[await port(), await port()].map((p) => `127.0.0.1:${p}`).join(',')}`;
  const said = await Promise.all([0, 1].map((i) => new Promise<string>((yes, no) => {
    const p = spawn(BIN, verb, { cwd: a.place.dir, env: a.place.env({ ROFL_NODE: `${i}/2`, ROFL_STORE: at, ROFL_JOBS: '2' }), stdio: ['ignore', 'pipe', 'pipe'], detached: true });
    let out = '', err = '';
    p.stdout.on('data', (d) => (out += d)); p.stderr.on('data', (d) => (err += d));
    const clock = setTimeout(() => { process.kill(-p.pid!, 'SIGKILL'); no(new Error(`process ${i} of 2 does not end`)); }, ENDS_MS);
    p.on('close', (c) => { clearTimeout(clock); [0, 4, 5].includes(c!) ? yes(out) : no(new Error(`${verb.join(' ')}: process ${i} of 2 exits ${c}: ${err.slice(-300)}`)); });
  })));
  return said[0];
}

/** Its rules one by one, so that a rule the engine refuses is left out and the rest are asked. */
function brought(w: Made, place: Place): Made {
  const loads = (rules: string[]) => { const s = place.rofl(['load', place.write('w.rofl', w.heads, rules, w.facts)]); return s.code === 0; };
  if (loads(w.rules)) return w;
  const rules = w.rules.reduce<string[]>((ok, x) => (loads([...ok, x]) ? [...ok, x] : ok), []);
  return { ...w, rules };
}

async function ask(seed: number, doors: string[]): Promise<{ reds: Map<string, string[]>; rows: number; feature: string }> {
  const place = new Place(String(seed)), whole = made(seed), reds = new Map<string, string[]>();
  own = new Set([...whole.relations.keys()]);
  const w = brought(whole, place), said = [...w.rules, ...w.facts];
  let rows = 0;
  if (w.rules.length) {
    const ticks = w.ticks ? ['--ticks', String(w.ticks)] : [], file = place.write('w.rofl', w.heads, said), s = place.rofl(['load', ...ticks, file]);
    const a: Asked = { w, r: new Random(seed ^ 0x5bd1), place, file, said, whole: rowsOf(s.out), steps: Number(/cost: (\d+) steps/.exec(s.err)?.[1] ?? 50), ticks };
    rows = a.whole.size;
    for (const d of doors) {
      a.r = new Random(seed * 31 + Object.keys(DOORS).indexOf(d));
      const out = await Promise.resolve().then(() => DOORS[d](a)).catch((e: Error) => [e.message]);
      if (out.length) reds.set(d, out);
    }
  }
  if (!args.includes('--show')) place.end();
  return { reds, rows, feature: w.feature };
}

/** The worlds of the tree by `rofl load` on one worker and on four; one that takes too long to is named and not compared. */
async function tree(jobs: number): Promise<{ n: number; reds: string[]; slow: string[] }> {
  const seen = new Set<string>(), reds: string[] = [], slow: string[] = [];
  const all = [...worlds(), ...declared()].filter((w) => !seen.has(w.name) && seen.add(w.name) && w.oneEngine !== 'ts' && !belowArgs(w.files).length), n = all.length;
  const run = (a: string[], n: number) => new Promise<string>((yes) => {
    const p = spawn(BIN, ['load', ...a], { cwd: ROOT, env: { ...process.env, ROFL_JOBS: String(n) }, stdio: ['ignore', 'pipe', 'pipe'] });
    let out = '', err = '';
    p.stdout.setEncoding('utf8').on('data', (d) => (out += d)); p.stderr.on('data', (d) => (err += d));
    const clock = setTimeout(() => p.kill('SIGKILL'), TREE_MS);
    p.on('close', (c) => { clearTimeout(clock); yes(c === null ? '' : c === 0 || c === 5 ? out : `exits ${c}: ${err.trim().split('\n').at(-1)}`); });
  });
  const one = async (w: World) => {
    const opts = [...(w.ticks ? ['--ticks', String(w.ticks)] : []), ...(w.budget ? ['--budget', String(w.budget)] : []), ...(w.space ? ['--space', String(w.space)] : []), ...(w.strata ? ['--strata'] : []), ...(w.explain ? ['--explain'] : []),
      ...(w.retain !== undefined ? ['--retain', String(w.retain)] : []), ...(w.retract ?? []).flatMap((f) => ['--retract', f]), ...placed(w).files.filter((f) => !expectedRefusal(f))];
    const [whole, here] = [await run(opts, 1), await run(opts, 4)];
    if (!whole || !here) return void slow.push(w.name);
    // (a wall falls where the workers have come to: what is held by then differs, that it fell does not)
    if (whole.includes('_exhausted') && here.includes('_exhausted') || here === whole) return;
    reds.push(...differ(w.name, ...[whole, here].map((x) => new Set(x.split('\n'))) as [Rows, Rows]));
  };
  await Promise.all(Array.from({ length: jobs }, async () => { for (let w = all.pop(); w; w = all.pop()) await one(w); }));
  return { n, reds, slow };
}

const doors = every('--door').length ? every('--door') : Object.keys(DOORS);
for (const d of doors) if (!DOORS[d]) { console.error(`no door ${d}: ${Object.keys(DOORS).join(', ')}`); process.exit(2); }

if (process.env.DOORS_PART) {
  // one part of the worlds, a line of JSON each
  const [from, to, step] = process.env.DOORS_PART.split(' ').map(Number);
  for (let seed = from; seed < to; seed += step) {
    const { reds, rows, feature } = await ask(seed, doors).catch((e: Error) => ({ reds: new Map([['harness', [e.message]]]), rows: 0, feature: '' }));
    console.log(JSON.stringify({ seed, rows, feature, reds: [...reds] }));
  }
  process.exit(0);
}
if (args.includes('--show')) {
  const seed = Number(opt('--show', '0')), { reds } = await ask(seed, doors);
  console.log(fs.readFileSync(path.join(SCRATCH, String(seed), 'w.rofl'), 'utf8'), ...[...reds].map(([d, xs]) => `\n${d}: ${xs.join('\n   ')}`), `\nin ${SCRATCH}/${seed}`);
  process.exit(reds.size ? 1 : 0);
}

const once = args.includes('--first');
const jobs = Number(process.env.ROFL_JOBS) || Math.max(1, os.availableParallelism());
if (args.includes('--tree')) {
  const t0 = Date.now(), { n, reds, slow } = await tree(jobs);
  for (const r of reds) console.log(`FAIL ${r.slice(0, 1500)}`);
  console.log(`${n} worlds of the tree on one worker and on four: ${reds.length ? `${reds.length} red` : 'one answer'}${slow.length ? `, not compared, over ${TREE_MS / 1000} s: ${slow.join(', ')}` : ''}, ${((Date.now() - t0) / 1000).toFixed(0)} s`);
  process.exit(reds.length ? 1 : 0);
}
const from = Number(opt('--from', '0')), n = Number(opt('--worlds', '160')), t0 = Date.now();
const reds = new Map<string, number>(), parts: ChildProcess[] = [];
let rows = 0, empty = 0;
await Promise.all(Array.from({ length: jobs }, (_, i) => new Promise<void>((done) => {
  const p = spawn(process.execPath, ['--experimental-strip-types', '--no-warnings', ...process.argv.slice(1)], { env: { ...process.env, DOORS_PART: `${from + i} ${from + n} ${jobs}`, DOORS_RUN: String(process.pid) }, stdio: ['ignore', 'pipe', 'inherit'] });
  parts.push(p);
  readline.createInterface({ input: p.stdout! }).on('line', (l) => {
    const x = JSON.parse(l) as { seed: number; rows: number; feature: string; reds: [string, string[]][] };
    rows += x.rows; if (!x.rows) empty++;
    if (once && x.reds.length) setTimeout(() => { for (const c of parts) c.kill(); });
    for (const [d, xs] of x.reds) { reds.set(d, (reds.get(d) ?? 0) + 1); console.log(`FAIL ${x.seed} (${x.feature}) ${d}: ${xs.slice(0, 2).join('\n   ').slice(0, 1500)}`); }
  });
  p.on('close', () => done());
})));
// (parts stopped at the first red leave their worlds raised)
if (once && fs.existsSync(SCRATCH)) for (const d of fs.readdirSync(SCRATCH)) spawnSync(BIN, ['down'], { env: { ...process.env, XDG_CACHE_HOME: path.join(SCRATCH, d, 'cache') } });
gone(SCRATCH);
console.log(`${n} worlds of ${rows} rows by ${doors.length} doors (${empty} empty), ${[...reds].map(([d, k]) => `${k} red at ${d}`).join(', ') || 'one answer'}, ${((Date.now() - t0) / 1000).toFixed(0)} s`);
process.exit(reds.size ? 1 : 0);
