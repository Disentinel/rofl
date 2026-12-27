// store.ts — fact store. Map-based, perspective-tagged, deterministic.
// The store is generic: it knows no relation names at all.

import { type AggOp, algText, algStrategy, opClass, fnv64 } from './cell.ts';
import { type Term, canonTerm, isGround, termToJson, termFromJson, toJson, fromJson } from './unify.ts';

export type Scope = 'timeless' | 'tick';

export interface FactRec {
  key: string;
  rel: string;
  persp: string;
  args: Term[];
  scope: Scope;
  base: boolean;    // asserted (EDB / kernel-emitted) rather than rule-derived
  frozen: boolean;  // provenance from completed ticks; survives re-evaluation
  lemma?: string;   // a lemma of a book the plan cuts (Rust only): where it stands, `File:Line`, or '' with no site
}

export type PremRef =
  | { t: 'fact'; key: string }
  | { t: 'neg'; key: string }      // canonical key of the absent fact pattern
  | { t: 'bi'; desc: string }
  // A SEALED AGGREGATE CELL, the one premise an aggregate element records:
  // its key text `$cell(Rule,At,Tick,$cons(...))`, which names it uniquely
  | { t: 'cell'; key: string };

/** A CELL IS AN AGGREGATE'S VALUE AT ONE KEY, sealed when every relation it
 *  reads is closed (docs/aggregates.md, "The witness of a cell"): an
 *  immutable record named by `$cell(Rule, At, Tick, Key)`, with its members
 *  (a count's distinct tuples, a min's derivations reaching the value) and
 *  the round each relation it read was closed in. */
/** `prems` is the member's canonical derivation, `others` every other one of the same tuple, in signature order. */
export interface CellMember { proj: Term[]; value: Term; height: number; prems: PremRef[]; others: PremRef[][] }
export interface CellSeal { rel: string; round: number }
export type CellVal = { k: 'value'; t: Term } | { k: 'empty' } | { k: 'hole'; reason: string };
export interface CellRec {
  key: string; rule: string; at: number; tick: number; keyTerms: Term[]; op: string;
  value: CellVal; height: number; desc: string; members: CellMember[]; seals: CellSeal[];
}

/** THE STABLE ID OF A MEMBER: a function of the cell's rule, premise and key and of the member's identity (a Group's distinct
 *  projection tuple, a Best's distinct derivation), and of nothing a re-seal changes: not the tick, the position or the height
 *  (rust/rofl/src/store.rs `member_id`). */
export function memberId(c: CellRec, m: CellMember): string {
  const dedup = ['invertible', 'threshold', 'holistic'].includes(opClass(c.op as AggOp));
  const ident = dedup ? `(${m.proj.map(canonTerm).join(',')})` : m.prems.map(premText).sort().join('; ');
  return fnv64(`${c.rule}@${c.at}|${c.keyTerms.map(canonTerm).join(',')}|${ident}`);
}

/** `$cell(Rule, At, Tick, Key)` spelled as canonTerm spells that term. */
export function cellKeyText(rule: string, at: number, tick: number, key: Term[]): string {
  return `$cell(${rule},${at},${tick},${key.map((k) => `$cons(${canonTerm(k)},`).join('')}$nil${')'.repeat(key.length)})`;
}
export const cellValueText = (v: CellVal): string => (v.k === 'value' ? canonTerm(v.t) : v.k === 'empty' ? 'none' : `hole(${v.reason})`);

export interface Witness { ruleId: string; tick: number; prems: PremRef[]; }

/** WHAT THE FIRING OF LEAST HEIGHT IS READ FROM: a store's firings of a fact with their signatures, whether a record is base,
 *  and a sealed cell's height. */
export interface DerivationSource { firings(key: string): [string, Witness][]; base(key: string): boolean; cellHeight(key: string): number }

/** DERIVATION HEIGHT, Knuth's generalisation of Dijkstra over the firing graph reachable from `roots`: a base fact or one with no
 *  firing is 0, a firing 1 + its highest premise (a cell counts its own height, a negation and a builtin 0), a fact its LOWEST
 *  firing. A height is final when it leaves the queue, so a derivation resting on itself never lowers one. `memo` carries finished
 *  heights between calls; a fact that never became final is not in it. rust/rofl `Store::heights`. */
export function derivationHeights(src: DerivationSource, roots: string[], memo: Map<string, number>): void {
  const seen = new Set<string>(), order: string[] = [];
  const stack = roots.filter((f) => !memo.has(f));
  while (stack.length > 0) {
    const f = stack.pop()!;
    if (seen.has(f)) continue;
    seen.add(f);
    order.push(f);
    for (const [, w] of src.firings(f)) for (const p of w.prems) if (p.t === 'fact' && !memo.has(p.key) && !seen.has(p.key)) stack.push(p.key);
  }
  if (order.length === 0) return;
  const firings: { head: string; open: number; best: number }[] = [];
  const users = new Map<string, number[]>();
  const heap: [number, string][] = [];
  const push = (h: number, f: string): void => {
    heap.push([h, f]);
    for (let i = heap.length - 1; i > 0;) { const q = (i - 1) >> 1; if (heap[i][0] >= heap[q][0]) break; [heap[i], heap[q]] = [heap[q], heap[i]]; i = q; }
  };
  const pop = (): [number, string] | undefined => {
    const top = heap[0], last = heap.pop();
    if (heap.length > 0 && last !== undefined) {
      heap[0] = last;
      for (let i = 0;;) {
        const l = 2 * i + 1, r = l + 1;
        let m = i;
        if (l < heap.length && heap[l][0] < heap[m][0]) m = l;
        if (r < heap.length && heap[r][0] < heap[m][0]) m = r;
        if (m === i) break;
        [heap[i], heap[m]] = [heap[m], heap[i]];
        i = m;
      }
    }
    return top;
  };
  for (const f of order) {
    const ws = src.firings(f);
    if (src.base(f) || ws.length === 0) { push(0, f); continue; }
    for (const [, w] of ws) {
      let open = 0, best = 0;
      const idx = firings.length;
      for (const p of w.prems) {
        if (p.t === 'fact') {
          const hg = memo.get(p.key);
          if (hg !== undefined) best = Math.max(best, hg);
          else { open++; let u = users.get(p.key); if (!u) { u = []; users.set(p.key, u); } u.push(idx); }
        } else if (p.t === 'cell') best = Math.max(best, src.cellHeight(p.key));
      }
      firings.push({ head: f, open, best });
      if (open === 0) push(best + 1, f);
    }
  }
  for (let top = pop(); top !== undefined; top = pop()) {
    const [hgt, f] = top;
    if (memo.has(f)) continue;
    memo.set(f, hgt);
    const us = users.get(f);
    if (us) {
      users.delete(f);
      for (const i of us) {
        const fi = firings[i];
        fi.open--;
        fi.best = Math.max(fi.best, hgt);
        if (fi.open === 0 && !memo.has(fi.head)) push(fi.best + 1, fi.head);
      }
    }
  }
}

/** THE FIRINGS OF A FACT IN THE ORDER `why` SHOWS THEM: least derivation height first, then signature. A firing that rests on its own
 *  fact is higher than a direct one, so the first is acyclic whenever an acyclic derivation exists, and the shortest. A premise whose
 *  height never became final is the top. */
export function rankFirings(src: DerivationSource, key: string, memo: Map<string, number>): Witness[] {
  return rankWitnesses(src, src.firings(key), memo);
}

/** The same of any derivations, each with its signature. */
export function rankWitnesses(src: DerivationSource, ws: [string, Witness][], memo: Map<string, number>): Witness[] {
  if (ws.length < 2) return ws.map(([, w]) => w);
  derivationHeights(src, ws.flatMap(([, w]) => w.prems.flatMap((p) => (p.t === 'fact' ? [p.key] : []))), memo);
  const height = (w: Witness): number => {
    let h = 0;
    for (const p of w.prems) h = Math.max(h, p.t === 'fact' ? memo.get(p.key) ?? Infinity : p.t === 'cell' ? src.cellHeight(p.key) : 0);
    return h + 1;
  };
  return ws.map(([sig, w]): [number, string, Witness] => [height(w), sig, w])
    .sort((a, b) => (a[0] !== b[0] ? (a[0] < b[0] ? -1 : 1) : a[1] < b[1] ? -1 : a[1] > b[1] ? 1 : 0))
    .map((x) => x[2]);
}

/** A relation whose facts are lattice cells, registered by the engine when it prepares a program: its operation as a name, its
 *  algebra flags and the strategy they give, as `canonicalState` prints them (rust/rofl/src/store.rs `LatReg`). */
export interface LatReg { rel: string; op: string; alg: string; use: string }

/** THE STABLE ID OF A FIRING: a lattice contribution is a firing of a fact, named by what made it and nothing the evaluation's
 *  schedule decides: the rule, the tick and the premises it was bound to, sorted (rust/rofl/src/store.rs `firing_id`). */
export const firingId = (w: Witness): string => fnv64(`${w.ruleId}@${w.tick}|${w.prems.map(premText).sort().join('; ')}`);

/** What one tick's standing evaluation cost and was allowed. `partial` is the
 *  same answer `partialEval` gives about the last evaluation; `budget` and
 *  `steps` are what a replay needs in order to reproduce a past tick rather
 *  than approximate it. See `Store.evalLog`. */
export interface EvalRecord { budget: number; steps: number; partial: boolean; }

/** The identity of a fact, and the only one the store has. Every fact carries
 *  one, in `facts`, in a key run, and again in `witnesses` and `firings`, so
 *  what a key costs is paid per fact several times over.
 *
 *  WHY THE JOIN AND NOT A TEMPLATE. Concatenation — `a + b`, and a template
 *  with substitutions, which compiles to the same thing — does not write a
 *  string, it records the intent to write one: the result is a tree of the
 *  fragments, each fragment kept alive by it. A join is handed all the pieces
 *  at once, adds up their lengths, and writes the characters into one flat
 *  sequence. The text is identical either way; what differs is what stays
 *  reachable afterwards. Measured on 40000 arity-1 facts: 96 bytes per
 *  14-character key built by concatenation against 46 built by join, and
 *  332 -> 296 bytes per fact in the live store, the difference between the
 *  two being the keys a Map has already flattened to hash them. `.slice()`
 *  reads as a copy and is not one — it measured 100 bytes, no better than
 *  the tree it was meant to collapse. */
/** A premise as `canonicalState` spells it in a witness line. */
export const premText = (p: PremRef): string => p.t + ':' + (p.t === 'bi' ? p.desc : p.key);

/** Do two sets of records name the same keys? (Have the mean rounds stopped moving?) */
export function sameKeys(a: Map<string, unknown>, b: Map<string, unknown>): boolean {
  if (a.size !== b.size) return false;
  for (const k of a.keys()) if (!b.has(k)) return false;
  return true;
}

export function factKey(rel: string, persp: string, args: Term[]): string {
  return [rel, '[', persp, '](', args.map(canonTerm).join(','), ')'].join('');
}

/** The keys of one relation in one perspective. `canon` is canonically
 *  ordered; `arrived` holds keys that have not been absorbed into it yet.
 *
 *  WHY THE SPLIT (performance-invariants.md, I1). Inserting one key at a time
 *  into a sorted array is free at the end and a memmove of the tail anywhere
 *  else, so the cost of a fact is decided by the ORDER facts arrive in.
 *  Derived facts arrive in rule-firing order, which is never key order, so the
 *  engine used to pay the memmove on every fact of the layer it generates most
 *  of. Arrivals are appended instead, and the run is put back in order once,
 *  for a batch, by `absorb`.
 *
 *  Nothing outside this file may hold either array: every reader goes through
 *  `absorb` first, so the sortedness `relPersp`/`relAll` promise is a property
 *  of the READ, not of a boundary a caller has to remember to cross. */
interface KeyRun {
  canon: string[];
  arrived: string[];
  /** Keys of facts holding a non-ground argument. An argument index answers
   *  by canonical VALUE, and a stored variable unifies with values it is not
   *  equal to, so such a fact belongs to no bucket and to every answer. The
   *  public surface cannot assert one (`addClause` and `conclude` both demand
   *  groundness); `Store.add` can, so the case is carried rather than assumed
   *  away. Empty in every program in this repository. */
  loose: string[];
  /** Argument indexes, keyed by BINDING PATTERN — the bitmask of argument
   *  positions a premise had already bound when it asked. Null until some
   *  premise asks for one, and dropped whole by any removal. */
  byPat: Map<number, Map<string, FactRec[]>> | null;
  /** Keys added since the last fold into `byPat`. Only accumulated while
   *  `byPat` is live, so a store nobody indexes carries no cost at all. */
  staged: string[];
}

function newRun(): KeyRun {
  return { canon: [], arrived: [], loose: [], byPat: null, staged: [] };
}

/** How many facts one (relation, perspective) must hold before an argument
 *  index is worth building. Below it the scan an index replaces is shorter
 *  than the single pass that builds the index, and the fixpoint's own reads
 *  would pay for a structure they never amortise. */
const MIN_INDEXED = 16;

/** At most this many binding patterns per (relation, perspective); past it a
 *  premise is answered by a scan. A pattern is a property of the RULES, not
 *  of the data — the distinct sets of positions a program's premises arrive
 *  with — so this bound is generous in practice and it is what stops a
 *  wide relation asked in every mode from carrying 2^arity indexes. */
const MAX_PATTERNS = 8;

/** Join canonical argument renderings into one bucket signature. Each part
 *  carries its own length, so no separator can be forged by a term's own
 *  rendering: a signature names exactly one tuple of values, whatever the
 *  strings and atoms inside it contain. */
function joinSig(parts: string[]): string {
  if (parts.length === 1) return parts[0];
  // Collected and written once rather than accumulated with `+=`, for the
  // reason spelled out over `factKey`: a signature is retained as a bucket
  // key for as long as the index lives, so it is worth the flat form.
  const out: (string | number)[] = [];
  for (const p of parts) { out.push(p.length, ':', p); }
  return out.join('');
}

/** The bucket a fact belongs to under one binding pattern, or null when it
 *  belongs to none: the pattern names a position the fact does not have
 *  (a shorter fact, which the caller's arity check rejects anyway), or one
 *  holding a variable (which `loose` covers instead). */
function patSig(pos: number[], args: Term[]): string | null {
  const parts: string[] = [];
  for (const p of pos) {
    const a = args[p];
    if (a === undefined || !isGround(a)) return null;
    parts.push(canonTerm(a));
  }
  return joinSig(parts);
}

function bucketAdd(byVal: Map<string, FactRec[]>, pos: number[], rec: FactRec): void {
  const sig = patSig(pos, rec.args);
  if (sig === null) return;
  const bucket = byVal.get(sig);
  if (bucket) bucket.push(rec);
  else byVal.set(sig, [rec]);
}

/** The argument positions a pattern mask names, ascending. */
function maskPos(mask: number): number[] {
  const out: number[] = [];
  for (let i = 0; mask >>> i; i++) if ((mask >>> i) & 1) out.push(i);
  return out;
}

/** Every argument index of one run is dropped by any removal from it.
 *
 *  WHY DROP RATHER THAN UNPICK. Removals here are not one-offs: `clearDerived`
 *  and `advanceTick` take a whole layer at once, at an evaluation boundary,
 *  and a fixpoint that follows rebuilds each pattern in one pass over keys it
 *  is about to read anyway. Unpicking would have to find the key inside every
 *  bucket of every pattern, and a bucket that kept a dead key would answer a
 *  premise with a fact that is gone — a wrong candidate set, which no timing
 *  shows and every answer feels. */
function dropPatterns(run: KeyRun): void {
  run.byPat = null;
  if (run.staged.length > 0) run.staged.length = 0;
}

/** Above this many arrivals a linear merge beats inserting them one at a
 *  time. MEASURED on this machine, absorbing into a 64k run: one-at-a-time
 *  insertion moves tail elements with a native memmove, ~15× cheaper per
 *  element than the interpreted merge loop, so the merge only wins once a
 *  batch is large enough to amortise its full pass over the run. Below the
 *  threshold this is exactly what the store did before, which is why an
 *  access pattern that reads after every single write cannot regress. */
const MERGE_MIN = 24;

/** Put a run back in canonical order and return it. The one choke point:
 *  every read and every removal calls this before it looks at the keys. */
function absorb(run: KeyRun): string[] {
  const fresh = run.arrived;
  const m = fresh.length;
  if (m === 0) return run.canon;
  const old = run.canon;
  if (old.length === 0) {
    if (m > 1) fresh.sort();
    run.canon = fresh;
    run.arrived = [];   // `fresh` is the canonical order now; it is not reused
    return fresh;
  }
  // One arrival is the read-after-every-write pattern, and it must cost
  // exactly what the old one-at-a-time insertion cost — no sort, no batch
  // machinery, no allocation — or making the bulk case fast would have
  // bought it out of the pattern the engine's own reads produce.
  if (m === 1) {
    const k = fresh[0];
    fresh.length = 0;
    if (old[old.length - 1] < k) old.push(k);
    else old.splice(lowerBound(old, k), 0, k);
    return old;
  }
  fresh.sort();
  // the ascending case: arrivals all follow what is already there
  if (old[old.length - 1] < fresh[0]) {
    for (const k of fresh) old.push(k);
    fresh.length = 0;
    return old;
  }
  if (m < MERGE_MIN) {
    for (const k of fresh) old.splice(lowerBound(old, k), 0, k);
    fresh.length = 0;
    return old;
  }
  const out = new Array<string>(old.length + m);
  let i = 0, j = 0, o = 0;
  while (i < old.length && j < m) out[o++] = old[i] < fresh[j] ? old[i++] : fresh[j++];
  while (i < old.length) out[o++] = old[i++];
  while (j < m) out[o++] = fresh[j++];
  fresh.length = 0;
  run.canon = out;
  return out;
}

/** First position in a sorted array whose key is not less than `key`. */
function lowerBound(arr: string[], key: string): number {
  let lo = 0, hi = arr.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (arr[mid] < key) lo = mid + 1; else hi = mid;
  }
  return lo;
}

/** THE STORAGE PORT. Everything the kernel asks of a fact store, and nothing
 *  about how one is built. `Store` below is the reference implementation and
 *  the default; an adapter over a third-party engine lives OUTSIDE `src/`, so
 *  the kernel keeps the zero-dependency property that is its whole occupied
 *  cell. Which implementation is in play is the mode: constructing `Store` is
 *  `memory`, constructing an adapter is `external`. The flag itself lives with
 *  the adapters, because a kernel file may not hold identifier-shaped strings
 *  outside the documented vocabulary (scripts/kernel_grep.ts).
 *
 *  THE CONFORMANCE ORACLE IS THIS FILE. `Store` is the reference, so an
 *  adapter is correct exactly when it produces a byte-identical
 *  `canonicalState()` on the same program. Four properties that oracle rests
 *  on, each a consequence of the kernel's determinism rather than of taste:
 *
 *   1. `relPersp` and `relAll` answer in canonical KEY order. `canonicalState`
 *      and every golden capture rest on it.
 *   2. `allFacts` answers in ARRIVAL order, which is what the in-memory Map
 *      gives and what `assumptionOf` in the evaluator reads. An adapter needs
 *      a sequence column to reproduce it; sorting there is a silent
 *      divergence, not a tidier answer.
 *   3. `argMatches` may answer in ANY order and may over-answer: its one
 *      consumer unifies over the candidates and totally sorts what survives
 *      (see `matchPremise`). It may NOT under-answer.
 *   4. `clone` is a fork, not a view: writes to one must not reach the other,
 *      and it answers `allFacts` in the ORIGINAL's arrival order. Decided
 *      2026-09-07: the order is not part of the language's meaning — reversing
 *      it globally moves no fixpoint, no canonical state and no golden byte —
 *      so the reference preserves rather than sorts, which is also the
 *      cheapest thing any adapter can do.
 *
 *  NOT IN THE PORT, deliberately: `facts`, `witnesses` and `firings`. They are
 *  the in-memory store's own tables, and every kernel read of them has moved
 *  to the accessors below — so an adapter is free to have no such map at all.
 *  Two tests still reach for them through the concrete `Store`, which is why
 *  the fields remain public THERE and absent HERE.
 */
export interface FactStore {
  tick: number;
  dirty: boolean;
  partialEval: boolean;
  tickLog: string[];
  evalLog: Map<number, EvalRecord>;
  derivedKeys: Map<string, string>;
  derivedSchedule: string;

  add(rel: string, persp: string, args: Term[],
      opts: { scope: Scope; base: boolean; frozen?: boolean }): boolean;
  has(key: string): boolean;
  get(key: string): FactRec | undefined;
  remove(key: string): boolean;
  relPersp(rel: string, persp: string): FactRec[];
  relAll(rel: string): FactRec[];
  indexed(rel: string, persp: string | null): boolean;
  argMatches(rel: string, persp: string | null, arity: number,
             pos: number[], vals: string[]): FactRec[] | null;
  perspectivesOf(rel: string): string[];
  relCount(rel: string): number;
  clearDerived(keep?: (rec: FactRec) => boolean, rowOf?: (rec: FactRec, w: Witness) => string): void;
  support(key: string, sig: string, w: Witness): boolean;
  supportCount(key: string): number;
  witnessesOf(key: string): Witness[];
  /** The sealed aggregate cell of this key, if the store holds one (src/aggeval.ts). */
  cellOf(key: string): CellRec | undefined;
  noteEval(budget: number, steps: number, partial: boolean): void;
  evalOf(tick: number): EvalRecord | undefined;
  advanceTick(staged: { rel: string; persp: string; args: Term[] }[],
              keepFrozen?: (rec: FactRec) => boolean): void;
  canonicalState(): string;
  snapshot(): string;
  clone(): FactStore;

  /** The sealed surface: what the five direct field accesses used to be. */
  allFactKeys(): string[];
  allFacts(): FactRec[];
  factCount(): number;
  witnessOf(key: string, memo?: Map<string, number>): Witness | undefined;
  /** Every firing of a fact in the order `witnessOf` ranks them. */
  firingsRanked(key: string, memo?: Map<string, number>): Witness[];
  /** Any derivations, each with its signature, in that order. */
  ranked(ws: [string, Witness][], memo: Map<string, number>): Witness[];
  /** The other firings that staged a fact at the tick before. */
  stagedMore: Map<string, Witness[]>;
  allWitnesses(): Map<string, Witness>;
}

/** The last `Store.version` given out: no two states of any store share one. */
let VERSION = 0;

export class Store implements FactStore {
  tick = 0;
  /** A number no other state of any store has had: it moves whenever a fact comes or goes, save a provenance row coming and where the engine
   *  puts an answer it unfolded at a call. A table of answers found while it stood answers again while it stands (`AggEval.demandDone`). */
  version = 0;
  bump(): void { this.version = ++VERSION; }
  facts = new Map<string, FactRec>();
  firings = new Map<string, Map<string, Witness>>(); // fact key -> firing signature -> witness
  /** The other firings that staged a fact at the tick before: `why all` lists them after the one the fact is kept by. */
  stagedMore = new Map<string, Witness[]>();
  tickLog: string[] = [];
  /** The relations whose facts are lattice cells (set by the engine's `prepare`). */
  latRegs: LatReg[] = [];
  /** The rules whose cells are a counting tag's: their cells carry the `tag` flag (rust/rofl/src/store.rs `tag_rules`). */
  tagRules = new Set<string>();
  /** The hole rows the evaluation of this tick wrote (rust/rofl/src/store.rs `eval_holes`): a hole is a base, frozen row, which
   *  `clearDerived` keeps, so an evaluation of the same tick again would keep the ones the world no longer earns. They go when the
   *  next evaluation starts, and stay for good once the tick ends. */
  evalHoles: string[] = [];
  dropEvalHoles(): void {
    const keys = this.evalHoles.filter((k) => this.facts.has(k));
    this.evalHoles = [];
    this.removeMany(keys);
  }
  dirty = true;          // derived layer out of date w.r.t. base facts
  partialEval = false;   // last evaluation hit its budget

  /** What each tick's STANDING evaluation ran under, by tick.
   *
   *  WHY HERE. `partialEval` is where a reader already looks to ask "did this
   *  evaluation finish", and it answers with a boolean about the last one
   *  only. A past tick is reconstructable exactly — same program, same dated
   *  inputs, bit-identical fixpoint (docs/time-and-continuity.md, "Past
   *  states: stored, or reconstructed") — but ONLY if the replay is given the
   *  same budget: a tick cut short at 100_000 steps and replayed at 500_000
   *  derives more, and the replay disagrees with history while claiming to be
   *  it. So the number sits beside the boolean it completes, and carries the
   *  step count with it, which is what distinguishes a tick that stopped
   *  because it was finished from one that stopped because it ran out.
   *
   *  It is deliberately NOT in `canonicalState`: two stores agreeing on every
   *  fact and every witness must compare equal whatever their fixpoints cost
   *  to compute, which is the determinism claim `examples/oops` rests on. It
   *  IS in `snapshot`, because a replay starts from one.
   *
   *  No retention policy trims this. It is three numbers per tick against
   *  the ~2000 provenance facts per tick a policy exists to drop, and it is
   *  precisely what lets the dropped ones be rebuilt. */
  evalLog = new Map<number, EvalRecord>();

  /** Per-relation fingerprint of the inputs the last evaluation derived that
   *  relation from. The evaluator writes it and reads it back; the store only
   *  carries it, and drops it whenever the clock moves. Deliberately NOT part
   *  of `snapshot`: a restored store starts cold and recomputes. */
  derivedKeys = new Map<string, string>();

  /** The stratum table the last evaluation actually ran under, serialized.
   *  It is an input to every derivation and it is in NO relation's dependency
   *  cone: the kernel reads `stratum/2` to order its negation phases, and no
   *  rule reads it at all. Reuse is only sound while it holds still. */
  derivedSchedule = '';

  private idx = new Map<string, Map<string, KeyRun>>(); // rel -> persp -> keys

  /** The aggregate cells (src/aggeval.ts), by key text. */
  cells = new Map<string, CellRec>();
  cellOf(key: string): CellRec | undefined { return this.cells.get(key); }
  /** Records a lattice superseded and whose firings are kept as the cell's
   *  history (`retireKeepingFirings`), by key: dead, and still cited. */
  ghosts = new Map<string, FactRec>();
  /** Every record removed, by key, while `keepDead` is set: the aggregate
   *  evaluator (src/aggeval.ts) reads a withdrawn fact's record as the Rust
   *  store reads a dead id's. */
  keepDead = false;
  dead = new Map<string, FactRec>();

  /** Add a fact. Returns true if it was new. */
  add(rel: string, persp: string, args: Term[], opts: { scope: Scope; base: boolean; frozen?: boolean }): boolean {
    const key = factKey(rel, persp, args);
    const existing = this.facts.get(key);
    if (existing) {
      // base assertion wins over an earlier derived copy
      if (opts.base && !existing.base) existing.base = true;
      return false;
    }
    // a superseded lattice value's history ends when its key comes back
    if (this.ghosts.size > 0 && this.ghosts.delete(key)) this.firings.delete(key);
    this.facts.set(key, { key, rel, persp, args, scope: opts.scope, base: opts.base, frozen: opts.frozen ?? false });
    // a provenance row is written when a world settles it, sooner or later; no answer reads it
    if (!persp.startsWith('$') || rel !== 'derived_by') this.bump();
    let byP = this.idx.get(rel);
    if (!byP) { byP = new Map(); this.idx.set(rel, byP); }
    let run = byP.get(persp);
    if (!run) { run = newRun(); byP.set(persp, run); }
    // `facts` already rejected the duplicate, so this key is not in the run:
    // append, and let the next read pay for putting the batch back in order
    run.arrived.push(key);
    if (!args.every(isGround)) run.loose.push(key);
    else if (run.byPat) run.staged.push(key);
    return true;
  }

  has(key: string): boolean { return this.facts.has(key); }
  get(key: string): FactRec | undefined { return this.facts.get(key); }

  remove(key: string): boolean {
    const rec = this.facts.get(key);
    if (!rec) return false;
    if (this.keepDead) this.dead.set(key, rec);
    this.facts.delete(key);
    this.firings.delete(key);
    this.stagedMore.delete(key);
    this.bump();
    const run = this.idx.get(rec.rel)?.get(rec.persp);
    if (run) {
      const arr = absorb(run);
      const i = lowerBound(arr, key);
      if (arr[i] === key) arr.splice(i, 1);
      dropPatterns(run);
      if (run.loose.length > 0) {
        const at = run.loose.indexOf(key);
        if (at >= 0) run.loose.splice(at, 1);
      }
    }
    return true;
  }

  /** Mark a record dead and KEEP its firings: a lattice value another one
   *  improved on is no answer, and it is how the value that replaced it was
   *  reached (rust/rofl `retire_keeping_firings`). */
  retireKeepingFirings(key: string): void {
    const rec = this.facts.get(key);
    if (!rec) return;
    const sigs = this.firings.get(key);
    this.remove(key);
    if (sigs) { this.firings.set(key, sigs); this.ghosts.set(key, rec); }
  }

  /** The record of a key, live or kept as a ghost. */
  recAny(key: string): FactRec | undefined { return this.facts.get(key) ?? this.ghosts.get(key) ?? this.dead.get(key); }

  /** Every firing of a fact, oldest first (insertion order). */
  firingList(key: string): Witness[] {
    const sigs = this.firings.get(key);
    return sigs ? [...sigs.values()] : [];
  }

  /** Drop every firing of a fact, live or ghost. */
  dropFirings(key: string): void {
    this.firings.delete(key);
    if (!this.facts.has(key)) this.ghosts.delete(key);
  }

  /** Remove one firing, named by its signature. True if it was there. */
  removeFiring(key: string, sig: string): boolean {
    const sigs = this.firings.get(key);
    if (!sigs || !sigs.delete(sig)) return false;
    if (sigs.size === 0) { this.firings.delete(key); if (!this.facts.has(key)) this.ghosts.delete(key); }
    return true;
  }

  /** Add a cell; a key already sealed is a defect. */
  addCell(c: CellRec): void {
    if (this.cells.has(c.key)) throw new Error(`the cell ${c.key} is sealed twice`);
    this.cells.set(c.key, c);
  }

  /** Cells in key order, each with the cell before it in that order whose
   *  members it shares, if any: what is stored once is written once. */
  cellsInOrder(): [CellRec, CellRec | null][] {
    const first = new Map<CellMember[], CellRec>();
    return [...this.cells.values()].sort((a, b) => (a.key < b.key ? -1 : a.key > b.key ? 1 : 0)).map((c) => {
      if (c.members.length === 0) return [c, null];
      const f = first.get(c.members);
      if (f === undefined) { first.set(c.members, c); return [c, null]; }
      return [c, f];
    });
  }

  /** Drop every cell no firing cites. */
  gcCells(): void {
    if (this.cells.size === 0) return;
    const live = new Set<string>();
    for (const ws of [...this.firings.values(), ...this.stagedMore.values()]) for (const w of ws.values()) for (const p of w.prems) if (p.t === 'cell') live.add(p.key);
    for (const k of [...this.cells.keys()]) if (!live.has(k)) this.cells.delete(k);
  }

  /** Drop many facts in one pass. The mirror image of `add`: a whole derived
   *  layer leaves in the same non-key order it arrived in, and removing it a
   *  key at a time is the same memmove per fact that `add` no longer pays. */
  removeMany(keys: string[]): void {
    if (keys.length === 0) return;
    const gone = new Set<string>();
    const touched = new Map<string, Set<string>>();  // rel -> perspectives
    for (const key of keys) {
      const rec = this.facts.get(key);
      if (!rec) continue;
      if (this.keepDead) this.dead.set(key, rec);
      this.facts.delete(key);
      this.firings.delete(key);
      this.stagedMore.delete(key);
      this.bump();
      gone.add(key);
      let ps = touched.get(rec.rel);
      if (!ps) { ps = new Set(); touched.set(rec.rel, ps); }
      ps.add(rec.persp);
    }
    const stays = (k: string) => !gone.has(k);
    for (const [rel, ps] of touched) {
      const byP = this.idx.get(rel);
      if (!byP) continue;
      for (const p of ps) {
        const run = byP.get(p);
        if (!run) continue;
        // both halves keep their order under a filter, so neither needs a merge
        run.canon = run.canon.filter(stays);
        if (run.arrived.length > 0) run.arrived = run.arrived.filter(stays);
        dropPatterns(run);
        if (run.loose.length > 0) run.loose = run.loose.filter(stays);
      }
    }
  }

  /** All facts of a relation in one perspective, canonically sorted. */
  relPersp(rel: string, persp: string): FactRec[] {
    const run = this.idx.get(rel)?.get(persp);
    if (!run) return [];
    const arr = absorb(run);
    if (arr.length === 0) return [];
    return arr.map((k) => this.facts.get(k)!).filter(Boolean);
  }

  /** All facts of a relation across perspectives, canonically sorted. */
  relAll(rel: string): FactRec[] {
    const byP = this.idx.get(rel);
    if (!byP) return [];
    const persps = [...byP.keys()].sort();
    const out: FactRec[] = [];
    // ONE FACT AT A TIME, and it is not style. `out.push(...arr)` passes every
    // element as an ARGUMENT, so a relation big enough overflows the call stack
    // — measured TWICE, on two branches, from two directions. 2026-09-07 on
    // `edb`, which carries a row per declared table and per asserted base
    // relation; and 2026-09-09 the moment a 64-file world of eslint/lib was
    // asked for. Both times: `RangeError: Maximum call stack size exceeded`
    // raised from this line by a caller that had merely asked what the store
    // holds. A spread over an unbounded array is a size limit nobody declared,
    // and two independent worlds finding the same one is the argument for the
    // loop rather than for a bigger threshold.
    for (const p of persps) for (const f of this.relPersp(rel, p)) out.push(f);
    return out;
  }

  /** Whether an argument index stands, or is worth building, for a relation.
   *
   *  Asked BEFORE the canonical probe values are rendered, because rendering
   *  them is work a relation too small to index would never repay — and a
   *  program can carry hundreds of small relations (examples/wtf/ carries
   *  193) that a premise reaches on every round. */
  indexed(rel: string, persp: string | null): boolean {
    const byP = this.idx.get(rel);
    if (!byP) return false;
    if (persp !== null) {
      const run = byP.get(persp);
      return !!run && (run.byPat !== null || run.canon.length + run.arrived.length >= MIN_INDEXED);
    }
    let n = 0;
    for (const run of byP.values()) {
      if (run.byPat) return true;
      n += run.canon.length + run.arrived.length;
    }
    return n >= MIN_INDEXED;
  }

  /** Facts of a relation that CAN match a premise whose arguments at the
   *  positions `pos` (ascending, all below `arity`) resolve to the canonical
   *  values `vals`. Null means the store declines and the caller must scan.
   *
   *  This is an ADDITION to the `(relation, perspective)` index, never a
   *  replacement: `relPersp`/`relAll` keep answering in canonical key order
   *  and everything that rests on that — `canonicalState`, the golden
   *  captures, witness ordering — is untouched. What comes back here is a
   *  candidate SUPERSET in no promised order, because its only consumer
   *  unifies over it and sorts what survives.
   *
   *  Superset, precisely: a stored fact whose argument at an indexed position
   *  is ground can only unify with a ground probe value it is EQUAL to, and
   *  equal ground terms have equal canonical renderings. Facts that are not
   *  ground there are in `loose` and are returned by every probe. */
  argMatches(rel: string, persp: string | null, arity: number,
             pos: number[], vals: string[]): FactRec[] | null {
    if (pos.length === 0) return null;
    const byP = this.idx.get(rel);
    if (!byP) return [];
    if (persp === null) {
      // an open perspective reads across all of them; a relation may be
      // indexed in one and too small in the next, so each answers for itself
      const out: FactRec[] = [];
      for (const p of [...byP.keys()].sort()) {
        const part = this.argMatches(rel, p, arity, pos, vals);
        // ONE AT A TIME, for the reason `relAll` carries: `relPersp` answers
        // with a WHOLE relation and a spread passes every element as an
        // argument. Swept 2026-09-09 over the kernel: ten sites spread into a
        // push, and this is one of the two bounded by DATA rather than by the
        // size of the program — the others carry rules, reachable relations,
        // diagnostics or an explanation depth, which are thousands and not
        // millions. Only the data-bounded ones were changed; widening a repair
        // past its measured boundary is how a fix becomes a habit.
        const src = part === null ? this.relPersp(rel, p) : part;
        for (const f of src) out.push(f);
      }
      return out;
    }
    const run = byP.get(persp);
    if (!run) return [];

    // Every argument bound: the premise names at most one fact and the fact
    // map already answers by key. Building a hash over all arguments would
    // only rebuild the map that is standing there.
    if (pos.length === arity) {
      const rec = this.facts.get(`${rel}[${persp}](${vals.join(',')})`);
      if (run.loose.length === 0) return rec ? [rec] : [];
      const out = rec ? [rec] : [];
      for (const k of run.loose) {
        const r = this.facts.get(k);
        if (r && r !== rec) out.push(r);
      }
      return out;
    }

    let mask = 0;
    for (const p of pos) {
      if (p > 30) return null;   // a pattern is a bitmask; wider is a scan
      mask |= 1 << p;
    }
    let byPat = run.byPat;
    if (!byPat) {
      if (run.canon.length + run.arrived.length < MIN_INDEXED) return null;
      byPat = new Map();
      run.byPat = byPat;
    }
    const known = byPat.get(mask);
    let byVal: Map<string, FactRec[]>;
    if (known) {
      byVal = known;
      this.foldStaged(run);
    } else {
      if (byPat.size >= MAX_PATTERNS) return null;
      this.foldStaged(run);
      byVal = new Map();
      // built off the canonical run, so a fresh index's buckets are in key
      // order — one less way for two runs of the same program to differ
      for (const k of absorb(run)) {
        const rec = this.facts.get(k);
        if (rec) bucketAdd(byVal, pos, rec);
      }
      byPat.set(mask, byVal);
    }
    const hit = byVal.get(joinSig(vals));
    if (!hit) {
      if (run.loose.length === 0) return [];
      return run.loose.map((k) => this.facts.get(k)!).filter(Boolean);
    }
    const out = hit.slice();
    if (run.loose.length > 0) {
      for (const k of run.loose) { const r = this.facts.get(k); if (r) out.push(r); }
    }
    return out;
  }

  /** Bring every live pattern of one run up to date with the facts added
   *  since the last fold. Patterns are folded outside the arrivals so a mask
   *  is decoded once per batch rather than once per fact. */
  private foldStaged(run: KeyRun): void {
    const st = run.staged;
    if (st.length === 0 || !run.byPat) return;
    for (const [mask, byVal] of run.byPat) {
      const pos = maskPos(mask);
      for (const k of st) {
        const rec = this.facts.get(k);
        if (rec) bucketAdd(byVal, pos, rec);
      }
    }
    st.length = 0;
  }

  perspectivesOf(rel: string): string[] {
    const byP = this.idx.get(rel);
    return byP ? [...byP.keys()].sort() : [];
  }

  relCount(rel: string): number {
    let n = 0;
    const byP = this.idx.get(rel);
    // a count is order-blind, so it is the one read that never absorbs
    if (byP) for (const run of byP.values()) n += run.canon.length + run.arrived.length;
    return n;
  }

  /** Drop the derived (non-base, non-frozen) layer before re-evaluation.
   *  `keep` names records the caller has proved a re-derivation would produce
   *  identically; everything it does not name goes, as before. `rowOf` names
   *  the key of the provenance row a firing was recorded with. */
  clearDerived(keep?: (rec: FactRec) => boolean, rowOf?: (rec: FactRec, w: Witness) => string): void {
    const toDrop: string[] = [];
    for (const rec of this.facts.values()) {
      if (!rec.base && !rec.frozen && !(keep && keep(rec))) toDrop.push(rec.key);
    }
    this.removeMany(toDrop);
    // AND THIS TICK'S FIRINGS ON A FACT THAT STAYS, unless their provenance
    // row stays too. A base fact a rule also derives keeps its record, but its
    // `derived_by` row goes with the layer; a firing left behind made the
    // re-derivation "not new", so the row never came back, and when a premise
    // went with the layer the firing cited a fact that no longer held. A
    // firing and its row arrive together (`conclude`) and go together; a row
    // frozen at the tick boundary keeps its firing.
    // f_clear_derived_left_this_ticks_firings_on_the_facts_it_kept
    for (const [key, sigs] of this.firings) {
      const rec = this.facts.get(key);
      if (rec && keep && keep(rec)) continue;
      // a ghost's firings of this tick go too: no row of them stands
      for (const [sig, w] of sigs) {
        if (w.tick === this.tick && !(rec && rowOf && this.facts.has(rowOf(rec, w)))) sigs.delete(sig);
      }
      if (sigs.size === 0) { this.firings.delete(key); this.ghosts.delete(key); }
    }
    this.gcCells();
    // AND THE STORE IS NOW DIRTY, which it was not until 2026-09-09. `ensure`
    // returns immediately on a clean store (src/api.ts:620), so a caller that
    // dropped the derived layer and asked for it back got `{partial: false}`
    // and a world of base facts — the derived layer gone, the call a no-op, and
    // nothing said. `advanceTick` sets the flag and `restore` sets it; this was
    // the one place that dropped facts without it.
    //
    // Safe inside an evaluation: every internal caller (`AggEval.clearDerived`)
    // runs before that evaluation's own
    // `dirty = false`, so the flag it sets here is cleared by the run that set
    // it. Found by an instrument that returned the expected shape while
    // measuring nothing — see
    // f_clear_derived_does_not_dirty_the_store_so_the_next_evaluate_is_a_no_op.
    this.dirty = true;
    // AND THE REUSE FINGERPRINTS ARE NOW LIES. `derivedKeys` maps a relation to
    // the fingerprint of the cone that produced it, and `planReuse`
    // (src/reuse.ts) reads it as "this relation is already served, do not
    // run its rules". Dropping the layer without dropping the map leaves the
    // claim standing over facts that are gone, so the next evaluation skips
    // exactly the rules whose output was just deleted — which is the SECOND
    // layer of the same no-op: with `reuse` off the re-evaluation worked and
    // with it on the relation stayed empty. `advanceTick` already clears this
    // for the same reason; this was the other place that drops facts.
    this.derivedKeys.clear();
    this.partialEval = false;
  }

  /** Record a firing supporting a fact. Returns true if this signature was new.
   *
   *  THERE IS NO STORED CANONICAL PICK, and that is the whole of this change.
   *  Until 2026-09-07 this also kept `witnesses.set(key, w)` for the FIRST
   *  firing to arrive, and that one line was the only place in the kernel
   *  where the evaluation's SCHEDULE reached the record. Measured by the
   *  order-dependence census (`scanners/order_census.ts`): across thirteen
   *  order mutants over nine worlds, the fact set and the firing set are
   *  byte-identical every time and only that pick moves. So the support
   *  hypergraph is a function of the data and the choice among its edges was
   *  a function of the run.
   *
   *  `witnessOf` now takes the LEAST signature instead, which is a function of
   *  the data as well, so the whole record is. Nothing is discarded either
   *  way: every firing was already kept here and still is. What changes is
   *  which of them `why` renders by default. */
  support(key: string, sig: string, w: Witness): boolean {
    let sigs = this.firings.get(key);
    if (!sigs) { sigs = new Map(); this.firings.set(key, sigs); }
    if (sigs.has(sig)) return false;
    sigs.set(sig, w);
    return true;
  }

  supportCount(key: string): number { return this.firings.get(key)?.size ?? 0; }

  /** Every witness supporting a fact, ordered by firing signature — the
   *  hypergraph edges into `key`. Order never depends on insertion. */
  witnessesOf(key: string): Witness[] {
    const sigs = this.firings.get(key);
    if (!sigs) return [];
    return [...sigs.keys()].sort().map((s) => sigs.get(s)!);
  }

  /** Record what the evaluation standing at the current tick ran under. A
   *  later evaluation of the same tick replaces it: the last one is the one
   *  that produced the state a replay has to reproduce. */
  noteEval(budget: number, steps: number, partial: boolean): void {
    this.evalLog.set(this.tick, { budget, steps, partial });
  }

  evalOf(tick: number): EvalRecord | undefined { return this.evalLog.get(tick); }

  /** End the current tick: freeze provenance, drop tick-scoped facts,
   *  install the staged next-tick base facts, advance the clock.
   *
   *  `keepFrozen`, when given, is asked about every record on the frozen
   *  layer — including records frozen by EARLIER ticks, so that one can age
   *  out — and everything it rejects is dropped instead of kept. Without it
   *  nothing is dropped, which is what this has always done. The store knows
   *  what none of those records mean: the policy is the caller's, and it
   *  lives in `src/api.ts` beside the evaluator predicate it depends on. */
  advanceTick(staged: { rel: string; persp: string; args: Term[] }[],
              keepFrozen?: (rec: FactRec) => boolean): void {
    this.evalHoles = [];
    this.stagedMore.clear();
    // a superseded lattice value's history ends with its tick
    for (const k of this.ghosts.keys()) this.firings.delete(k);
    this.ghosts.clear();
    const stale: string[] = [];
    for (const rec of this.facts.values()) {
      if (rec.base || rec.scope !== 'timeless') continue;
      if (keepFrozen && !keepFrozen(rec)) { stale.push(rec.key); continue; }
      rec.frozen = true;
    }
    const toDrop: string[] = [];
    for (const rec of this.facts.values()) if (rec.scope === 'tick') toDrop.push(rec.key);
    // A FACT STAGED AGAIN holds at the next tick for what staged it now, and
    // for nothing it was staged or derived by before: its firings go with the
    // tick, and the caller gives it the new one
    // (f_a_plain_staged_firing_is_explained_in_the_tick_it_arrived_in).
    this.removeMany(toDrop);
    // A separate batch, and disjoint from the one above: nothing on the frozen
    // layer is tick-scoped, so no staged fact's witness is at risk here.
    if (stale.length > 0) this.removeMany(stale);
    this.tick++;
    for (const f of staged) this.add(f.rel, f.persp, f.args, { scope: 'tick', base: true });
    this.dirty = true;
    // Every derived fact just dropped, and every witness the next evaluation
    // writes carries the new clock. Nothing derived survives a tick boundary,
    // so nothing about the previous tick may be reused across one.
    this.derivedKeys.clear();
    this.derivedSchedule = '';
  }

  /** Every fact key, canonically sorted. What `[...facts.keys()].sort()` was
   *  at three call sites, and the same string-by-string order, so nothing
   *  that rested on it moves. */
  allFactKeys(): string[] { return [...this.facts.keys()].sort(); }

  /** Every fact record, in ARRIVAL order — the order a Map hands back, which
   *  is what the evaluator's assumption pass has always seen. Deliberately
   *  NOT sorted: sorting here would be a behaviour change disguised as a
   *  tidy-up, and it is the property an adapter is most likely to lose. */
  allFacts(): FactRec[] { return [...this.facts.values()]; }

  factCount(): number { return this.facts.size; }

  private get source(): DerivationSource {
    return {
      firings: (k) => [...(this.firings.get(k) ?? [])],
      base: (k) => this.recAny(k)?.base === true,
      cellHeight: (k) => this.cells.get(k)!.height,
    };
  }

  /** The canonical witness: the firing of least derivation height, ties by
   *  signature (`rankFirings`). `memo` carries the heights between calls, for
   *  a caller that asks for many facts. A fact has 1.0 to 1.9 firings across
   *  this repository's programs, and one is returned as it stands. */
  witnessOf(key: string, memo: Map<string, number> = new Map()): Witness | undefined {
    const sigs = this.firings.get(key);
    if (sigs === undefined || sigs.size === 0) return undefined;
    if (sigs.size === 1) return sigs.values().next().value;
    return this.firingsRanked(key, memo)[0];
  }

  /** Every firing of a fact, the one `witnessOf` returns first. */
  firingsRanked(key: string, memo: Map<string, number> = new Map()): Witness[] {
    return rankFirings(this.source, key, memo);
  }

  ranked(ws: [string, Witness][], memo: Map<string, number>): Witness[] { return rankWitnesses(this.source, ws, memo); }

  /** A detached copy of the whole witness table. A copy rather than the map
   *  itself, because the caller keeps it across a `clearDerived` that empties
   *  the live one. */
  allWitnesses(): Map<string, Witness> {
    const out = new Map<string, Witness>();
    const memo = new Map<string, number>();
    for (const key of this.firings.keys()) {
      const w = this.witnessOf(key, memo);
      if (w !== undefined) out.set(key, w);
    }
    return out;
  }

  /** Canonical serialization of everything an observer can distinguish. */
  canonicalState(): string {
    const keys = [...this.facts.keys()].sort();
    const lines: string[] = [`tick ${this.tick}`];
    for (const k of keys) {
      const r = this.facts.get(k)!;
      lines.push(`${k} ${r.scope} ${r.base ? 'base' : 'drv'}${r.frozen ? ' frozen' : ''} support=${this.supportCount(k)}`);
    }
    const wkeys = [...this.firings.keys()].sort();
    const memo = new Map<string, number>();
    for (const k of wkeys) {
      const w = this.witnessOf(k, memo)!;
      // SORTED, for the same reason the fact list is: order never depends on
      // insertion. A body's premises are solved in whatever order the planner
      // chose, and the semantics does not fix that choice — two engines that
      // agree on every fact and on this witness's rule, tick and premise SET
      // are one language, and a rendering that prints the sequence makes them
      // look like two. Measured: `drip` differed on exactly this, in two
      // witnesses of 9439 lines, with every fact line identical.
      const prems = w.prems.map(premText).sort();
      lines.push(`wit ${k} <- ${w.ruleId}@${w.tick} [${prems.join('; ')}]`);
    }
    // THE CELLS, after the witnesses and only when there are any, so a state
    // without an aggregate is byte for byte what it was
    for (const [c, like] of this.cellsInOrder()) {
      lines.push(`cell ${c.key} ${c.op} = ${cellValueText(c.value)} h=${c.height} tick=${c.tick} sealed=[${c.seals.map((x) => `${x.rel}@${x.round}`).join(', ')}] alg=${algText(c.op as AggOp)}${this.tagRules.has(c.rule) ? ',tag' : ''} use=${algStrategy(c.op as AggOp)}`);
      if (like) { lines.push(`mem ${c.key} = ${like.key}`); continue; }
      c.members.forEach((m, i) => {
        lines.push(`mem ${c.key} #${i + 1} id=${memberId(c, m)} (${m.proj.map(canonTerm).join(',')}) h=${m.height} [${m.prems.map(premText).sort().join('; ')}]${m.others.map((o) => ` alt [${o.map(premText).sort().join('; ')}]`).join('')}`);
      });
    }
    lines.push(...this.latticeLines());
    lines.push(...this.tickLog);
    return lines.join('\n');
  }

  /** The `lat` line of each registered relation and the `fir` line of each firing of its facts, live or superseded, in canonical order. */
  private latticeLines(): string[] {
    if (this.latRegs.length === 0) return [];
    const regs = [...this.latRegs].sort((a, b) => (a.rel < b.rel ? -1 : a.rel > b.rel ? 1 : 0));
    const out = regs.map((r) => `lat ${r.rel} ${r.op} alg=${r.alg} use=${r.use}`);
    const rels = new Set(regs.map((r) => r.rel));
    const rows: [string, string, string][] = [];
    for (const [key, sigs] of this.firings) {
      const live = this.facts.get(key);
      const rec = live ?? this.ghosts.get(key);
      if (rec === undefined || !rels.has(rec.rel)) continue;
      for (const w of sigs.values()) {
        const id = firingId(w);
        rows.push([key, id, `fir ${key} id=${id} ${w.ruleId}@${w.tick} [${w.prems.map(premText).sort().join('; ')}] ${live ? 'live' : 'superseded'}`]);
      }
    }
    rows.sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : a[1] < b[1] ? -1 : a[1] > b[1] ? 1 : 0));
    return [...out, ...rows.map((r) => r[2])];
  }

  snapshot(): string {
    const facts = [...this.facts.keys()].sort().map((k) => {
      const r = this.facts.get(k)!;
      return { rel: r.rel, persp: r.persp, args: r.args.map(termToJson), scope: r.scope, base: r.base, frozen: r.frozen };
    });
    // The `wits` block is kept in the format and DERIVED on the way out --
    // `firings` below carries every signature, so it is the source and this is
    // a rendering of it. `restore` ignores it for the same reason.
    const memo = new Map<string, number>();
    const wits = [...this.firings.keys()].sort().map((k) => {
      const w = this.witnessOf(k, memo)!;
      return { key: k, ruleId: w.ruleId, tick: w.tick, prems: w.prems };
    });
    const firings = [...this.firings.keys()].sort().map((k) => {
      const sigs = this.firings.get(k)!;
      return {
        key: k,
        sup: [...sigs.keys()].sort().map((sig) => {
          const w = sigs.get(sig)!;
          return { sig, ruleId: w.ruleId, tick: w.tick, prems: w.prems };
        }),
      };
    });
    const evals = [...this.evalLog.keys()].sort((a, b) => a - b)
      .map((t) => ({ tick: t, ...this.evalLog.get(t)! }));
    const out: Record<string, unknown> = { tick: this.tick, facts, wits, firings, tickLog: this.tickLog, evals };
    // THE CELLS, written only when there are any, in rust/rofl's format
    if (this.cells.size > 0) {
      out.cells = this.cellsInOrder().map(([c, like]) => ({
        key: c.key, rule: c.rule, at: c.at, op: c.op, keyTerms: c.keyTerms.map(termToJson),
        value: c.value.k === 'value' ? termToJson(c.value.t) : null, hole: c.value.k === 'hole' ? c.value.reason : null,
        height: c.height, tick: c.tick, desc: c.desc,
        members: like ? [] : c.members.map((m) => ({ proj: m.proj.map(termToJson), value: termToJson(m.value), height: m.height, prems: m.prems, ...(m.others.length > 0 ? { others: m.others } : {}) })),
        sealed: c.seals.map((x) => ({ rel: x.rel, round: x.round })),
        ...(like ? { membersOf: like.key } : {}),
      }));
    }
    if (this.tagRules.size > 0) out.tagRules = [...this.tagRules].sort();
    if (this.latRegs.length > 0) out.lattices = this.latRegs.map((r) => ({ rel: r.rel, op: r.op, alg: r.alg, use: r.use }));
    return toJson(out);
  }

  static restore(json: string): Store {
    const d = fromJson(json);
    const s = new Store();
    for (const r of Array.isArray(d.tagRules) ? d.tagRules : []) {
      if (typeof r !== 'string') throw new Error('snapshot refused: bad tag rule');
      s.tagRules.add(r);
    }
    for (const l of Array.isArray(d.lattices) ? d.lattices : []) {
      if (typeof l.rel !== 'string' || typeof l.op !== 'string' || typeof l.alg !== 'string' || typeof l.use !== 'string') throw new Error('snapshot refused: bad lattice relation');
      s.latRegs.push({ rel: l.rel, op: l.op, alg: l.alg, use: l.use });
    }
    // A CELL IS READ WHOLE OR THE SNAPSHOT IS REFUSED: a height, a tick or a
    // round filled in with 0 is a witness that says something nobody sealed
    const count = (x: unknown, what: string): number => {
      if (typeof x !== 'number' || !Number.isInteger(x) || x < 0) throw new Error(`snapshot refused: bad cell ${what}`);
      return x;
    };
    for (const c of Array.isArray(d.cells) ? d.cells : []) {
      if (typeof c.rule !== 'string' || typeof c.op !== 'string' || !Array.isArray(c.keyTerms)) throw new Error('snapshot refused: bad cell');
      const keyTerms = c.keyTerms.map(termFromJson);
      const at = count(c.at, 'position'), tick = count(c.tick, 'tick');
      const value: CellVal = typeof c.hole === 'string' ? { k: 'hole', reason: c.hole } : c.value !== null && c.value !== undefined
        ? { k: 'value', t: termFromJson(c.value) } : { k: 'empty' };
      const members: CellMember[] = (c.members ?? []).map((m: any) => ({ proj: m.proj.map(termFromJson), value: termFromJson(m.value),
        height: count(m.height, 'member height'), prems: m.prems, others: m.others ?? [] }));
      const seals: CellSeal[] = (c.sealed ?? []).map((x: any) => {
        if (typeof x.rel !== 'string' || x.rel === '') throw new Error('snapshot refused: bad cell seal');
        return { rel: x.rel, round: count(x.round, 'seal round') };
      });
      if (typeof c.desc !== 'string' || c.desc === '') throw new Error('snapshot refused: bad cell description');
      const key = cellKeyText(c.rule, at, tick, keyTerms);
      if (c.key !== key) throw new Error(`snapshot refused: a cell's key does not spell its fields: ${key}`);
      let shared = members;
      if (c.membersOf !== undefined) {
        const like = s.cells.get(c.membersOf);
        if (!like || like.members.length === 0 || members.length > 0) throw new Error('snapshot refused: a cell shares the members of a cell the snapshot does not hold before it');
        shared = like.members;
      }
      if (s.cells.has(key)) throw new Error('snapshot refused: a cell is in the snapshot twice');
      s.cells.set(key, { key, rule: c.rule, at, tick, keyTerms, op: c.op, value, height: count(c.height, 'height'), desc: c.desc, members: shared, seals });
    }
    s.tick = d.tick;
    s.tickLog = d.tickLog ?? [];
    for (const f of d.facts) {
      s.add(f.rel, f.persp, f.args.map(termFromJson), { scope: f.scope, base: f.base, frozen: f.frozen });
    }
    // d.wits is not read: it is a rendering of d.firings, which follows.
    for (const f of d.firings ?? []) {
      const sigs = new Map<string, Witness>();
      for (const e of f.sup ?? []) {
        // a firing citing a cell the snapshot does not hold is no firing
        if ((e.prems ?? []).some((p: PremRef) => p.t === 'cell' && !s.cells.has(p.key))) continue;
        const sig = e.sig ?? e.ruleId + (e.prems ?? []).map((p: PremRef) => '|' + (p.t === 'bi' ? 'b:' + p.desc : p.t + ':' + p.key)).join('');
        sigs.set(sig, { ruleId: e.ruleId, tick: e.tick, prems: e.prems });
      }
      if (sigs.size > 0) s.firings.set(f.key, sigs);
    }
    for (const e of d.evals ?? []) {
      s.evalLog.set(e.tick, { budget: e.budget, steps: e.steps, partial: e.partial });
    }
    s.dirty = true;
    return s;
  }

  /** Deep copy (used for load rollback and excise). The copy is fact-for-fact
   *  the original, so the fingerprints that describe it carry over — that is
   *  what lets excise re-evaluate only the cone its subtraction touches.
   *
   *  STRUCTURAL, NOT SERIALISED. This was `Store.restore(this.snapshot())`
   *  until it was measured: a copy taken to be thrown away went out through
   *  JSON.stringify and came back through JSON.parse plus a re-`add` of every
   *  fact, which rebuilds every key and every run. `Rofl.load` takes one of
   *  these on EVERY load, only to keep it in case a clause is rejected, and it
   *  was 13 ms of a 108 ms parse in examples/ring1.
   *
   *  WHAT IS COPIED AND WHY. A `FactRec` is copied rather than shared because
   *  `add` mutates `base` in place on an existing record — a base assertion
   *  overriding a derived copy — so a shared record would let a write to one
   *  store reach the other, which is exactly what a rollback backup must not
   *  allow. A `Witness` is never mutated after it is built, so the Maps that
   *  hold them are rebuilt and the witnesses themselves are shared. Argument
   *  indexes are dropped rather than copied, as the serialising copy also
   *  dropped them: `byPat` is rebuilt on demand and a copy nobody reads from
   *  would pay for a structure it never amortises.
   *
   *  `dirty` is set rather than carried, which is what `restore` did. */
  clone(): Store {
    const s = new Store();
    s.tick = this.tick;
    s.version = this.version;
    s.tickLog = [...this.tickLog];
    s.latRegs = this.latRegs;
    s.tagRules = this.tagRules;
    s.evalHoles = [...this.evalHoles];
    for (const [k, sigs] of this.firings) s.firings.set(k, new Map(sigs));
    s.stagedMore = new Map(this.stagedMore);
    for (const [t, e] of this.evalLog) s.evalLog.set(t, { ...e });
    for (const [k, c] of this.cells) s.cells.set(k, { ...c });
    for (const [k, r] of this.ghosts) s.ghosts.set(k, { ...r });
    s.keepDead = this.keepDead;
    for (const [k, r] of this.dead) s.dead.set(k, r);
    // IN THE ORIGINAL'S ARRIVAL ORDER, decided 2026-09-07 after it was
    // measured. This walked `[...facts.keys()].sort()` because the serialising
    // clone it replaced went through `restore`, which re-adds a sorted
    // snapshot — so key order was never chosen, it was whatever `restore`
    // happened to do, promoted to a conformance requirement by one test. The
    // price was real: the SQLite port renumbered every row to match it, 16.2
    // of the fork's 20.7 us per fact. MEASURED before removing it: with
    // `allFacts` globally REVERSED the full suite moves 5 tests and all five
    // assert the order itself — not one fixpoint, canonical state or golden
    // byte differs, because the only kernel reader of arrival order is
    // `assumptionOf`, and `negHolds` reads that array as an existence check.
    // The runs are filled the way `add` fills them, arrivals unabsorbed, so
    // this copy is the serialising one fact for fact and run for run, and
    // `relPersp`/`relAll` are unaffected either way: `absorb` sorts on read.
    const loose = new Set<string>();
    for (const byP of this.idx.values()) for (const run of byP.values()) {
      for (const k of run.loose) loose.add(k);
    }
    for (const [k, r] of this.facts) {
      s.facts.set(k, { ...r });
      let byP = s.idx.get(r.rel);
      if (!byP) { byP = new Map(); s.idx.set(r.rel, byP); }
      let run = byP.get(r.persp);
      if (!run) { run = newRun(); byP.set(r.persp, run); }
      run.arrived.push(k);
      if (loose.has(k)) run.loose.push(k);
    }
    s.derivedKeys = new Map(this.derivedKeys);
    s.derivedSchedule = this.derivedSchedule;
    s.dirty = true;
    return s;
  }
}
