// The model over the code, and the cells over it, evaluated by the Rust engine (playground/engine.ts), the default wherever its binary is. The world stays in the engine:
// a query, why and whynot of it are the engine's own answers (`answered`), and the host reads what else it renders, a relation's rows, a fact, its firings, a cell,
// each when first asked, so a world of millions of facts never crosses the pipe whole.
import { Rofl, type Ask, type QueryResult, type QueryRow, type WhynotOpts } from '../src/api.ts';
import type { WhynotFile } from '../src/aggeval.ts';
import { rustBin, serve } from './rofl-serve.ts';
import { asksOf, chunksOf, typescript, type Engine, type EngineName, type Holding, type Stop, type Walls } from './engine.ts';
import type { CellRec, FactRec, PremRef, Store, Witness } from '../src/store.ts';
import { canonTerm, termFromJson } from '../src/unify.ts';

/** The engine a name asks for; the Rust one only where its binary is, so `rust`, the default, is the TypeScript engine on a machine without it. */
let saidNoBinary = false;
export function engineOf(name: EngineName = 'rust'): Engine {
  const bin = name === 'rust' ? rustBin() : undefined;
  if (name === 'rust' && !bin && !saidNoBinary) {
    saidNoBinary = true;
    process.stderr.write('rofl: no Rust engine found (bin/, the platform package, rust/target); running on the TypeScript engine, whose timings decide nothing\n');
  }
  return bin ? new RustEngine(bin) : typescript;
}

/** The model is loaded once and kept; each text of the code evaluates in a fork of it, kept until the next. */
export class RustEngine implements Engine {
  readonly name = 'rust';
  private call: (req: Record<string, unknown>) => Record<string, any>;
  private core?: { model: string; session: number };
  private worlds: { base?: number; cells?: number } = {};
  private forks: number[] = [];
  private sessions = new WeakMap<Rofl, number>();

  constructor(bin: string) { this.call = serve(bin); }

  evaluated(_core: Rofl, model: string, code: readonly string[], walls: Walls): Rofl {
    return this.run('base', model, code, [], walls).world;
  }

  /** The cells' texts loaded beside the code in their own world, the kept base left alone; a text the engine refuses is said in `errors` at its place and left out. */
  withCells(_core: Rofl, model: string, code: readonly string[], texts: string[], walls: Walls): { world: Rofl; errors: string[][]; how?: 'evaluated' | 'edited' | 'kept' } {
    return this.run('cells', model, code, texts, walls);
  }

  excised(world: Rofl, lits: string[], walls: Walls): { world: Rofl; errors: string[] } {
    const from = this.sessions.get(world);
    if (from === undefined) return typescript.excised(world, lits, walls);
    const session = this.call({ op: 'fork', session: from }).session;
    this.forks.push(session);
    const errors = lits.flatMap((query) => { try { this.limited({ op: 'retract', session, query }, walls.stop); return []; } catch (e) { return [(e as Error).message.replace(/^the Rust engine refused retract: /, '')]; } });
    const ev = this.limited({ op: 'evaluate', session }, walls.stop);
    return { world: this.world(session, walls, ev), errors };
  }

  asked(world: Rofl, rels: string[], walls: Walls): Rofl {
    const session = this.sessions.get(world);
    if (session === undefined) return typescript.asked(world, rels, walls);
    this.limited({ op: 'assert', session, rofl: asksOf(rels) }, walls.stop);
    const ev = this.limited({ op: 'evaluate', session }, walls.stop);
    return this.world(session, walls, ev);
  }

  edited(world: Rofl, was: string, now: string, walls: Walls): Rofl | undefined {
    const session = this.sessions.get(world);
    if (session === undefined) return undefined;
    // refused whole, the world untouched: a text that does not read
    // (the edit leaves the world evaluated, by delta or whole: no evaluation after it)
    let ev: Record<string, any>;
    try { ev = this.limited({ op: 'edit', session, was, rofl: now }, walls.stop); } catch { return undefined; }
    return this.world(session, walls, ev);
  }

  /** A fresh fork of `from` in `slot`, the world the slot held and the excised ones closed. */
  private slot(slot: 'base' | 'cells', from: number, name?: string): number {
    if (this.worlds[slot]) this.call({ op: 'close', session: this.worlds[slot] });
    for (const f of this.forks.splice(0)) this.call({ op: 'close', session: f });
    return this.worlds[slot] = this.call({ op: 'fork', session: from, ...(name && { name }) }).session;
  }

  /** The texts loaded together, each alone only when that is refused, to say which; then evaluated. */
  private cells(session: number, texts: string[], walls: Walls): { world: Rofl; errors: string[][]; how: 'evaluated' | 'edited' | 'kept' } {
    const errors: string[][] = texts.map(() => []), all = texts.filter((x) => x.trim()).join('\n');
    const load = (rofl: string) => { try { this.limited({ op: 'load', session, rofl }, walls.stop); return undefined; } catch (e) { return (e as Error).message.replace(/^the Rust engine refused load: /, '').split('\n'); } };
    if (all.trim() && load(all)) texts.forEach((x, i) => { if (x.trim()) errors[i] = load(x) ?? []; });
    const ev = this.limited({ op: 'evaluate', session }, walls.stop);
    return { world: this.world(session, walls, ev), errors, how: ev.by === 'kept' ? 'kept' : ev.by === 'delta' ? 'edited' : 'evaluated' };
  }

  /** A request under what the run has left of its clock and heap; a stop by either is said to the run. */
  private limited(req: Record<string, unknown>, stop?: Stop) {
    const limit = stop?.left?.(), r = this.call(limit ? { ...req, limit } : req);
    if (r.stopped) stop?.said?.(r.stopped);
    return r;
  }

  /** The world a session holds, as its evaluation `ev` left it: partial or whole, and what it spent, counted by the engine. */
  private world(session: number, walls: Walls, ev: Record<string, any>): Rofl {
    const ask = (req: Record<string, unknown>) => this.call({ ...req, session });
    const world = answered(new Rofl({ space: walls.space, reuse: false }), ask), spent = { steps: ev.steps ?? 0, peakRows: ev.peakRows ?? 0 };
    world.store = rustStore(ask, !!ev.partial);
    world.spent = () => spent;
    this.sessions.set(world, session);
    return world;
  }

  close(): void {
    for (const s of [this.worlds.base, this.worlds.cells, ...this.forks.splice(0), this.core?.session]) if (s) this.call({ op: 'close', session: s });
    this.worlds = {};
    this.core = undefined;
  }

  loaded(model: string, walls: Walls): boolean {
    if (this.core?.model === model) return true;
    if (this.core) this.call({ op: 'close', session: this.core.session });
    this.core = undefined;
    const s = this.call({ op: 'fresh', budget: walls.budget, space: walls.space }).session;
    try { this.call({ op: 'load', session: s, rofl: model }); } catch { this.call({ op: 'close', session: s }); return false; }
    this.core = { model, session: s };
    return true;
  }

  private run(slot: 'base' | 'cells', model: string, code: readonly string[], texts: string[], walls: Walls): { world: Rofl; errors: string[][]; how: 'evaluated' | 'edited' | 'kept' } {
    if (!this.loaded(model, walls)) throw new Error('the Rust engine refused the model');
    const session = this.slot(slot, this.core!.session, walls.name && `${walls.name}#${slot}`);
    try { for (const rofl of chunksOf(code)) this.limited({ op: 'assert', session, rofl }, walls.stop); } catch (e) { throw new Error(`the code's facts were refused, so nothing was asked: ${(e as Error).message}`); }
    return this.cells(session, texts, walls);
  }
}

/** A literal as the engine reads a question: what `unpopulatable` judges is the relation, its book and its arity. */
const textOf = (q: Ask): string => typeof q === 'string' ? q
  : `${q.rel}${q.perspExplicit ? `[${q.persp.k === 'v' ? q.persp.name : canonTerm(q.persp)}]` : ''}(${q.args.map(() => '_').join(', ')})`;
const refused = (e: unknown) => (e as Error).message.replace(/^the Rust engine refused \w+: /, '');

/** A world the engine holds, asked as the engine answers: a query, why and whynot are its own (rofl serve ask, why, whynot, held to src/api.ts by
 *  scripts/whycheck.ts), so no TypeScript evaluator is built over the world and the model's reflection never crosses the pipe. */
function answered(world: Rofl, ask: (req: Record<string, unknown>) => Record<string, any>): Rofl {
  const query = (text: Ask): QueryResult => {
    let a: Record<string, any>;
    try { a = ask({ op: 'ask', query: textOf(text) }); } catch (e) { return { rows: [], partial: false, error: refused(e) }; }
    const vars: string[] = a.vars, named = vars.map((_, i) => i).sort((x, y) => (vars[x] < vars[y] ? -1 : vars[x] > vars[y] ? 1 : 0)), rows = new Map<string, QueryRow>();
    for (const r of a.rows as string[][]) {
      const bindings = Object.fromEntries(named.map((i) => [vars[i], r[i]])), text = vars.length ? named.map((i) => `${vars[i]} = ${r[i]}`).join(', ') : 'true';
      if (!rows.has(text)) rows.set(text, { text, bindings });
    }
    return { rows: [...rows.keys()].sort().map((k) => rows.get(k)!), partial: !!a.partial, unpopulatable: !!a.unpopulatable };
  };
  return Object.assign(world, {
    query,
    holds: (text: Ask) => query(text).rows.length > 0,
    // (asked by itself: the rows of a world cut short are millions, and none of them is the answer)
    unpopulatable: (text: Ask) => { try { return !!ask({ op: 'unpopulatable', query: textOf(text) }).unpopulatable; } catch { return false; } },
    why: (text: Ask, opts: { all?: boolean } = {}) => { try { return { ok: true, text: ask({ op: 'why', query: textOf(text), all: !!opts.all }).text as string }; } catch (e) { return { ok: false, text: refused(e) }; } },
    whynot: (text: Ask, opts: WhynotOpts = {}) => {
      // a refusal is no demonstration: a line that does not parse is an error of its cell, not an answer
      try { const r = ask({ op: 'whynot', query: textOf(text), depth: opts.depth, nodes: opts.nodes, all: !!opts.all }); return { holds: !!r.holds, text: r.text as string }; } catch (e) { throw new Error(refused(e)); }
    },
    whynotFiles: (text: Ask, files: [string, string][], opts: WhynotOpts = {}): WhynotFile[] =>
      ask({ op: 'whynot', query: textOf(text), files, depth: opts.depth, nodes: opts.nodes, all: !!opts.all }).files,
  });
}

type Fact = FactRec & { key: string };
/** A premise as the reference spells it: a row the Rust engine keeps virtual is a fact there (canonicalState's `fact:`). */
const premOf = (p: any): PremRef => p.t === 'vrow' ? { t: 'fact', key: p.key } : p;
const factOf = (j: any): Fact => ({ key: j.key, rel: j.rel, persp: j.persp, args: j.args.map(termFromJson), scope: j.scope, base: j.base, frozen: j.frozen, ...(j.lemma !== undefined && { lemma: j.lemma }) });

/** The reads a run makes of an evaluated world, answered by the Rust engine and kept: the surface why, whynot and a query read (playground/host.ts proofs). */
function rustStore(ask: (req: Record<string, unknown>) => Record<string, any>, partial: boolean): Store {
  const rows = new Map<string, Fact[]>(), facts = new Map<string, Fact | null>(), firings = new Map<string, Witness[]>(), cells = new Map<string, CellRec | undefined>();
  const relOf = (rel: string, persp?: string) => {
    const k = `${rel}[${persp ?? ''}`;
    if (!rows.has(k)) rows.set(k, ask({ op: 'rows', rel, ...(persp !== undefined && { persp }) }).facts.map(factOf));
    return rows.get(k)!;
  };
  const get = (key: string) => {
    if (!facts.has(key)) { const f = ask({ op: 'fact', key }).fact; facts.set(key, f ? factOf(f) : null); }
    return facts.get(key) ?? undefined;
  };
  const ranked = (key: string) => {
    if (!firings.has(key)) firings.set(key, ask({ op: 'firings', key }).firings.map((w: any) => ({ ruleId: w.ruleId, tick: w.tick, prems: w.prems.map(premOf) })));
    return firings.get(key)!;
  };
  const cell = (key: string) => {
    if (!cells.has(key)) {
      const c = ask({ op: 'cell', key }).cell;
      cells.set(key, c ? { key: c.key, rule: c.rule, at: c.at, tick: c.tick, keyTerms: c.keyTerms.map(termFromJson), op: c.op, height: c.height, desc: c.desc,
        value: typeof c.hole === 'string' ? { k: 'hole', reason: c.hole } : c.value != null ? { k: 'value', t: termFromJson(c.value) } : { k: 'empty' },
        members: c.members.map((m: any) => ({ proj: m.proj.map(termFromJson), value: termFromJson(m.value), height: m.height, prems: m.prems.map(premOf), others: (m.others ?? []).map((o: any[]) => o.map(premOf)) })),
        seals: c.sealed } : undefined);
    }
    return cells.get(key);
  };
  const store = {
    tick: 0, dirty: false, partialEval: partial, keepDead: true, ghosts: new Map(), dead: new Map(), firings: new Map(),
    cells: Object.assign(new Map(), { get: cell, has: (key: string) => !!cell(key) }),
    cellOf: cell,
    has: (key: string) => !!get(key),
    get, recAny: get,
    firingList: ranked, witnessesOf: ranked, firingsRanked: ranked,
    witnessOf: (key: string) => ranked(key)[0],
    supportCount: (key: string) => ranked(key).length,
    relAll: (rel: string) => relOf(rel),
    relPersp: (rel: string, persp: string) => relOf(rel, persp),
    relCount: (rel: string) => relOf(rel).length,
    indexed: () => true,
    argMatches: (rel: string, persp: string | null, _arity: number, pos: number[], vals: string[]) =>
      ask({ op: 'rows', rel, ...(persp !== null && { persp }), at: Object.fromEntries(pos.map((p, k) => [p, vals[k]])) }).facts.map(factOf),
    perspectivesOf: (rel: string) => ask({ op: 'books', rel }).books.sort(),
    holding: ((term, limit) => ask({ op: 'holding', ...term, limit }).facts.map(factOf)) satisfies Holding,
  };
  return store as unknown as Store;
}
