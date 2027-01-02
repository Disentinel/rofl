// scripts/whycheck.ts — `why`, `whynot` and `excise` from the Rust engine
// against the reference, byte for byte, over every world `npm test` loads.
//
//   npm run whycheck [-- name ...] [-- --shard I/N]
//
// The questions are taken from the world itself: its deepest derivation
// (the longest reference `why` among its derived facts), a few derived facts
// spread over the store, each asked `why` and `whynot` (and `why all` where
// the program has aggregates), the same fact with its last argument changed
// (a `why` refused, a `whynot` that fails), an undefined atom and a fact
// resting on one where the world is three-valued, the target of a shrug row,
// one failing `whynot` under small and out-of-range bounds, and one base fact
// excised. Each is put to `rofl serve` through runtime/port.ts AND to
// `rofl load --why/--why-all/--whynot/--excise`, and both must print what
// src/api.ts prints, and refuse what it refuses.
//
// A REFUSAL IS COMPARED TOO. Every question the reference refuses is asked,
// and the Rust engine must refuse it — over the protocol as an error, from
// rofl load as exit code 4 — with the reference's text. ONE CLASS IS COMPARED
// BY KIND AND NOT BY TEXT: a question the reference's parser rejects
// (`line N: ...`). Two parsers word a syntax error differently, and the
// goldens hold a refused FILE to the same contract (scripts/goldens.ts): that
// it is refused is the part both must agree on. A malformed set is asked of
// the first world for exactly that, and rofl load is asked each such question
// in a run of its own, which must exit 4. A whynot's `holds` is compared over
// the protocol.
//
// TWO WORLDS ARE WHYCHECK'S OWN (scripts/whycheck-worlds/): a demand that
// unfolds without end, met by `whynot` and not by the evaluation, through
// each of the reference's explainers — no corpus world reaches that wall.
// A few corpus worlds are asked named questions besides (ASKED).
//
// THE WORLDS ARE ONE QUEUE over ROFL_JOBS processes (default: the cores, at
// most 8), each with its own rofl serve, the dearest first; one not answered
// in WORLD_LIMIT_S is a red of its own and the run goes on. `--shard I/N`
// asks the I-th of N parts. A world refused for the memory of the machine is
// asked once more, alone.
//
// WHAT STILL DIFFERS IS OWED BY NAME: `whycheck_owes(World, Count, Why)` in
// facts/checks.rofl. A world with more differences than written is red, and
// so is one with fewer: the number comes down with the fix.

import { Rofl } from '../src/api.ts';
import { storeHasAggregates } from '../src/aggeval.ts';
import { canonTerm } from '../src/unify.ts';
import { RoflPort, type Walls } from '../runtime/port.ts';
import { worlds, placed, togetherWorld, expectedRefusal, treeSealed, treeDeclared, filesText, closureVerdict, storedIsCut, WALL_HOLE, whycheckOwes, parse as goldens, type World } from './goldens.ts';
import { belowFiles } from './agg_select.ts';
import { dagProblem } from './why_dag.ts';
import { Places } from '../src/places.ts';
import { derivationHeights, type DerivationSource } from '../src/store.ts';
import { unreadOf } from './sentences.ts';
import * as fs from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import { fork, spawnSync } from 'node:child_process';

const ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname), '..');
const BOOT = path.join(ROOT, 'boot.rofl');
const LOAD = path.join(ROOT, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');

type Op = 'why' | 'whyall' | 'whynot' | 'whynotall' | 'excise' | 'ask';
type Q = { op: Op; query: string; depth?: number; nodes?: number };
/** An answer: refused or not, its text, and for a whynot whether the
 *  literal holds (the protocol's `holds`; rofl load prints text alone). */
type A = { ok: boolean; text: string; holds?: boolean; files?: string; repl?: string; cut?: boolean };
/** THE FILES OF A WHYNOT BY FILE, for every world: an atom's file is its first letter, so each world's candidates part as a corpus's
 *  nodes part by file (src/aggeval.ts `whynotFiles`). */
const LETTERS: [string, string][] = [...'abcdefghijklmnopqrstuvwxyz'].map((c) => [c, c]);
const byFileText = (rows: { file: string; found: number; stops: string[]; text: string }[]): string =>
  rows.map((r) => `${r.file} ${r.found}\n${r.stops.join('\n')}\n${r.text}`).join('\n\n');

/** The world as `npm test` builds it in the reference: a refused file is
 *  left out, and the world is the rest — the golden already pins that both
 *  engines refuse it. */
function reference(w0: World): { r: Rofl; w: World } {
  const w = placed(w0);
  if (w.together) {
    const keep = w.files.filter((f) => !expectedRefusal(f) && unreadOf(f).length === 0);
    const { r, failed } = togetherWorld(w, keep);
    if (failed !== null) throw new Error(`${w.name} does not evaluate: ${failed}`);
    return { r, w: { ...w, files: keep } };
  }
  const r = new Rofl(w.strata ? { evaluator: 'strata' } : {});
  const opt = w.budget ? { budget: w.budget } : undefined;
  // as scripts/goldens.ts loads it: under the stock evaluator only a fixture is judged alone, any other file waits for its table
  const later = w.strata ? { ...opt, defer: true } : opt;
  r.load(fs.readFileSync(BOOT, 'utf8'), later);
  const files = w.files.filter((f) => unreadOf(f).length === 0 && r.load(fs.readFileSync(f, 'utf8'), expectedRefusal(f) ? opt : later).ok);
  if (w.ticks) for (let i = 0; i < w.ticks; i++) r.tickAdvance();
  else r.evaluate(w.budget);
  return { r, w: { ...w, files } };
}

const askable = (k: string): boolean => !k.includes('$') && !k.includes('?');

/** Inputs the reference's parser refuses, a question no engine may answer
 *  about a different fact (an integer past the range, a character outside
 *  the alphabet), and the refusals that are not the parser's. */
const MALFORMED = ['path(a,', 'not path(a,d)', '1 < 2', 'path', 'path[](a,d)', 'p(1.5)', 'path(a,d)@prev', '',
  'path(a,d)..', 'p(9999999999999999999999)', 'p(18446744073709551616)', 'pä(ü)', 'p(a). q(b).', 'p(a) :- q(a).'];
const NONGROUND = ['edge(X,c)', 'seen[P](a)', 'path(_,_)', 'hole(X)'];

/** Worlds no corpus world stands in for, kept in scripts/whycheck-worlds/ and
 *  asked these questions besides the usual ones: a demand that unfolds
 *  without end, so a `whynot` meets the budget wall while demonstrating —
 *  through each of the reference's two explainers. */
const OWN_DIR = path.join(ROOT, 'scripts/whycheck-worlds');
const OWN: { w: World; qs: Q[]; excise: boolean }[] = [['demand-wall', true], ['demand-wall-agg', false]].map(([stem, excise]) => ({
  // (the engine unfolds the demand to the budget each time it is evaluated or asked)
  w: { name: `whycheck_${(stem as string).replace(/-/g, '_')}`, budget: 20_000, files: [path.join(OWN_DIR, `${stem}.rofl`)] },
  qs: [{ op: 'whynot', query: 'r(a)' }, { op: 'whynot', query: 'r(b)', depth: 2, nodes: 4 }, { op: 'why', query: 'r(a)' },
    { op: 'whynot', query: 's(a)' }, ...(excise ? [{ op: 'excise', query: 'q(a)' } as Q] : [])],
  // the file says why the aggregate one is asked no excise
  excise: excise as boolean,
}));
const own = new Map(OWN.map((o) => [o.w.name, o]));

/** Questions a corpus world is asked besides the usual ones: a call answered on demand whose unfolding reads what a
 *  hole left unknown, which a question once read as absence (f_an_answer_unfolded_at_a_call_read_a_hole_as_absence). */
const ASKED: Record<string, Q[]> = {
  // a question outside the cone of asks, and one of what the kernel writes of every rule, is refused in the same words
  asks_outside: [...['ot_b(1)', 'ot_a(1,1)', 'unknown(ot_b(1))'].flatMap((q): Q[] => [{ op: 'whynot', query: q }, { op: 'why', query: q }]),
    { op: 'excise', query: 'ot_src(1)' }],
  demand_neg_hole: ['dh_r(c)', 'dh_nr(c)', 'dh_h(c,c)', 'dh_r1(c)'].flatMap((q): Q[] => [{ op: 'whynot', query: q }, { op: 'why', query: q }]),
  demand_pos_hole: ['dp_nr(k)', 'dp_r(k)', 'dp_d(k,k)', 'dp_q2(k)'].map((q): Q => ({ op: 'whynot', query: q })),
  demand_asked_hole: ['da_r(c)', 'da_nr(c)', 'da_q(c,z)', 'da_q(b,z)', 'da_d(k,z)', 'da_ng(b)'].map((q): Q => ({ op: 'whynot', query: q })),
  demand_cycle: ['dy_r(4)', 'dy_n(3)', 'dy_d(9,5)', 'dy_d(4,9)'].flatMap((q): Q[] => [{ op: 'whynot', query: q }, { op: 'why', query: q }]),
  demand_chain: ['dc_r(700)', 'dc_missed(700)'].map((q): Q => ({ op: 'whynot', query: q })),
  demand_cycle_fixpoint: [
    ...['dw_r(3)', 'dw_n(4)', 'dw_d(3,9)', 'dv_n(0)', 'dv_n(4)', 'dv_d(0,5)'].flatMap((q): Q[] => [{ op: 'whynot', query: q }, { op: 'why', query: q }]),
    ...['dw_d(X,5)', 'dw_d(3,Y)', 'dw_d(X,X)', 'dv_d(X,5)'].map((q): Q => ({ op: 'ask', query: q })),
  ],
  demand_query: [
    ...['dq_o(6,9)', 'dq_o(4,9)', 'dq_o(4,1)', 'dq_c(4)'].flatMap((q): Q[] => [{ op: 'whynot', query: q }, { op: 'why', query: q }]),
    ...['dq_o(X,9)', 'dq_o(6,Y)', 'dq_o(4,Y)', 'dq_o(4,9)', 'dq_o(4,1)', 'dq_o(X,Y)', 'dq_r(X)', 'dq_c(X)'].map((q): Q => ({ op: 'ask', query: q })),
  ],
  demand_asked_fault: ['df_twice(9,B)', 'df_twice(9,4)', 'df_len(9,B)', 'df_twice(A,B)', 'df_twice("abc",B)', 'df_short(A,1)', 'df_short(A,B)', 'df_short(m,B)', 'df_use(A,B)'].map((q): Q => ({ op: 'ask', query: q })),
  demand_open_negation: ['dn_long("ab",X)', 'dn_long(S,X)', 'dn_long(z,X)', 'dn_late("ab",X)', 'dn_late(S,X)', 'dn_late(X,X)', 'dn_only("ab")', 'dn_only(z)', 'dn_under("ab",X)', 'dn_under(z,X)', 'dn_long("ab",b)', 'dn_late("ab",c)']
    .flatMap((q): Q[] => [{ op: 'ask', query: q }, ...(q.includes('S') ? [] : [{ op: 'why', query: q }, { op: 'whynot', query: q }] as Q[])]),
  underscore_names: ['un_owns(X,_Pet)', 'un_pair(_a,_a)'].map((q): Q => ({ op: 'ask', query: q })),
  demand_neg_decided: ['dz_o(0,1)', 'dz_nro(0)', 'dz_nro(2)', 'dz_ro(2)'].flatMap((q): Q[] => [{ op: 'whynot', query: q }, { op: 'why', query: q }]),
  // a relation a file of the world's index concludes and the world does not load, and one no file concludes
  whynot_unloaded: ['wu_linked(a)', 'wu_orphan(a)', 'wu_reaches(a,b)'].map((q): Q => ({ op: 'whynot', query: q })),
  // walked from what the question names, open or ground, and the matches left said (w_whynot_stays_near_its_target)
  whynot_near: ['wn_site(net)', 'wn_site(F)', 'wn_leak("secret")', 'wn_leak(T)', 'wn_nowhere(x)'].flatMap((q): Q[] => [{ op: 'whynot', query: q }, { op: 'whynotall', query: q }]),
  // asking a sealed body refuses, a hole and a partial answer (f_an_ask_answered_a_sealed_body)
  sealed_provenance: ['derived_by(F,R,T)', 'derived_by(F,R,0)'].map((q): Q => ({ op: 'ask', query: q })),
};

function questions(r: Rofl, budget: number | undefined, first: boolean, excise = true): Q[] {
  const all = r.store.allFacts().filter((f) => askable(f.key));
  const facts = all.map((f) => f.key).sort();
  const derived = facts.filter((k) => r.store.witnessOf(k) || !r.store.get(k)?.base);
  const base = facts.filter((k) => r.store.get(k)?.base && !r.store.witnessOf(k));
  const agg = storeHasAggregates(r.store);
  const spread = (xs: string[], n: number): string[] =>
    xs.length <= n ? xs : Array.from({ length: n }, (_, i) => xs[Math.floor((i * xs.length) / n)]);
  // A `why` is a DAG, written once per distinct sub-goal
  // (f_why_writes_a_shared_derivation_out_in_full), so an answer is no larger
  // than the derivation graph; a fact is still asked only once its answer is
  // known to be small, and the scan stops at the first huge one or after
  // twenty seconds.
  const small = new Set<string>();
  // an undefined atom, where the world has any: its `why` names the unfounded set
  const unknown = derived.filter((k) => k.startsWith('unknown[')).slice(0, 2);
  let deepest = ''; let lines = 0;
  // `why all` where the digest held members back: every member of every cell is
  // written, once, so it is bounded by the DAG (f_why_all_is_unbounded_below_the_top)
  const digested = new Set<string>();
  const t0 = Date.now();
  for (const k of new Set([...unknown, ...spread(derived, 4), ...spread(derived, 200)])) {
    if (Date.now() - t0 > 20_000) break;
    const t = r.why(k, { budget }).text;
    if (t.length > 2_000_000) break;
    small.add(k);
    const n = t.split('\n').length;
    if (n > lines) { lines = n; deepest = k; }
    if (agg && t.includes(' more members: why all ') && digested.size < 3 && r.why(k, { budget, all: true }).text.length <= 2_000_000) digested.add(k);
  }
  const qs: Q[] = [];
  // and one that rests on one, through a negation that never settled
  const onUnknown = unknown.length === 0 ? []
    : [...small].filter((k) => r.why(k, { budget }).text.includes('[undefined]')).slice(0, 2);
  // what a shrug row is about: no answer, and why
  const shrugs = r.store.relAll('shrug').map((f) => f.args[0]).filter((t) => t !== undefined && (t.k === 'a' || t.k === 'f'))
    .map((t) => canonTerm(t)).filter(askable).slice(0, 2);
  let failing = '';
  for (const k of new Set([deepest, ...spread(derived, 4).filter((x) => small.has(x)), ...unknown.filter((x) => small.has(x)), ...onUnknown].filter(Boolean))) {
    qs.push({ op: 'why', query: k }, { op: 'whynot', query: k });
    const off = k.includes('"') ? k : k.replace(/([(,])[^,()]+\)$/, '$1zz_nowhere)');
    if (off !== k) { qs.push({ op: 'why', query: off }, { op: 'whynot', query: off }); failing ||= off; }
    // and its last argument open, as an ask: `rofl ask` against the REPL's text
    const asked = k.includes('"') ? k : k.replace(/([(,])[^,()]+\)$/, '$1Last)');
    if (asked !== k) qs.push({ op: 'ask', query: asked });
  }
  // and a variable inside a term, `u(f(X))`, which was answered `(empty)` whatever the world held
  const inner = facts.filter((k) => !k.includes('"')).map((k) => k.replace(/([(,][\w$]+\()[a-z0-9_]\w*(?=[,)])/, '$1Inner')).filter((k) => k.includes('Inner'));
  for (const k of new Set(spread([...new Set(inner)], 2))) qs.push({ op: 'ask', query: k });
  // what is written of an evaluation only where a rule or a question reads it (LEDGERS, rust/rofl/src/mesh/world.rs)
  if (facts.length < 400 && !agg) qs.push({ op: 'ask', query: 'derived_by(A,B,C)' });
  // the cells of the aggregates, each by its name, and what is not known (a fact a tick staged is named by the reference with its label)
  if (facts.length < 4000 && agg) {
    qs.push({ op: 'ask', query: 'agg_cell(Cell,Size,Round)' }, { op: 'ask', query: 'agg_sealed(Cell,Of,Round)' });
    if (!r.store.relAll('hole').some((f) => canonTerm(f.args[0]!).startsWith('$next('))) qs.push({ op: 'ask', query: 'hole(At,Why)' });
  }
  for (const k of digested) qs.push({ op: 'whyall', query: k });
  for (const k of shrugs) qs.push({ op: 'why', query: k }, { op: 'whynot', query: k });
  if (failing) {
    for (const [depth, nodes] of derived.length > BIG ? [] : [[1, 3], [2, 64], [-3, -1], [0, 0]]) qs.push({ op: 'whynot', query: failing, depth, nodes });
    // its first argument open, so that a walk by file parts at a premise
    const open = failing.replace(/^([^(]+)\([^,()"]+([,)])/, '$1(Who$2');
    if (open !== failing) qs.push({ op: 'whynot', query: open });
    qs.push({ op: 'whynotall', query: failing });
    // a plain world's refusal echoes the question exactly as typed, padding
    // and all; whynot's holds line trims it
    qs.push({ op: 'why', query: ` ${failing}` }, { op: 'why', query: `${failing} ` }, { op: 'whyall', query: `  ${failing}` });
  }
  if (deepest) qs.push({ op: 'whynot', query: ` ${deepest} ` });
  if (excise && base.length) qs.push({ op: 'excise', query: base[Math.floor(base.length / 2)] });
  if (excise && derived.length) qs.push({ op: 'excise', query: derived[0] });
  if (first) {
    for (const m of MALFORMED) for (const op of ['why', 'whynot', 'excise'] as const) qs.push({ op, query: m });
    for (const m of NONGROUND) for (const op of ['why', 'excise'] as const) qs.push({ op, query: m });
  }
  return qs;
}

/** The questions of a Rust-only world, taken from the Rust state alone (the reference is not run on it): a few
 *  derived facts spread over the store, each asked why and whynot, the same with its last argument changed, one base
 *  fact excised. There is no oracle, so the answers are compared rofl serve against rofl load only. */
function rustQuestions(w: World, trees = false): { qs: Q[]; big: boolean; stopped: boolean; state: string } {
  const state = stateOf(w, {});
  // the state is a fact a line (2.0): a relation given facts, `edb[main](R)`, is base, any other derived
  const given = new Set([...state.matchAll(/^edb\[main\]\((\w+)\)$/gm)].map((m) => m[1]));
  const keys = (kind: string): string[] => state.split('\n').flatMap((l) => {
    const m = /^([a-z]\w*)(?:\[(\w+)\])?(\(.*\))$/.exec(l);
    const k = m && m[1] + (m[2] && m[2] !== 'main' ? `[${m[2]}]` : '') + m[3];
    return m && (given.has(m[1]) ? 'base' : 'drv') === kind && askable(k!) ? [k!] : [];
  }).sort();
  const derived = keys('drv'), base = keys('base');
  const big = derived.length > BIG || state.split('\n').length > BIG_ROWS, rich = trees && !big;
  const n = Math.min(rich ? 12 : 4, derived.length);
  const spread = Array.from({ length: n }, (_, i) => derived[Math.floor((i * derived.length) / n)]);
  const qs: Q[] = [];
  for (const k of spread) {
    qs.push({ op: 'why', query: k }, { op: 'whynot', query: k });
    if (rich) qs.push({ op: 'whyall', query: k });
    const off = k.includes('"') ? k : k.replace(/([(,])[^,()]+\)$/, '$1zz_nowhere)');
    if (off !== k) qs.push({ op: 'why', query: off }, { op: 'whynot', query: off });
  }
  if (base.length) qs.push({ op: 'excise', query: base[Math.floor(base.length / 2)] });
  if (rich) {
    // the edges of each declared tree: taking one out takes rows of the closure with it
    const text = filesText(w.files);
    const edges = [...text.matchAll(/^tree (\w+)\(/gm)].map((m) => m[1]);
    const mine = base.filter((k) => edges.some((e) => k.startsWith(`${e}(`) || k.startsWith(`${e}[`)));
    for (const k of new Set([base[0], base[base.length - 1], mine[0], mine[Math.floor(mine.length / 2)], mine[mine.length - 1]].filter(Boolean))) qs.push({ op: 'excise', query: k });
  }
  return { qs, big, stopped: WALL_HOLE.test(state), state };
}

/** AN ASK, as one text both engines can be held to: the rows as `V = x` (variables in name order) and the shrugs with their
 *  lines, each sorted, then whether the rows may be short of an answer. rofl serve's `ask` against src/api.ts `query`
 *  (f_ask_read_the_store_where_query_unfolded). `rofl ask` prints the REPL's text instead (`replAsk`). */
const askText = (rows: string[], shrugs: string[], partial: boolean): string =>
  [...[...rows].sort().map((r) => `row ${r}`), ...[...shrugs].sort().map((x) => `shrug ${x}`), `partial ${partial}`].join('\n');
/** An ask as the REPL prints it with the sentences off (src/repl.ts `?`), which `rofl ask` prints byte for byte. */
const replAsk = (a: { rows: { text: string; bindings: Record<string, string> }[]; shrugs?: { text: string; line: string; bindings: Record<string, string> }[]; partial: boolean }, why: string, places: Places): string =>
  [...(a.partial ? ['[partial answer: the rows below may be short of the whole answer]'] : []), ...(a.rows.length === 0 && !a.shrugs ? ['(empty)'] : []), ...places.ordered([...new Set(a.rows.map((r) => places.row(r.text, r.bindings)))]), ...(a.shrugs ?? []).map((x) => `? ${places.row(x.text, x.bindings)}  ${x.line}`),
    ...(a.partial ? [`[partial: ${why}]`] : [])].join('\n');
const bound = (vars: string[], row: string[]): string => {
  const at = vars.map((_, i) => i).sort((a, b) => (vars[a] < vars[b] ? -1 : vars[a] > vars[b] ? 1 : 0));
  return vars.length === 0 ? 'true' : at.map((i) => `${vars[i]} = ${row[i]}`).join(', ');
};

const exciseText = (removed: string[], added: string[]): string => {
  const out = [...removed.map((k) => `- ${k}`), ...added.map((k) => `+ ${k}`)];
  return out.length ? out.join('\n') : '(no change)';
};

function expected(r: Rofl, q: Q, budget: number | undefined, files: string[]): A {
  if (process.env.WHYCHECK_TRACE) process.stderr.write(`whycheck:   ts ${q.op} ${q.query}\n`);
  try {
    // EVERY `[above]` MUST STAND FOR WHAT IT SAYS: the answer expanded by the rule of scripts/why_dag.ts is the tree the
    // engine writes with the DAG off; an answer that does not is made to differ from the other engine's
    const dag = (a: A, tree: () => string): A => { const bad = a.ok ? dagProblem(a.text, tree) : null; return bad === null ? a : { ...a, text: `DAG: ${bad}\n${a.text}` }; };
    if (q.op === 'why' || q.op === 'whyall') {
      const a0 = r.why(q.query, { budget, all: q.op === 'whyall' });
      const cyc = a0.ok && q.op === 'why' ? cycleProblem(r, a0.text) : null;
      const a = cyc === null ? a0 : { ...a0, text: `CYCLE: ${cyc}\n${a0.text}` };
      return dag(a, () => r.why(q.query, { budget, all: q.op === 'whyall', tree: true }).text);
    }
    if (q.op === 'ask') {
      const a = r.query(q.query, { budget });
      if (a.error !== undefined) return { ok: false, text: a.error };
      return { ok: true, text: askText(a.rows.map((x) => x.text), (a.shrugs ?? []).map((x) => `${x.text} :: ${x.line}`), a.partial), repl: replAsk(a, a.short ?? r.cutWhy(budget, q.query), new Places(r, files)) };
    }
    if (q.op === 'whynot' || q.op === 'whynotall') {
      // the aggregate evaluator's whynot hands back the parser's refusal as its text
      const all = q.op === 'whynotall';
      const { holds, text: t } = r.whynot(q.query, { budget, depth: q.depth, nodes: q.nodes, all });
      let files: string;
      try { files = byFileText(r.whynotFiles(q.query, LETTERS, { budget, depth: q.depth, nodes: q.nodes, all })); } catch (e) { files = `refused: ${(e as Error).message}`; }
      return { ...dag({ ok: !/^line \d+: /.test(t), text: t, holds }, () => r.whynot(q.query, { budget, depth: q.depth, nodes: q.nodes, all, tree: true }).text), files };
    }
    const x = r.excise(q.query, { budget });
    return x.ok ? { ok: true, text: exciseText(x.removed, x.added) } : { ok: false, text: `error: ${x.error}` };
  } catch (e) { return { ok: false, text: (e as Error).message }; }
}

const heightsOf = new WeakMap<Rofl, Map<string, number>>();

/** NO `[cycle]` OF A PLAIN `why` MAY BE OF A FACT THAT HAS AN ACYCLIC DERIVATION (f_why_can_cite_a_witness_that_rests_on_itself): the
 *  support `why` shows is the firing of least derivation height, which rests only on facts of lower height, so a fact with a height at
 *  at all never closes a cycle. A base fact whose firing rests on itself is shown as its assertion. NOT ASKED: `why all`, which shows the circular firings too; an
 *  answer that walks an undefined atom (`[undefined]`), whose circle runs through a negation and is the answer; a cell's members,
 *  a lattice, subsumption or counting fact (no `<=` line of its own), which list every firing that reaches a value. */
function cycleProblem(r: Rofl, text: string): string | null {
  const memo = heightsOf.get(r) ?? new Map<string, number>();
  heightsOf.set(r, memo);
  const src: DerivationSource = {
    firings: (k) => r.store.witnessesOf(k).map((w): [string, typeof w] => ['', w]),
    base: (k) => r.store.get(k)?.base === true,
    cellHeight: (k) => r.store.cellOf(k)?.height ?? 0,
  };
  if (text.includes('[undefined]')) return null;
  for (const m of text.matchAll(/^ *(\S.*?) \[cycle\]$/gm)) {
    if (!text.includes(`${m[1]}  <= `)) continue;
    derivationHeights(src, [m[1]], memo);
    if (memo.has(m[1])) return `${m[1]} [cycle], and it has a derivation of height ${memo.get(m[1])}`;
  }
  return null;
}

/** THE ORACLE OF A RETRACTION: the world a retraction leaves is the world
 *  without the fact. The same files with the retracted fact's line taken out,
 *  evaluated from nothing (the retraction is no part of it): every question
 *  is answered by it as by the retracted session. A fact that no line
 *  of facts gives is a world this oracle cannot build, and says so. */
function withoutRetracted(w: World): { r: Rofl; w: World } | string {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'whycheck-fresh-'));
  const gone = new Set<string>();
  const files = w.files.map((f, i) => {
    // a line of facts alone may give it beside others
    const text = fs.readFileSync(f, 'utf8').split('\n').map((l) => {
      for (const x of w.retract ?? []) {
        const at = ` ${l}`.indexOf(` ${x}.`);
        if (at < 0 || /:-|--|"/.test(l)) continue;
        gone.add(x);
        l = l.slice(0, at) + l.slice(at + x.length + 1);
      }
      return l;
    }).join('\n');
    const out = path.join(dir, `${i}-${path.basename(f)}`);
    fs.writeFileSync(out, text);
    return out;
  });
  const lost = (w.retract ?? []).filter((x) => !gone.has(x));
  if (lost.length) return `no line of facts gives ${lost.join(', ')}`;
  const fresh = { ...w, files, retract: [] };
  const { r, failed } = togetherWorld(fresh, files);
  return failed !== null ? `the world without the fact does not evaluate: ${failed}` : { r, w: fresh };
}

/** What rofl load adds to an ask on purpose, taken off before the reference's text is held to it: why a budget ran
 *  out where a rule's hole spent it (the reference does not count carried steps). */
const loadAskSaid = (t: string): string => t.replace(/^(\[partial: the step budget of \d+ steps was spent), most of it carrying .*\]$/gm, '$1; --budget sets it, a larger one goes further]');
/** rofl load says a rule by its file, line and text and the reference by its name alone: the rows of an ask that names
 *  rules, each rule said only as the variable that holds it (rofl serve is held to the names themselves). */
const rulesUnnamed = (t: string): string => {
  const rows: { said: string[]; rules: string[] }[] = [];
  for (const line of t.split('\n')) {
    const placed = /^(  )?(\w+): \S+\.rofl:\d+  /.exec(line);
    if (!line.startsWith('  ')) rows.push({ said: [], rules: [] });
    const row = rows.at(-1)!;
    if (placed) { row.rules.push(placed[2]); continue; }
    const rest = line.startsWith('  ') ? line : line.split(', ').filter((b) => { const v = /^(\w+) = r[0-9a-f]{8}$/.exec(b); if (v) row.rules.push(v[1]); return !v; }).join(', ');
    if (rest) row.said.push(rest);
  }
  return [...new Set(rows.map((r) => [...r.said, ...r.rules.sort()].join('\n')))].sort().join('\n');
};
const namesRule = (t: string): boolean => /(^|, )\w+ = r[0-9a-f]{8}(, |$)/m.test(t);
/** The reference names the wall of an evaluation inside a load `$load(N)`; rofl load evaluates once, at the end, as
 *  `$adhoc` (the `budget_wall` contract, scripts/whycheck-worlds/demand-wall-agg.rofl). */
/** The round a cell closed in is each engine's own. */
const unrounded = (q: Q, t: string): string => q.op === 'ask' && q.query.startsWith('agg_') ? t.replace(/, Round = \d+/g, '') : t;
const asLoadSays = (t: string): string => t.replace(/\$load\(\d+\)/g, '$adhoc');

/** A refusal by the reference's parser: compared by kind, not by text. */
const parseRefusal = (a: A): boolean => !a.ok && /^(error: )?line \d+: /.test(a.text);

const walls = (w: World): Walls => ({ ...(w.space ? { space: w.space } : {}), ...(w.retain !== undefined ? { retainTicks: w.retain } : {}),
  ...(w.strata ? { mode: 'strata' as const } : {}) });

/** The protocol cannot feed a world below or answer explain requests; such a
 *  world is asked of rofl load alone. */
const servable = (w: World): boolean => !w.explain && belowFiles(w.files).length === 0;

/** A world of no more files than this is given to rofl serve a file at a time, a larger one at once: both ways of `load` are asked. */
const ONE_BY_ONE = 8;

async function served(port: RoflPort, w: World, qs: Q[]): Promise<A[]> {
  const s = await port.fresh(w.budget, walls(w));
  try {
    // (a language model is many files: one by one, the whole program is prepared again after each, most of the world's time)
    if (w.files.length > ONE_BY_ONE) await s.loadFiles([BOOT, ...w.files]);
    else for (const f of [BOOT, ...w.files]) await s.loadFile(f);
    if (!w.ticks || w.retract?.length) { await s.evaluate(); for (const f of w.retract ?? []) await s.retract(f); }
    for (let i = 0; i < (w.ticks ?? 0); i++) await s.tick();
    const out: A[] = [];
    for (const q of qs) {
      if (process.env.WHYCHECK_TRACE) process.stderr.write(`whycheck:   serve ${q.op} ${q.query}\n`);
      try {
        if (q.op === 'why' || q.op === 'whyall') out.push({ ok: true, text: await s.why(q.query, q.op === 'whyall' ? { all: true } : {}) });
        else if (q.op === 'whynot' || q.op === 'whynotall') {
          const x = await s.whynot(q.query, { depth: q.depth, nodes: q.nodes, all: q.op === 'whynotall' });
          let files: string;
          try { files = byFileText(await s.whynotFiles(q.query, LETTERS, { depth: q.depth, nodes: q.nodes, all: q.op === 'whynotall' })); } catch (e) { files = `refused: ${(e as Error).message}`; }
          out.push({ ok: true, text: x.text, holds: x.holds, files });
        }
        else if (q.op === 'ask') {
          const x = await s.ask(q.query) as unknown as { vars: string[]; rows: string[][]; partial?: boolean; shrugs?: { row: string[]; line: string }[] };
          out.push({ ok: true, text: askText(x.rows.map((r) => bound(x.vars, r)), (x.shrugs ?? []).map((h) => `${bound(x.vars, h.row)} :: ${h.line}`), x.partial ?? false) });
        }
        else { const x = await s.excise(q.query) as unknown as { removed: string[]; added: string[]; partial?: boolean }; out.push({ ok: true, text: exciseText(x.removed, x.added), cut: x.partial }); }
      } catch (e) { out.push({ ok: false, text: q.op === 'excise' ? `error: ${(e as Error).message}` : (e as Error).message }); }
    }
    return out;
  } finally { await s.close(); }
}

/** The set of whynot bounds a question is asked under; rofl load takes one
 *  per run. */
const boundsOf = (q: Q): string => (q.depth !== undefined || q.nodes !== undefined ? `${q.depth}/${q.nodes}` : '');

/** The rofl load run a question is asked in: one per set of whynot bounds,
 *  and a run of its own for each question the reference's parser refuses —
 *  its text is compared by kind only, so the run's exit code (4) is the one
 *  thing that says rofl load refused it rather than answered. */
const groupOf = (qs: Q[], want: A[], i: number): string => (parseRefusal(want[i]) ? `parse#${i}` : boundsOf(qs[i]));

/** The flags that make rofl load build the world as `npm test` does. */
const loadOpts = (w: World): string[] => [...(w.ticks ? ['--ticks', String(w.ticks)] : []), ...(w.budget ? ['--budget', String(w.budget)] : []),
  ...(w.space ? ['--space', String(w.space)] : []), ...(w.strata ? ['--strata'] : []),
  ...(w.retain !== undefined ? ['--retain', String(w.retain)] : []), ...(w.retract ?? []).flatMap((f) => ['--retract', f]), ...(w.explain ? ['--explain'] : []),
  ...belowFiles(w.files).flatMap((f) => ['--below', f])];

/** One rofl load run per group, the flags in question order; the answers
 *  come back in that order, and each run's exit code says whether any of its
 *  questions was refused. */
function cli(w: World, qs: Q[], want: A[], env: Record<string, string> = {}): { texts: (string | undefined)[]; exits: Map<string, number>; problems: string[] } {
  const texts: (string | undefined)[] = new Array(qs.length).fill(undefined);
  const exits = new Map<string, number>(), problems: string[] = [];
  const groups = new Map<string, number[]>();
  qs.forEach((q, i) => { const g = groupOf(qs, want, i); groups.set(g, [...(groups.get(g) ?? []), i]); });
  const opts = loadOpts(w);
  const flag = (op: Op) => (op === 'whyall' ? '--why-all' : op === 'whynotall' ? '--whynot-all' : `--${op}`);
  for (const [g, idx] of groups) {
    const b = boundsOf(qs[idx[0]]);
    const bounds = b ? ['--depth', b.split('/')[0], '--nodes', b.split('/')[1]] : [];
    const args = [...opts, ...bounds, ...idx.flatMap((i) => [flag(qs[i].op), qs[i].query]), BOOT, ...w.files];
    const p = spawnSync(LOAD, ['load', ...args], { encoding: 'utf8', maxBuffer: 512 * 1024 * 1024, env: { ...process.env, ...env } });
    if (p.status !== 0 && p.status !== 4 && p.status !== 5) { problems.push(`rofl load exited ${p.status}${g ? ` (run ${g})` : ''}: ${p.stderr.trim().split('\n').filter((l) => !/^(read|evaluated|cost|workers|the kept)/.test(l))[0]}`); continue; }
    exits.set(g, p.status);
    const got = p.stdout.replace(/\n\n$/, '').split('\n\n');
    idx.forEach((i, j) => { texts[i] = got[j]; });
  }
  return { texts, exits, problems };
}

function firstDiff(a: string, b: string): string {
  const x = a.split('\n'); const y = b.split('\n');
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    if (x[i] !== y[i]) return `line ${i + 1}: ts ${JSON.stringify(x[i])} / rust ${JSON.stringify(y[i])}`;
  }
  return '';
}

/** The derived facts, or the rows with the kernel's own of its rules, past which a world is a whole language model with a fixture,
 *  not a case of the engine: it is asked fewer questions that evaluate it again (an excise, its closure stored), which the small worlds of the same structure are asked in full. */
const BIG = 20_000, BIG_ROWS = 100_000;

type Report = { asked: number; bad: string[]; loadOnly: string[]; walled: string[]; cut: string[]; rest?: string };
const NOTHING: Report = { asked: 0, bad: [], loadOnly: [], walled: [], cut: [] };
/** How long one world may take: the longest took half of it on 4 cores when this was written. */
const WORLD_LIMIT_S = 240;

/** A WORLD A BUDGET OF STEPS OR ROWS CUT SHORT holds what was found by then, and the engines get to different places by then: a
 *  better plan finds more for the same steps (the owner's rule: where a budget stops a world may move). What one of them found
 *  is no measure of the other, so such a world is asked of Rust alone, rofl serve against rofl load. */
const cutInReference = (r: Rofl): boolean => r.store.relPersp('hole', '$kernel').some((h) => ['budget_exhausted', 'space_exhausted'].includes(canonTerm(h.args[1])));
const cutInRust = (w: World): boolean => (w.budget ?? w.space) !== undefined && WALL_HOLE.test(stateOf(w, {}));

/** A world that keeps no witness and declares a tree with a closure: the Rust engine answers the closure from the tree and
 *  stores none of its rows, which the reference does not do and TypeScript cannot be held to. Its oracle is the same world on
 *  Rust with the closure STORED (ROFL_NO_VCLOSURE: the declaration's virtual path off, the kernel's rows as in a world that
 *  keeps provenance): every why, why all, whynot and excise, and the canonical state, must be the stored world's byte for byte,
 *  and rofl serve must say what rofl load says. The same files without the seal are asked against the reference. */
const fromTree = (w: World): boolean => treeSealed(placed(w).files);
const declared = (w: World): boolean => treeDeclared(placed(w).files);

/** EVERY WORLD THAT DECLARES A TREE'S CLOSURE, sealed or keeping its witnesses, is held to the same world with the closure stored
 *  (ROFL_NO_VCLOSURE): its canonical state, and each question (twelve derived facts spread over the store, why, why all and whynot
 *  of each and of a fact that does not hold, and the excise of the edges of each declared tree), byte for byte. A world that keeps
 *  its witnesses is asked against the reference besides. */
function storedOracle(rep: Report, kept: World, qs: Q[], texts: (string | undefined)[], a: string): void {
  const b = stateOf(kept, { ROFL_NO_VCLOSURE: '1' });
  const v = closureVerdict(a, b);
  if (v !== null) { rep.bad.push(`${kept.name}: ${v}`); return; }
  if (storedIsCut(b)) { rep.walled.push(kept.name); return; }
  if (!qs.length) return;
  const stored = cli(kept, qs, qs.map(() => ({ ok: true, text: '' })), { ROFL_NO_VCLOSURE: '1' });
  for (const pr of stored.problems) rep.bad.push(`${kept.name} stored load: ${pr}`);
  qs.forEach((q, i) => {
    if (texts[i] !== undefined && stored.texts[i] !== undefined && texts[i] !== stored.texts[i])
      rep.bad.push(`${kept.name} from the tree vs stored ${q.op} ${JSON.stringify(q.query)}: ${firstDiff(stored.texts[i]!, texts[i]!)}`);
  });
}

/** The canonical state rofl load prints for the world, with the closure answered from its tree or stored. */
function stateOf(w: World, env: Record<string, string>): string {
  const p = spawnSync(LOAD, ['load', ...loadOpts(w), '--state', BOOT, ...w.files], { encoding: 'utf8', maxBuffer: 1024 * 1024 * 1024, env: { ...process.env, ...env } });
  return p.status === 0 ? p.stdout : `rofl load exited ${p.status}: ${p.stderr.trim().split('\n').filter((l) => !/^(read|evaluated|cost|workers|the kept)/.test(l))[0]}`;
}

/** WHAT `asks` SAYS OF A WORLD, in both engines' words: each diagnostic about the cone, rofl load's against the reference's. */
function asksSaid(r: Rofl, w: World): string | null {
  if (!w.files.some((f) => f.endsWith('.rofl') && /^asks\(/m.test(fs.readFileSync(f, 'utf8')))) return null;
  const p = spawnSync(LOAD, ['load', ...loadOpts(w), '--state', BOOT, ...w.files], { encoding: 'utf8', maxBuffer: 1024 * 1024 * 1024 });
  const rust = [...new Set(p.stderr.split('\n').filter((l) => l.startsWith('diag: asks: ')).map((l) => l.slice(6)))].sort();
  const ts = [...new Set(r.diagnostics.filter((d) => d.startsWith('asks: ')))].sort();
  return rust.join('\n') === ts.join('\n') ? null : `asks says ${JSON.stringify(ts)} in the reference and ${JSON.stringify(rust)} in rofl load`;
}

/** A Rust-only world's questions put to rofl load, against what rofl serve answered; then the world with its closure stored
 *  (a big one by its state alone: that evaluates it, a question does it again). */
function askedOfLoad(rep: Report, w0: World, kept: World, qs: Q[], got: A[] | null, state: string, big: boolean): void {
  const { texts, problems } = cli(kept, qs, qs.map(() => ({ ok: true, text: '' })));
  for (const pr of problems) rep.bad.push(`${kept.name} load: ${pr}`);
  qs.forEach((q, i) => {
    if (got && texts[i] !== undefined && texts[i] !== got[i].text) rep.bad.push(`${kept.name} serve vs load ${q.op} ${JSON.stringify(q.query)}: ${firstDiff(got[i].text, texts[i]!)}`);
  });
  if (declared(w0)) storedOracle(rep, kept, big ? [] : qs, texts, state);
}

/** A Rust-only world's questions put to rofl serve; null where it cannot be (it reads its own profile: the run it was evaluated
 *  in, and serve's, file by file, is another), undefined where serve does not evaluate it. */
async function askedOfServe(rep: Report, port: RoflPort, kept: World, qs: Q[]): Promise<A[] | null | undefined> {
  if (!servable(kept) || /\[profile\]\(/.test(filesText(kept.files))) { rep.loadOnly.push(kept.name); return null; }
  try { return await served(port, kept, qs); } catch (e) { rep.bad.push(`${kept.name} serve does not evaluate it: ${(e as Error).message}`); return undefined; }
}

/** WHAT `check` LEFT OF A BIG WORLD, each a part of the run of its own, since each evaluation of it is a good part of the limit:
 *  its questions to rofl serve, then to rofl load. `dir` holds its state, the questions and, once asked, serve's answers. */
async function checkRest(w0: World, dir: string): Promise<Report> {
  const rep: Report = { asked: 0, bad: [], loadOnly: [], walled: [], cut: [] };
  const at = (f: string): string => path.join(dir, f), read = (f: string) => JSON.parse(fs.readFileSync(at(f), 'utf8'));
  const kept = readable(w0), qs: Q[] = read('questions');
  if (!fs.existsSync(at('served'))) {
    const port = await RoflPort.start();
    try {
      const got = await askedOfServe(rep, port, kept, qs);
      if (got !== undefined) { fs.writeFileSync(at('served'), JSON.stringify(got)); return { ...rep, rest: dir }; }
    } finally { await port.stop(); }
  } else askedOfLoad(rep, w0, kept, qs, read('served'), fs.readFileSync(at('state'), 'utf8'), true);
  fs.rmSync(dir, { recursive: true });
  return rep;
}

/** The world without the files both engines refuse. */
const readable = (w0: World): World => { const p = placed(w0); return { ...p, files: p.files.filter((f) => !expectedRefusal(f) && unreadOf(f).length === 0) }; };

async function check(ws: World[], firstName: string): Promise<Report> {
  const port = await RoflPort.start();
  const rep: Report = { asked: 0, bad: [], loadOnly: [], walled: [], cut: [] };
  try {
    for (const w0 of ws) {
      if (process.env.WHYCHECK_TRACE) process.stderr.write(`whycheck: ${w0.name}\n`);
      const rustOnly = w0.oneEngine === 'rust' || fromTree(w0);
      const read = readable(w0);
      let cut = !rustOnly && cutInRust(read);
      let built: ReturnType<typeof reference> | null = null;
      if (!rustOnly && !cut) try { built = reference(w0); } catch (e) { rep.bad.push(`${w0.name}: ${(e as Error).message}`); continue; }
      cut ||= built !== null && cutInReference(built.r);
      if (cut) rep.cut.push(w0.name);
      if (rustOnly || cut) {
        // the reference is not run on a Rust-only world; rofl serve and rofl load must still agree
        const kept = read;
        const { qs: all, big, stopped, state } = rustQuestions(kept, declared(w0));
        if (stopped && !cut) rep.cut.push(w0.name);
        // (an excise compares two worlds: each is cut where it got to, and a big one is evaluated twice for it)
        const qs = all.filter((q) => q.op !== 'excise' || !(big || cut || stopped));
        rep.asked += qs.length;
        if (big) {
          rep.rest = fs.mkdtempSync(path.join(os.tmpdir(), 'whycheck-rest-'));
          fs.writeFileSync(path.join(rep.rest, 'questions'), JSON.stringify(qs));
          fs.writeFileSync(path.join(rep.rest, 'state'), state);
          continue;
        }
        const got = await askedOfServe(rep, port, kept, qs);
        if (got !== undefined) askedOfLoad(rep, w0, kept, qs, got, state, false);
        continue;
      }
      const { r, w } = built!;
      // the budget a question may spend is the world's, or rofl load's default
      // (an excise evaluates its counterfactual world under it)
      const budget = w.budget ?? 200_000_000;
      const o = own.get(w.name);
      const qs = [...questions(r, budget, w.name === firstName, o?.excise ?? true), ...(o?.qs ?? []), ...(ASKED[w.name] ?? [])];
      const want = qs.map((q) => expected(r, q, budget, [BOOT, ...w.files]));
      if (w.retract?.length) {
        const f = withoutRetracted(w);
        if (typeof f === 'string') rep.bad.push(`${w.name}: ${f}`);
        else qs.forEach((q, i) => {
          const d = expected(f.r, q, budget, [BOOT, ...w.files]);
          if (parseRefusal(want[i])) return;
          if (d.ok !== want[i].ok || d.text !== want[i].text || d.holds !== want[i].holds)
            rep.bad.push(`${w.name} retracted session vs a world without the fact, ${q.op} ${JSON.stringify(q.query)}: ${firstDiff(d.text, want[i].text)}`);
        });
      }
      const same = (q: Q, a: A, b: A | undefined): string | null => {
        if (b === undefined) return 'no answer';
        // (the engine's world without the fact spent the budget where the reference's did not: it says so, and a cut answer is not compared)
        if (b.cut) { if (!rep.cut.includes(w.name)) rep.cut.push(w.name); return null; }
        if (parseRefusal(a)) return b.ok ? `the reference refuses it (${a.text}) and this answered` : null;
        if (a.ok !== b.ok) return `the reference ${a.ok ? 'answers' : 'refuses'} and this ${b.ok ? 'answers' : 'refuses'}: ${firstDiff(a.text, b.text)}`;
        if (a.ok && a.holds !== undefined && b.holds !== undefined && a.holds !== b.holds) return `the reference says holds=${a.holds} and this holds=${b.holds}`;
        if (unrounded(q, a.text) !== unrounded(q, b.text) && !(q.op === 'ask' && asLoadSays(a.text) === b.text)) return firstDiff(a.text, b.text);
        return a.ok && a.files !== undefined && b.files !== undefined && a.files !== b.files ? `by file: ${firstDiff(a.files, b.files)}` : null;
      };
      if (servable(w)) {
        let got: A[] = [];
        try { got = await served(port, w, qs); } catch (e) { rep.bad.push(`${w.name} serve does not evaluate it: ${(e as Error).message}`); }
        if (got.length) qs.forEach((q, i) => { const d = same(q, want[i], got[i]); if (d) rep.bad.push(`${w.name} serve ${q.op} ${JSON.stringify(q.query)}${q.depth !== undefined ? ` depth=${q.depth} nodes=${q.nodes}` : ''}: ${d}`); });
      } else rep.loadOnly.push(w.name);
      const { texts, exits, problems } = cli(w, qs, want);
      for (const p of problems) rep.bad.push(`${w.name} load: ${p}`);
      const said = asksSaid(r, w);
      if (said) rep.bad.push(`${w.name}: ${said}`);
      qs.forEach((q, i) => {
        const at = `${w.name} load ${q.op} ${JSON.stringify(q.query)}${q.depth !== undefined ? ` depth=${q.depth} nodes=${q.nodes}` : ''}`;
        // a run that exited badly is reported once, above; any other missing answer is a fault of its own
        if (texts[i] === undefined) { if (exits.has(groupOf(qs, want, i))) rep.bad.push(`${at}: no answer`); return; }
        if (parseRefusal(want[i])) return;
        if (q.op === 'excise' && texts[i]!.includes('[partial: a world stopped at its budget')) return;
        const text = q.op === 'ask' && want[i].ok ? want[i].repl! : q.op === 'ask' ? `error: ${want[i].text}` : want[i].text;
        const said = unrounded(q, loadAskSaid(texts[i]!)), due = unrounded(q, asLoadSays(text));
        if (texts[i] !== text && said !== due && !(q.op === 'ask' && namesRule(due) && rulesUnnamed(said) === rulesUnnamed(due))) rep.bad.push(`${at}: ${firstDiff(text, texts[i]!)}`);
      });
      // exit 4 exactly when some question in the run was refused; a run of a
      // question the parser refuses must exit 4, or rofl load answered it
      for (const [g, code] of exits) {
        const refused = qs.some((_, i) => !want[i].ok && groupOf(qs, want, i) === g);
        if ((code === 4) !== refused) rep.bad.push(`${w.name} load exit ${code}${g.startsWith('parse#') ? ` (${JSON.stringify(qs[Number(g.slice(6))].query)} alone)` : g ? ` (bounds ${g})` : ''}, and the reference ${refused ? 'refused a question' : 'refused none'}`);
      }
      rep.asked += qs.length;
      if (declared(w0)) {
        // the reference stores the closure; the same world on Rust with it stored is asked the questions of a tree besides
        const kept = { ...w, files: w.files.filter((f) => !expectedRefusal(f) && unreadOf(f).length === 0) };
        const t = rustQuestions(kept, true), tq = t.big ? [] : t.qs;
        storedOracle(rep, kept, tq, cli(kept, tq, tq.map(() => ({ ok: true, text: '' }))).texts, t.state);
        rep.asked += tq.length;
      }
    }
  } finally { await port.stop(); }
  return rep;
}

const argv = process.argv.slice(2);
const WORKER = '--worker';
/** What a process is asked at once, held to the limit: a world, or the rest of a big one. */
type Item = { name: string; rest?: string };
const [part, parts] = (argv[argv.indexOf('--shard') + 1 || argv.length] ?? '1/1').split('/').map(Number);
const only = argv.filter((a, i) => !a.startsWith('--') && argv[i - 1] !== '--shard');
const every = [...worlds(), ...OWN.map((o) => o.w)];
// (the malformed questions are asked of one world, the same one whichever are run: what it owes is a number)
const firstName = every.find((w) => !w.oneEngine)!.name;
// the dearest first, by what each took of the engine when it was last blessed, so that no long one is left to run alone at the end;
// a part takes every N-th of them
const golden = goldens();
const all = every.filter((w) => !only.length || only.includes(w.name))
  .sort((a, b) => (golden.get(b.name)?.cost?.steps ?? 0) - (golden.get(a.name)?.cost?.steps ?? 0)).filter((_, i) => i % parts === part - 1);
const asked = all.filter((w) => w.oneEngine !== 'ts');

if (argv.includes(WORKER)) {
  const byName = new Map(asked.map((w) => [w.name, w]));
  process.on('message', async ({ name, rest }: Item) => { process.send!(rest ? await checkRest(byName.get(name)!, rest) : await check([byName.get(name)!], firstName)); });
  process.on('disconnect', () => process.exit(0));
  process.send!('ready');
  await new Promise(() => {});
}

const t0 = Date.now();
const jobs = Math.max(1, Math.min(asked.length, Number(process.env.ROFL_JOBS) || Math.min(8, os.availableParallelism())));
const took = new Map<string, number>();
const reps = new Map<string, Report>();
const queue: Item[] = asked.map((w) => ({ name: w.name }));

/** A process that asks one world after another off the queue; one that dies, or is past the limit, is a red of the world it was
 *  at, and another takes its place. */
const worker = (): Promise<void> => new Promise((done) => {
  const c = fork(new URL(import.meta.url).pathname, [WORKER, ...only], { execArgv: ['--experimental-strip-types'], stdio: ['ignore', 'ignore', process.env.WHYCHECK_TRACE ? 'inherit' : 'ignore', 'ipc'], detached: true,
    // (one worker in each engine: which derivation of a fact is found first is then the same on every run, and what a world owes a number)
    env: { ...process.env, ROFL_JOBS: '1' } });
  let at: Item | undefined, since = 0, timer: NodeJS.Timeout | undefined, over = false;
  const ended = (rep: Report): void => {
    const { name, rest } = at!, was = reps.get(name);
    const part = !rest ? name : rep.rest ? `${name} (serve)` : `${name} (load)`;
    took.set(part, (Date.now() - since) / 1000);
    reps.set(name, was ? { ...was, bad: [...was.bad, ...rep.bad], loadOnly: [...was.loadOnly, ...rep.loadOnly], walled: [...was.walled, ...rep.walled] } : rep);
    if (rep.rest) queue.unshift({ name, rest: rep.rest });
  };
  const next = (): void => {
    at = queue.shift();
    if (at === undefined) { c.disconnect(); return; }
    since = Date.now();
    c.send(at);
    timer = setTimeout(() => { over = true; process.kill(-c.pid!, 'SIGKILL'); }, WORLD_LIMIT_S * 1000);
  };
  c.on('message', (m) => {
    if (m !== 'ready') { clearTimeout(timer); ended(m as Report); }
    next();
  });
  c.on('exit', (code) => {
    clearTimeout(timer);
    if (at === undefined) { done(); return; }
    ended({ ...NOTHING, bad: [`${at.name}: ${over ? `not answered in ${WORLD_LIMIT_S} s` : `the process asking it died (exit ${code}); WHYCHECK_TRACE=1 names its questions`}`] });
    worker().then(done);
  });
});
await Promise.all(Array.from({ length: jobs }, worker));
// a world refused for the memory of the machine was refused for what ran beside it: it is asked again with nothing beside it
const crowded = [...reps].filter(([, r]) => r.bad.some((b) => b.includes('the memory of this machine'))).map(([name]) => name);
for (const name of crowded) { reps.delete(name); queue.push({ name }); }
if (crowded.length) await worker();

// what is owed: the number of differences a world has is held to the number written for it, a world that has none left is taken out
const owes = whycheckOwes();
const bad: string[] = [], owed: string[] = [];
for (const w of asked) {
  const found = reps.get(w.name)!.bad, owe = owes.get(w.name);
  if (!owe) { bad.push(...found); continue; }
  if (found.length === owe.count) { owed.push(w.name); continue; }
  bad.push(...(found.length > owe.count ? found : []), `${w.name}: ${found.length} answers differ and whycheck_owes("${w.name}", ${owe.count}, ...) says ${owe.count}: `
    + (found.length > owe.count ? 'one that was right is not any more' : found.length ? `write ${found.length}` : 'take the fact out') + ' (facts/checks.rofl)');
}
for (const [n] of owes) if (!every.some((w) => w.name === n)) bad.push(`whycheck_owes("${n}", ...): no such world is asked`);
const rustOnly = asked.filter((w) => w.oneEngine === 'rust' || fromTree(w)).map((w) => w.name);
const got = [...reps.values()];
const n = got.reduce((s, r) => s + r.asked, 0);
const loadOnly = got.flatMap((r) => r.loadOnly).sort();
const walled = got.flatMap((r) => r.walled).sort();
for (const b of bad) console.log(`FAIL ${b}`);
console.log(`\n${n} questions over ${asked.length} worlds, each to rofl serve and rofl load, ${bad.length} red against src/api.ts (Rust-only worlds: against each other)`
  + `, ${((Date.now() - t0) / 1000).toFixed(1)} s over ${jobs} processes`
  + (crowded.length ? `\nasked again alone, refused at first for the memory of the machine: ${crowded.join(' ')}` : '')
  + `\nthe slowest: ${[...took].sort((a, b) => b[1] - a[1]).slice(0, 8).map(([w, s]) => `${w} ${s.toFixed(0)} s`).join(', ')}`
  + `\nowed, each with why in facts/checks.rofl whycheck_owes: ${owed.length} worlds, ${owed.reduce((s, w) => s + owes.get(w)!.count, 0)} answers`
  + `\nasked of rofl load alone (a world below, or explain requests): ${loadOnly.length}`
  + `\nasked of Rust only, serve against load (no reference run): ${rustOnly.length} ${rustOnly.join(' ') || 'none'}`
  + `\ncut short by their budget, serve against load alone: ${got.flatMap((r) => r.cut).sort().join(' ') || 'none'}`
  + `\nnot held to the world with its closure stored (it meets a wall stored that the tree does not): ${walled.join(' ') || 'none'}`
  + `\nnot asked (one engine, TypeScript): ${all.filter((w) => w.oneEngine === 'ts').map((w) => w.name).join(' ') || 'none'}`);
process.exit(bad.length === 0 ? 0 : 1);
