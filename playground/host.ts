// The notebook's engine side: the JS model loaded once, then every run forks it, scans the code, adds the book's cells and answers their lines.
// Runs the same in a worker, in a page and under node.
import { Rofl } from '../src/api.ts';
import type { WhynotFile } from '../src/aggeval.ts';
import { COLUMNS, fromColumns, parseLiteral, parseProgram } from '../src/parser.ts';
import { KERNEL_BOOK, RESERVED, STR_ARITY, ruleIdOf } from '../src/reflect.ts';
import { fold, keyOf, type Step } from './fold.ts';
import { chainOf } from './chain.ts';
import { proofView, type Proven } from '../notebook/draw-proof.ts';
import { collect, diff, ownKind, scoped, status, KINDS, VIEW_RELS, unquote as termText, type DrawKind, type OwnKind, type View, type World } from '../notebook/draw.ts';
import { Vocabulary } from '../src/say.ts';
import { BOOK_ROWS } from '../src/want.ts';
import { hostFacts } from '../domains/cs/software/code/js/scanner/host_facts.ts';
import { scanAll, scanText } from '../domains/cs/software/code/js/scanner/oxc_wasm.ts';
import { readBook, homeOf, booksOf, OWN, PIC, pictured, type Ask, type Cell, type Kind } from '../notebook/book.ts';
import { plural, theVariable, type Question } from '../scripts/read_md.ts';
import { ARITH_OPS, varsOf, canonTerm, mka, litsOf, termsOf, type Clause, type Lit, type Term } from '../src/unify.ts';
import type { FactRec, Store } from '../src/store.ts';
import { asksOf, holding, remote, typescript, type Engine, type Stop } from './engine.ts';
import { SCREEN_RELS } from '../notebook/screen.ts';
export type { Stop };

const BUDGET = 4_000_000_000;
export const FILE = 'play.js';

export { NB_MODEL_FILES, PHRASE_FILES } from '../notebook/front.ts';
export { readBook, homeOf, booksOf, type Cell } from '../notebook/book.ts';

export type Row = { sentence: string; literal: string };
/** A file's row of a whynot: how many answers it holds, and where each rule stopped in it, with the demonstration. */
export type FileRow = { file: string; found: number; stops: string[]; why: string };
export type Line = { kind: Kind; text: string; lit: string; rows: Row[]; total: number; ok: boolean; note?: string; why?: string; proof?: Step | string;
  /** a whynot over more than one file: a row for each file that holds an answer or stopped somewhere */
  files?: FileRow[];
  /** a `why` of a value: the steps the value took, playground/chain.ts */
  chain?: string[];
  /** what the invariant above could not see: its `unsure` line's answers */
  unsure?: { text: string; lit: string; rows: Row[]; total: number };
  /** why the line's answer means nothing: it rests on a relation whose rules a cell meant to write and the reader left out */
  unasked?: string;
  /** a `draw` line's picture */
  view?: View;
  /** a line in English: the asking line it reads as, what the reader noted, and the answer a yes-or-no or a How many question gives */
  english?: { line: string; note?: string; headline?: string } };
/** `at`: the line, from 0 in the cell, an error or a note of a Markdown cell was found on, where the reader knows it. */
export type CellOut = { id: string; errors: string[]; notes: string[]; lines: Line[]; rofl?: string; at?: Record<string, number> };
export type Node = { kind: string; file: string; line: number; label: string };
/** `unresolved`: a relative import or require that names no file of the code, as `file:line 'spec'`; a never holds only as far as these. */
export type RunOut = { parseErrors: Record<string, string>; facts: number; ms: number; phases: Record<string, number>; learned: string[]; cells: CellOut[]; nodes: Record<string, Node>; unresolved: string[]; error?: string; /** an evaluation was stopped */ partial?: boolean; /** what stopped it and the setting that raises it, in a sentence */ cut?: string; /** the model over the code: evaluated by this run, kept from one before, or kept and given the edited files' facts by delta */ model?: 'evaluated' | 'kept' | 'edited'; /** what the evaluations of this run spent, the model's and the cells', counted by the engine */ cost?: { steps: number; peakRows: number } };

const LITERAL = /^[a-z_]\w*(?:\[\w+\])?\(/;   // a question may also be asked in ROFL

/** A string as the scanner quotes it; a control character in it is left as it is, where JSON would refuse the whole run. */
const unquote = (q: string): string => { try { return JSON.parse(q); } catch { return q.slice(1, -1); } };

/** A node as the code writes it, `s.put()`, `new Store()`, `class Store`, from oxc's own facts. */
function labelNodes(kind: Map<string, string>, kid: Map<string, string>, attr: Map<string, string>, nodes: Record<string, Node>): void {
  const k = (id: string, field: string) => kid.get(`${id} ${field}`);
  const lab = (id: string | undefined, d = 0): string => {
    const kd = id && kind.get(id);
    if (!id || !kd || d > 4) return '…';
    const at = (key: string) => attr.get(`${id} ${key}`);
    switch (kd) {
      case 'identifier_reference': case 'binding_identifier': case 'identifier_name': return at('name') ?? 'name';
      case 'private_identifier': return '#' + (at('name') ?? '');
      case 'this_expression': return 'this';
      case 'string_literal': return JSON.stringify(at('value') ?? '');
      case 'numeric_literal': case 'boolean_literal': return String(at('value'));
      case 'static_member_expression': return lab(k(id, 'object'), d + 1) + '.' + lab(k(id, 'property'), d + 1);
      case 'private_field_expression': return lab(k(id, 'object'), d + 1) + '.' + lab(k(id, 'field'), d + 1);
      case 'computed_member_expression': return lab(k(id, 'object'), d + 1) + '[…]';
      case 'call_expression': return lab(k(id, 'callee'), d + 1) + '()';
      case 'new_expression': return 'new ' + lab(k(id, 'callee'), d + 1) + '()';
      case 'await_expression': return 'await ' + lab(k(id, 'argument'), d + 1);
      case 'parenthesized_expression': return lab(k(id, 'expression'), d + 1);
      case 'class': return 'class ' + (k(id, 'id') ? lab(k(id, 'id'), d + 1) : '');
      case 'function': return 'function ' + (k(id, 'id') ? lab(k(id, 'id'), d + 1) : '') + '()';
      case 'arrow_function_expression': return '() =>';
      case 'method_definition': return lab(k(id, 'key'), d + 1) + '()';
      case 'property_definition': case 'object_property': return lab(k(id, 'key'), d + 1) + (at('method') === 'true' ? '()' : '');
      case 'variable_declarator': return lab(k(id, 'id'), d + 1) + (k(id, 'init') ? ' = ' + lab(k(id, 'init'), d + 1) : '');
      case 'assignment_expression': return lab(k(id, 'left'), d + 1) + ' = ' + lab(k(id, 'right'), d + 1);
      case 'program': return nodes[id]?.file ?? 'program';
      default: return kd.replace(/_(expression|declaration|statement)$/, '').replace(/_/g, ' ');
    }
  };
  for (const id of Object.keys(nodes)) { const l = lab(id); nodes[id].label = l.length > 40 ? l.slice(0, 39) + '…' : l; }
}

/** The scanner's text a fact at a time: a string it holds may hold a line break, even an empty line. */
function factLines(text: string): string[] {
  const out: string[] = [];
  let at = 0, quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted) { if (c === '\\') i++; else if (c === '"') quoted = false; }
    else if (c === '"' && !text.startsWith('--', at)) quoted = true;
    else if (c === '\n') { out.push(text.slice(at, i)); at = i + 1; }
  }
  if (at < text.length) out.push(text.slice(at));
  return out;
}

/** One file's scan, the same string while its text is: its facts a line each (oxc_wasm.ts `scanText`), or its block of the column form, a
 *  table and the rows (docs/cli.md, the scanner's contract) when the native scanner read every file at once. */
type FileScan = { src: string; unit: string; columns: boolean };

/** The files a run of the native scanner over them all reads, each file's block apart (one table a file, in their order); undefined where
 *  there is no native scanner, one file only, or the text does not part so. */
function scanMany(todo: [string, string][]): Map<string, FileScan> | undefined {
  if (!scanAll || todo.length < 2) return undefined;
  const text = scanAll(todo.map(([path, src]) => [src, path])), at = text.search(/^T \d+$/m);
  const blocks = at < 0 ? [] : text.slice(at).split(/\n(?=T \d+\n)/);
  return blocks.length === todo.length ? new Map(todo.map(([path, src], i) => [path, { src, unit: blocks[i], columns: true }])) : undefined;
}

/** A file's facts, a line each. */
const factsOf = (f: FileScan): string[] => factLines(f.columns ? fromColumns(f.unit) : f.unit).filter((l) => l && !l.startsWith('--'));

/** Where a file's nodes and its parse error go as its facts are read, and the tree its labels are read from. */
type Tree = { nodes: Record<string, Node>; parseErrors: Record<string, string>; kind: Map<string, string>; kid: Map<string, string>; attr: Map<string, string> };

/** oxc's tree of a file read off its facts: its nodes by kind, file and line, a child by its field, a scalar by its key, or its parse error. */
function treeOf(path: string, facts: string[], t: Tree): void {
  for (const l of facts) {
    let m = /^node\[ast_oxc\]\((\w+), (\w+), "((?:[^"\\]|\\.)*)"\)\.$/.exec(l);
    if (m) { t.kind.set(m[1], m[2]); t.nodes[m[1]] = { kind: m[2], file: unquote(`"${m[3]}"`), line: 0, label: '' }; continue; }
    m = /^line\[ast_oxc\]\((\w+), (\d+)\)\.$/.exec(l);
    if (m) { if (t.nodes[m[1]]) t.nodes[m[1]].line = Number(m[2]); continue; }
    m = /^child\[ast_oxc\]\((\w+), (\w+), 0, (\w+)\)\.$/.exec(l);
    if (m) { t.kid.set(`${m[1]} ${m[2]}`, m[3]); continue; }
    m = /^attr\[ast_oxc\]\((\w+), (\w+), ([\s\S]*)\)\.$/.exec(l);
    if (m) { t.attr.set(`${m[1]} ${m[2]}`, m[3].startsWith('"') ? unquote(m[3]) : m[3]); continue; }
    m = /^parse_error\[ast_oxc\]\("((?:[^"\\]|\\.)*)", "(.*)"\)\.$/.exec(l);
    if (m) t.parseErrors[path] = m[2];
  }
}

/** The facts of the code: oxc's tree of each file (domains/cs/software/code/js/scanner/oxc_wasm.ts, the scan of `rofl scan --no-start`), and the
 *  host's of the paths and of every string a file holds. A file scanned before with the same text is not scanned again. A file in the column
 *  form is read for its nodes only when a node of it is looked up (an answer or a proof names it), and for its parse error only if it has one. */
function codeFacts(files: Record<string, string>, data: string[], kept: Map<string, FileScan>): Omit<Scanned, 'files' | 'data'> {
  const many = scanMany(Object.entries(files).filter(([path, src]) => kept.get(path)?.src !== src));
  const byFile = new Map<string, FileScan>();
  for (const [path, src] of Object.entries(files)) {
    let f = kept.get(path);
    if (f?.src !== src) f = many?.get(path) ?? { src, unit: scanText(src, path), columns: false };
    kept.set(path, f); byFile.set(path, f);
  }
  for (const p of [...kept.keys()]) if (!(p in files)) kept.delete(p);
  const t: Tree = { nodes: {}, parseErrors: {}, kind: new Map(), kid: new Map(), attr: new Map() }, rels = new Set<string>(), lazy = new Map<string, string>();
  let count = 0;
  for (const [path, f] of byFile) {
    if (f.columns) {
      for (const m of f.unit.matchAll(/^R (\w+) (\S+) \d+ (\d+)$/gm)) { rels.add(m[1]); count += Number(m[3]); }
      const prefix = /^a (n[0-9a-f]{16})_/m.exec(f.unit)?.[1];
      if (prefix) lazy.set(prefix, path);
      if (/^R parse_error /m.test(f.unit)) treeOf(path, factsOf(f), t);
      continue;
    }
    const facts = factsOf(f);
    count += facts.length;
    for (const l of facts) rels.add(relOf(l));
    treeOf(path, facts, t);
  }
  labelNodes(t.kind, t.kid, t.attr, t.nodes);
  const vols = [...new Map([...Object.entries(t.nodes).map(([id, n]) => [id.slice(0, id.lastIndexOf('_')), n.file] as const), ...lazy])];
  const host = hostFacts([...Object.keys(files), ...data]);
  for (const l of host) rels.add(relOf(l));
  const read = (id: string) => {
    const path = lazy.get(id.slice(0, 17));
    if (path === undefined) return;
    lazy.delete(id.slice(0, 17));
    const one: Tree = { nodes: {}, parseErrors: {}, kind: new Map(), kid: new Map(), attr: new Map() };
    treeOf(path, factsOf(byFile.get(path)!), one);
    labelNodes(one.kind, one.kid, one.attr, one.nodes);
    Object.assign(t.nodes, one.nodes);
  };
  const nodes = !lazy.size ? t.nodes : new Proxy(t.nodes, {
    get: (o, id) => { if (typeof id === 'string' && !(id in o)) read(id); return Reflect.get(o, id); },
    has: (o, id) => { if (typeof id === 'string' && !(id in o)) read(id); return id in o; },
  });
  // the column form first, so that a chunk of what the engine is given that starts there is read as columns (src/parser.ts isColumns)
  const units = [...byFile.values()], lines = [...units.filter((f) => f.columns).map((f) => `${COLUMNS}\n${f.unit}`), ...units.filter((f) => !f.columns).map((f) => f.unit), ...host];
  return { nodes, parseErrors: t.parseErrors, count, lines, rels, byFile, host, vols };
}

/** The code's facts that moved between two scans, as the text that goes and the text that comes: each edited file whole (an engine that cut a
 *  book reads a file's cut lines whole, for the lemmas they prove) and the host's lines that moved; a line that goes and is still the code's comes too
 *  (a file's facts name its own nodes, so only the edited files' and the host's can). */
function moved(was: Scanned, now: Scanned): [string, string] {
  const paths = [...new Set([...was.byFile.keys(), ...now.byFile.keys()])].filter((p) => was.byFile.get(p)?.unit !== now.byFile.get(p)?.unit);
  const lines = (sc: Scanned) => paths.flatMap((p) => { const f = sc.byFile.get(p); return f ? factsOf(f) : []; });
  const hostWas = new Set(was.host), hostNow = new Set(now.host), comes = lines(now), all = new Set([...comes, ...now.host]);
  const gone = [...lines(was), ...was.host.filter((l) => !hostNow.has(l))];
  const come = [...comes, ...now.host.filter((l) => !hostWas.has(l)), ...gone.filter((l) => all.has(l))];
  return [gone.join('\n'), come.join('\n')];
}

/** Two sets of files of the same paths and texts, compared file by file (a string compare is by reference first). */
function sameText(a: Record<string, string>, b: Record<string, string>): boolean {
  const ka = Object.keys(a);
  return ka.length === Object.keys(b).length && ka.every((k) => b[k] === a[k]);
}

/** The head's variables that nothing in the body gives a value. */
function loose(cl: Clause): string[] {
  const bound = new Set<string>();
  for (const b of cl.body) if (b.t === 'bi') { varsOf(b.l, bound); varsOf(b.r, bound); } else if (b.t === 'pos') b.lit.args.forEach((a) => varsOf(a, bound)); else if (b.t === 'agg') termsOf(b).forEach((a) => varsOf(a, bound));
  return [...cl.head.args.reduce((s, a) => varsOf(a, s), new Set<string>())].filter((v) => !v.startsWith('_') && !bound.has(v));
}

/** `a(X), not b(X)`: a comma outside every bracket and quote. */
const conjunction = (lit: string): boolean => {
  let depth = 0;
  for (const m of lit.replace(/"(?:[^"\\]|\\.)*"|`[^`]*`/g, '""').matchAll(/[()[\],]/g)) { if (m[0] === '(' || m[0] === '[') depth++; else if (m[0] === ')' || m[0] === ']') depth--; else if (!depth) return true; }
  return false;
};

/** An empty relation asked in one book that the program writes in another: `unproven(F)` where the rules conclude `unproven[audit](F)`. */
function elsewhere(lit: string, program: string): string | null {
  const m = /^([a-z_]\w*)(?:\[(\w+)\])?\(/.exec(lit); if (!m) return null;
  const asked = m[2] ?? 'main', books = new Set<string>();
  for (const x of program.matchAll(new RegExp(`^${m[1]}(?:\\[(\\w+)\\])?\\(`, 'gm'))) books.add(x[1] ?? 'main');
  books.delete(asked);
  return books.size ? `${m[1]} is written in ${[...books].map((b) => `[${b}]`).join(', ')}, not in [${asked}]: ask ${m[1]}[${[...books][0]}](...)` : null;
}

/** Every atom a term mentions. */
function atomsIn(ts: Term[], into = new Set<string>()): Set<string> {
  for (const t of ts) if (t.k === 'a') into.add(t.name); else if (t.k === 'f') atomsIn(t.args, into);
  return into;
}

const ground = (lit: string, b: Record<string, string>): string => lit.replace(/\b[A-Z_][A-Za-z0-9_]*\b/g, (v) => b[v] ?? v);


const relOf = (key: string) => key.slice(0, key.search(/[[(]/));
/** What the host reads of a run's world after its lines: the imports that name no file, and a screen's relations. */
const AFTER = ['unresolved_relative'];
/** A world that wants something drawn (src/want.ts) or names a screen's parts: its screen's relations are read after it too. */
const screened = (text: string) => /^\s*want\s|\b(?:adapter|capability|component)\(/m.test(text);
/** The holes the rules a world ran left, read from its store: a question about `hole` in a world asked a cone is refused, since it would speak
 *  of every rule's. */
const holesOf = (w: Rofl): { H: string; R: string }[] => w.store.relPersp('hole', '$kernel').flatMap((f) => f.args.length === 2 ? [{ H: canonTerm(f.args[0]), R: canonTerm(f.args[1]) }] : []);
/** The relations the renderer reads by name: the pictures' words and `unknown`, which tags what the model could not see. A notebook writes them. */
const DRAWN = new Set([...VIEW_RELS, 'unknown']);
/** What a notebook is told when it reads a relation that is not its own and no sentence it reads says. */
const NOT_OURS = (rel: string, home: Record<string, string>) => `${rel} is the kernel's, not this notebook's: write ${rel}[${KERNEL_BOOK.has(rel) ? '$kernel' : home[rel] ?? 'main'}](...) to read its rows, or say it in the notebook's own sentence`;
/** A sentence or a literal as the writer wrote it: a relation the notebook introduced without the prefix that makes it its own. */
const plain = (s: string) => s.replace(/\b(?:nb|pic)__/g, '');
/** What a notebook writes without introducing a relation: the kernel's tables a program writes by hand (reflect.ts KERNEL_BOOK), and phrases. */
const WRITTEN = new Set([...[...RESERVED].filter((r) => !KERNEL_BOOK.has(r)), ...BOOK_ROWS, 'phrase', 'sig', 'fun_phrase', 'asks']);
const NODE = /\bn[0-9a-f]{16}_[0-9a-z]+\b/g;
type Concerns = { rules: Record<string, string>; rels: Record<string, string> };
type Scanned = { files: Record<string, string>; data: string[]; /** how many facts */ count: number; nodes: Record<string, Node>; parseErrors: Record<string, string>;
  /** what an engine is given */ lines: string[]; rels: Set<string>; byFile: Map<string, FileScan>; host: string[];
  /** each file's node prefix and its path: the files a whynot is asked by */ vols: [string, string][] };

/** Every relation the clauses conclude or read. */
function relsOf(program: Clause[], into = new Set<string>()): Set<string> {
  for (const cl of program) { into.add(cl.head.rel); for (const b of cl.body) for (const l of litsOf(b)) into.add(l.rel); }
  return into;
}

/** The kept model and the cells' world read as one, for why, whynot and a proof: a relation the cells conclude from their world, the kernel's own
 *  from both, every other from the model, of which the cells' world holds only copies (and marks them extensional, which the model does not). */
function proofs(model: Store, cells: Store, heads: Set<string>, kernel: Set<string>, copied: Set<string>): Rofl {
  const one = (rel: string) => heads.has(rel) ? cells : model;
  const both = (rel: string, read: (s: Store) => FactRec[] | null): FactRec[] | null => {
    const a = read(model), b = read(cells);
    if (!a || !b) return null;
    const seen = new Set(a.map((f) => f.key));
    return [...a, ...b.filter((f) => !seen.has(f.key) && !(f.rel === 'edb' && f.args[0].k === 'a' && copied.has(f.args[0].name)))];
  };
  const rows = (rel: string, read: (s: Store) => FactRec[] | null) => kernel.has(rel) ? both(rel, read) : read(one(rel));
  const byKey = <T>(key: string, read: (s: Store) => T): T => { const rel = relOf(key); return kernel.has(rel) ? (read(cells) ?? read(model)) : read(one(rel)); };
  const store = {
    tick: cells.tick, dirty: false, partialEval: model.partialEval || cells.partialEval,
    has: (key: string) => byKey(key, (s) => s.has(key) || undefined) ?? false,
    get: (key: string) => byKey(key, (s) => s.get(key)),
    recAny: (key: string) => byKey(key, (s) => s.recAny(key)),
    ghosts: new Map([...model.ghosts, ...cells.ghosts]), dead: new Map([...model.dead, ...cells.dead]), cells: Object.assign(new Map([...model.cells, ...cells.cells]), { get: (k: string) => cells.cells.get(k) ?? model.cells.get(k), has: (k: string) => cells.cells.has(k) || model.cells.has(k) }), keepDead: true,
    firingList: (key: string) => byKey(key, (s) => s.firingList(key)), firings: new Map([...model.firings, ...cells.firings]),
    witnessOf: (key: string) => byKey(key, (s) => s.witnessOf(key)),
    firingsRanked: (key: string, memo?: Map<string, number>) => byKey(key, (s) => s.firingsRanked(key, memo)),
    stagedMore: { get: (key: string) => byKey(key, (s) => s.stagedMore.get(key)) },
    witnessesOf: (key: string) => byKey(key, (s) => s.witnessesOf(key)),
    supportCount: (key: string) => byKey(key, (s) => s.supportCount(key)),
    relAll: (rel: string) => rows(rel, (s) => s.relAll(rel))!,
    relPersp: (rel: string, persp: string) => rows(rel, (s) => s.relPersp(rel, persp))!,
    relCount: (rel: string) => rows(rel, (s) => s.relAll(rel))!.length,
    argMatches: (rel: string, persp: string | null, arity: number, pos: number[], vals: string[]) => rows(rel, (s) => s.argMatches(rel, persp, arity, pos, vals)),
    indexed: (rel: string, persp: string | null) => kernel.has(rel) ? model.indexed(rel, persp) && cells.indexed(rel, persp) : one(rel).indexed(rel, persp),
    perspectivesOf: (rel: string) => kernel.has(rel) ? [...new Set([...model.perspectivesOf(rel), ...cells.perspectivesOf(rel)])] : one(rel).perspectivesOf(rel),
  };
  const r = new Rofl({ reuse: false });
  r.store = store as unknown as Store;
  return r;
}

/** These relations' facts, asserted in another world: the first of each book the way any fact is, which opens the book and marks the relation
 *  extensional; the rest straight into the store, without the trail of who asserted them, which is the kernel's and nothing the cells read. */
function copyFacts(from: Rofl, to: Rofl, rels: string[]): { ok: boolean; diagnostics: string[] } {
  for (const rel of rels) {
    const books = new Set<string>();
    for (const f of from.store.relAll(rel)) {
      if (books.has(f.persp)) { to.store.add(f.rel, f.persp, f.args, { scope: 'tick', base: true }); continue; }
      books.add(f.persp);
      const l = to.assertClauses([{ head: { rel: f.rel, persp: mka(f.persp), perspExplicit: true, args: f.args, temporal: 'now' }, body: [] }]);
      if (!l.ok) return l;
    }
  }
  return { ok: true, diagnostics: [] };
}

/** One loaded model and the book last run over it: the page keeps one, an editor one per notebook. */
export class Host {
  private core: Rofl | null = null;
  private last: Rofl | null = null;
  private notebook = new Map<string, string>();   // a rule id of the notebook's -> the cell it came from
  private phrases = '';
  private vocab = new Vocabulary();
  private home: Record<string, string> = {};
  private model = '';
  private concerns: Concerns = { rules: {}, rels: {} };   // a model relation -> the one book its rules write
  private shell: Rofl | null = null;   // the kernel alone, which the cells are evaluated in when they stand on the model without touching it
  private kernelRels = new Set<string>();
  private said = new Set<string>();      // the relations a sentence of the model or a read vocabulary says
  private foreign = new Set<string>();   // the kernel's and its boot's relations no sentence says: read only by naming their book
  private worldRels = new Set<string>(); // the relations of the worlds the notebook reads
  private reown = (t: string) => t;      // a literal as the writer sees it, back to the name the last run gave it
  /** The pictures' words the model names too, which the notebook writes as the picture's (notebook/world.ts clashes). */
  pictures: string[] = [];
  /** the name the engine keeps the world under between runs and processes (playground/engine.ts Walls) */
  keepAs?: string;
  private modelRels = new Set<string>();
  private scanned: Scanned | null = null;
  private fileScans = new Map<string, FileScan>();
  private base: Rofl | null = null;
  private baseAsks: Set<string> | undefined;   // what the kept base was asked; undefined: every rule
  private baseOf: Scanned | null = null;   // the code the kept base was evaluated over
  private how: RunOut['model'];   // how the last base came: evaluated, kept or edited
  rows = 50;   // answers kept per line

  /** `engine`: what evaluates the model over the code and the cells over it (playground/engine.ts); the TypeScript engine evaluates the cells only where the engine cannot. */
  readonly engine: Engine;
  constructor(engine: Engine = typescript) { this.engine = engine; }

  /** `boot`: the kernel's boot, whose relations a notebook reads only by naming their book; given apart from `kernel`, which also asks for the layered run. */
  init(model: string, phraseText: string, concernMap?: Concerns, kernel?: string, boot = kernel): { ok: boolean; diagnostics: string[]; ms: number } {
    const t = performance.now();
    // reuse is off: every run adds the cells' rules, which re-derives the stratum table and throws away all a reuse plan would keep, after paying seconds to plan it
    // the model is the engine's: loaded here only where the engine has no world of its own, or refuses it and the reference says why at its lines
    const kept = this.engine.loaded?.(model, { budget: BUDGET });
    this.core = kept ? null : new Rofl({ reuse: false });
    const l = this.core ? this.core.load(model, { budget: BUDGET }) : { ok: true, diagnostics: [] };
    this.phrases = phraseText;
    if (concernMap) this.concerns = concernMap;
    this.home = homeOf(model);
    this.model = model;
    this.said = new Set([...phraseText.matchAll(/^phrase\((\w+),/gm)].map((m) => m[1]));
    try { this.worldRels = relsOf(parseProgram(model)); } catch { this.worldRels = new Set(); }   // a model that does not parse is said by its load
    this.foreign = new Set([...(boot !== undefined ? relsOf(parseProgram(boot)) : []), ...RESERVED].filter((r) => !this.said.has(r) && !WRITTEN.has(r)));
    this.scanned = this.base = this.baseOf = null;
    this.shell = null;
    if (kernel !== undefined && l.ok) {
      this.shell = new Rofl({ reuse: false });
      this.shell.load(kernel, { budget: BUDGET });
      this.shell.evaluate(BUDGET);
      this.kernelRels = new Set([...relsOf(parseProgram(kernel)), ...this.shell.store.allFacts().map((f) => f.rel)]);
      this.modelRels = new Set([...relsOf(parseProgram(model)), ...this.kernelRels]);
    }
    return { ok: l.ok, diagnostics: l.diagnostics.slice(0, 5), ms: Math.round(performance.now() - t) };
  }

  /** `data`: files that exist beside the code and are not code, which a specifier may name.
   *  `stop`: asked as the run's evaluations go; true stops them as when the budget runs out. */
  run(code: string | Record<string, string>, cells: Cell[], data: string[] = [], stop?: Stop): RunOut {
    const files = typeof code === 'string' ? { [FILE]: code } : code;
    if (!this.model) throw new Error('the model is not loaded');
    for (const w of [this.core, this.shell]) if (w) w.stop = stop;
    // a relation a datalog cell holds facts of in a book is read in that book by the sentence cells too
    const home = this.home, readHome = { ...homeOf(cells.filter((c) => c.form === 'rofl').map((c) => c.text).join('\n')), ...home };
    this.last = null;   // the last world held while the next is built doubles the heap: 70 s runs took 100-115 s in a kept kernel
    const t = performance.now();
    const phases: Record<string, number> = {};
    let mark = performance.now();
    const lap = (name: string) => { const now = performance.now(); phases[name] = Math.round(now - mark); mark = now; };
    const sc = this.code(files, data);
    const { count, nodes, parseErrors } = sc;
    lap('scan');
    const { parts, read, learned, vocab: allVocab, close, closeAt } = readBook(cells, this.phrases, readHome, true);
    lap('read');
    // what the notebook introduces is its own: every sentence it declares or names from its words, and every datalog head no sentence says
    // an anchor that names a relation of a world the notebook reads (`<a id="uncovered">` over spat.rofl) gives it a sentence: that one stays the world's
    // a name the model has in one book of its own alone, and says in no sentence, is another relation than the notebook's, unless a cell `extends` it
    // (an anchor concludes nothing)
    const concluded = new Set([...read.flatMap((r) => r?.defined ?? []), ...parts.flatMap((p) => p.c.form === 'md' ? [] : [...p.clauses.matchAll(/^([a-z_]\w*)\(/gm)].map((m) => m[1]))]);
    const extended = new Set(parts.flatMap((p) => p.asks).filter((x) => x.kind === 'extends').map((x) => x.lit));
    const free = (r: string) => !DRAWN.has(r) && (this.foreign.has(r) || !this.worldRels.has(r) || concluded.has(r) && !this.said.has(r) && !extended.has(r) && Object.hasOwn(this.home, r) && this.home[r] !== 'main');
    const own = new Set(learned.flatMap((l) => /^phrase\((\w+),/.exec(l)?.[1] ?? []).filter(free));
    for (const p of parts) if (p.c.form !== 'md' && !p.c.prose) { try { for (const cl of parseProgram(p.clauses)) if (!(cl as { want?: boolean }).want && !cl.head.perspExplicit && !this.said.has(cl.head.rel) && !WRITTEN.has(cl.head.rel) && free(cl.head.rel)) own.add(cl.head.rel); } catch {} }
    const names = [...own].map((r) => r.startsWith(OWN) ? r.slice(OWN.length) : r).join('|');   // a datalog cell names a sentence's relation by its words
    const owned = (t: string) => pictured(!names ? t : t.replace(new RegExp(`(?<![\\w$])(${names})(?=\\()`, 'g'), `${OWN}$1`).replace(new RegExp(`\\b(phrase|edb)\\((${names})([,)])`, 'g'), `$1(${OWN}$2$3`), this.pictures);
    this.reown = owned;
    const vocab = this.vocab = new Vocabulary(); vocab.blanks = true; vocab.addText(owned(allVocab + '\n' + parts.map((p) => p.c.form === 'md' ? '' : p.clauses).join('\n')));   // a phrase a cell declares answers in its own sentence
    const everywhere = new Set([...Object.keys(home), ...read.flatMap((r) => r?.defined ?? []), ...parts.flatMap((p) => p.c.form === 'md' ? [] : [...p.clauses.matchAll(/^([a-z_]\w*)(?:\[\w+\])?\(/gm)].map((m) => m[1]))]);
    const firstDef = new Map<string, number>();
    read.forEach((r, i) => { for (const rel of r?.defined ?? []) if (!firstDef.has(rel)) firstDef.set(rel, i); });
    const texts: string[] = [], refused = new Set<number>();
    const notebook = this.notebook = new Map();
    const heads = new Set<string>(), reads = new Set<string>(), selfAsked = new Set<string>();
    const outs: CellOut[] = parts.map(({ c, clauses }, i) => {
      const errors: string[] = [], notes: string[] = [], at: Record<string, number> = {};
      const r = read[i];
      const text = owned(r ? r.rofl : clauses);
      if (r) {
        const put = (to: string[], said: string, line?: number) => { to.push(said); if (line !== undefined && !(said in at)) at[said] = line; };
        const items = r.problems.unparsed.flatMap((u) => u.startsWith('LIST ') ? [u.slice(5)] : []);
        if (items.length) errors.push(`not read: ${items.length === 1 ? 'a list item' : `${items.length} list items`} no line above introduces (${items.map((x) => `- ${x}`).join(' ')}): a list of facts goes under a plain line of its own ending in a colon, like "The cars:"`);
        for (const u of r.problems.unparsed) if (!u.startsWith('LIST ')) put(errors, unreadSaid(u, vocab), r.lineOf[u]);
        for (const d of r.problems.dropped) put(errors, `left out: ${d}`, r.lineOf[d]);
        const nowhere = r.problems.nowhere.filter((x) => !everywhere.has(x));
        if (nowhere.length) errors.push(`used but defined nowhere: ${nowhere.join(', ')}`);
        for (const a of r.problems.ambiguous) put(notes, `read one way of several: ${a}`, r.lineOf[a]);
        close[i].forEach((n, k) => put(notes, n, closeAt[i][k]));
        for (const x of parts[i].looks ?? []) put(notes, `${x.text}: this reads as a question but is not asked here: put it in a cell`, x.at);
        if (!c.prose) for (const rel of r.problems.nowhere) { const j = firstDef.get(rel); if (j !== undefined && j > i) notes.push(`uses "${rel.replace(/_/g, ' ')}", which a cell further down defines`); }
      }
      try {
        texts[i] = text;
        const program = parseProgram(text);
        // a clause the reader made is said on the line of the block it made it from, when every line of what it made is one clause
        const madeAt = (k: number) => r && program.length === r.roflAt.length ? r.roflAt[k] : undefined, said = (e: string, k: number) => { errors.push(e); const l = madeAt(k); if (l !== undefined && !(e in at)) at[e] = l; };
        // the kernel's relations and its boot's are read only where a cell names their book: unbooked, a word of the notebook would reach their rows
        const foreign = program.flatMap((cl) => cl.body.flatMap(litsOf)).find((l) => this.foreign.has(l.rel) && !l.perspExplicit);
        if (foreign) { said(`${NOT_OURS(foreign.rel, home)}: this cell is left out`, program.findIndex((cl) => cl.body.some((b) => litsOf(b).includes(foreign)))); texts[i] = ''; refused.add(i); return { id: c.id, errors, notes, lines: [], rofl: r ? r.rofl : undefined, ...(Object.keys(at).length && { at }) }; }
        for (const [k, cl] of program.entries()) {
          if (!cl.body.length) continue;
          notebook.set(ruleIdOf(cl), `notebook: cell ${i + 1} · ${plain(cl.head.rel).replace(/_/g, ' ')}`);
          const free = loose(cl);
          if (!(cl.head.rel in home)) continue;
          const lit = `${cl.head.rel}(${cl.head.args.map((a) => a.k === 'v' ? a.name : canonTerm(a)).join(', ')})`;
          if (!free.length && parts[i].asks.some((a) => a.kind === 'extends' && a.lit === cl.head.rel)) { const n = `extends the model's ${cl.head.rel}`; if (!notes.includes(n)) notes.push(n); continue; }
          if (!free.length) {
            // a new sentence whose words the model already speaks lands in the model's relation, and every program then answers it: an accident unless the cell says so
            said(`the conclusion lands in the model's own sentence "${vocab.say(lit) ?? lit}" (${cl.head.rel}), so this cell would change what the model says of every program. It is left out: say it in words no sentence of the model uses, or add the line \`extends ${cl.head.rel}\` to the cell to extend the model on purpose.`, k);
            texts[i] = ''; refused.add(i); continue;
          }
          // the reader took the head for one of the model's sentences, with a word of it as a variable: loaded, it would write into the model and no round could settle it
          said(`the conclusion reads as the model's own sentence "${vocab.say(lit) ?? lit}", with ${free.join(', ')} standing for words of it, so this cell would rewrite the model. It is left out: say the conclusion in words the model does not use, and ask with the same words.`, k);
          texts[i] = ''; refused.add(i);
        }
        if (!refused.has(i)) { for (const cl of program) { heads.add(cl.head.rel); if (cl.head.rel === 'asks' && !cl.body.length && cl.head.args[0]?.k !== 'v') { const r = canonTerm(cl.head.args[0]); selfAsked.add(own.has(r) ? OWN + r : r); } } relsOf(program, reads); }
      } catch (e) {
        const n = Number(/^line (\d+):/.exec((e as Error).message)?.[1] ?? 0), made = r ? (r.rofl.match(/\n/g) ?? []).length === r.roflAt.length ? r.roflAt[n - 1] : undefined : undefined;
        const m = (e as Error).message.replace(/^line (\d+): (.*)$/, (m, n, why) => r ? `${why}, in the rule the reader made of this cell: ${text.split('\n')[Number(n) - 1]?.trim()}` : m);
        errors.push(m); if (made !== undefined && !(m in at)) at[m] = made; texts[i] = '';
      }
      return { id: c.id, errors, notes, lines: [], rofl: r ? r.rofl : undefined, ...(Object.keys(at).length && { at }) };
    });
    const asks = parts.map(({ asks }, i) => asks.filter((a) => a.kind !== 'extends').flatMap((a): (Ask & { q?: Exclude<Question, { error: string }>; unread?: string })[] => {
      if (a.kind === 'draw') return [a];
      if (!a.english) return [{ ...a, lit: owned(read[i] && !LITERAL.test(a.lit) ? read[i]!.literal(a.lit) ?? '' : a.lit) }];
      const q = read[i]!.question(a.text, () => a.n ?? 1);
      if ('error' in q) return [{ ...a, lit: '', unread: q.error }];
      // a line that makes a rule reads as the rule and the line that asks it; `No A or B` asks two lines
      const shown = { ...q, line: q.rules ? `${q.line}, where ${q.rules.join(' ')}` : q.line };
      return [{ ...a, kind: q.kind, lit: owned(q.lit), q: shown }, ...(q.also ?? []).map((x) => ({ ...a, kind: q.kind, lit: owned(x.lit), q: { ...shown, ...x } }))];
    }));
    // the cells alone over the code's evaluated model, when they write nothing the model reads and read nothing but its conclusions: an edit to a cell then
    // costs the cells. Only where the host's own world is the engine's: a fork of the Rust engine's evaluated world costs that world twice over (freezing
    // it, then clearing what it derived), so there the cells go in with the code (f_nb_cells_over_a_fork_cost_the_world)
    const over = [...reads].filter((r) => !heads.has(r));
    const layered = !this.engine.loaded && !!this.shell && Object.keys(files).length > 0
      && ![...heads].some((r) => this.modelRels.has(r) || sc.rels.has(r))
      && !over.some((r) => this.kernelRels.has(r))
      && asks.every((as, i) => refused.has(i) || as.every((a) => a.kind !== 'excise' && !this.kernelRels.has(relOf(a.lit))));
    // what the run reads of the model: the relations its lines ask, the cells' own or those they read of it, and what is read after; the world then
    // evaluates only their cone (docs/demand-cones.md). A notebook that says `asks` itself narrows the cells' own to what it asks; a page may read
    // any of them after the run, so without it they all stay. An excise or a picture reads the whole world.
    const live = asks.flatMap((as, i) => refused.has(i) ? [] : as);
    const cone = live.some((a) => a.kind === 'excise' || a.kind === 'draw') ? undefined
      : new Set([...live.flatMap((a) => [a.lit, a.q?.blank ? owned(a.q.blank.lit) : '']).map(relOf), ...(layered ? over : selfAsked.size ? selfAsked : heads), ...AFTER, ...(screened(this.model) || texts.some(screened) ? SCREEN_RELS : [])].filter((r) => /^[a-z_]\w*$/.test(r)));
    let unresolved: string[] = [], partial = false, model: RunOut['model'];
    let evaluatedWorld: Rofl | undefined;
    // a wall of the clock or the heap says itself; the engine's own, the step budget, is the hole its evaluation left
    const cutBy = (): string | undefined => {
      if (!partial) return undefined;
      if (stop?.cause) return stop.cause;
      let holes: string[] = [];
      try { holes = (evaluatedWorld ?? base) ? holesOf((evaluatedWorld ?? base)!).map((r) => r.R) : []; } catch { /* the world could not say */ }
      return holes.includes('budget_exhausted') ? `the step budget of ${BUDGET.toLocaleString('en')} was spent, the usual mark of a rule that climbs without end; a notebook has no setting that raises it` : undefined;
    };
    const costOf = () => {
      const ws = [...new Set([base, evaluatedWorld].filter((w): w is Rofl => !!w))].map((w) => w.spent());
      return ws.length ? { steps: ws.reduce((a, w) => a + w.steps, 0), peakRows: Math.max(...ws.map((w) => w.peakRows)) } : undefined;
    };
    const done = (error?: string): RunOut => ({ parseErrors, facts: count, ms: Math.round(performance.now() - t), phases, learned, cells: outs, nodes, unresolved, error, partial, cut: cutBy(), model, cost: costOf() });
    let base: Rofl | null = null;
    if (layered) {
      try { base = this.evaluated(sc, cone, stop); model = this.how; partial = base.store.partialEval; } catch (e) { return done((e as Error).message); }
    }
    lap('model');
    // not layered: the engine evaluates the code and the cells together
    const all = texts.filter((x) => x.trim()).join('\n');
    let f: Rofl;
    if (!base) {
      try {
        const r = this.engine.withCells(this.core!, this.model, [...Object.keys(files).length ? sc.lines : [], ...cone ? [asksOf(cone)] : []], texts, { budget: BUDGET, stop, name: this.keepAs });
        r.errors.forEach((e, i) => outs[i].errors.push(...e));
        f = r.world; partial ||= f.store.partialEval; model = r.how;
      } catch (e) { return done((e as Error).message); }
      lap('fork'); lap('load');
    } else {
      f = this.shell!.fork();
      const given = copyFacts(base, f, over);
      if (!given.ok) return { parseErrors, facts: count, ms: Math.round(performance.now() - t), phases, learned: [], cells: cells.map((c) => ({ id: c.id, errors: [], notes: [], lines: [] })), nodes, unresolved, error: `the code's facts were refused, so nothing was asked: ${given.diagnostics[0]}` };
      lap('fork');
      if (all.trim() && !f.load(all, { budget: BUDGET }).ok) {
        texts.forEach((x, i) => { if (!x.trim()) return; const l = f.load(x, { budget: BUDGET }); if (!l.ok) outs[i].errors.push(...l.diagnostics); });
      }
      lap('load');
      try { partial ||= f.evaluate(BUDGET).partial; } catch (e) { return done((e as Error).message); }
    }
    evaluatedWorld = f;
    lap('evaluate');
    // a proof reads the cells' facts in their world and the model's in the kept one, so a why walks down into the model without evaluating it again
    const w = base ? proofs(base.store, f.store, heads, this.kernelRels, new Set(over)) : f;
    // a whynot over more than one file is also a table of the files: a file is the key prefix of its nodes
    const vols = sc.vols;
    const byFile = (lit: string): FileRow[] | undefined => {
      if (new Set(vols.map(([, f]) => f)).size < 2) return;
      let rows: WhynotFile[];
      try { rows = w.whynotFiles(lit, vols, { all: this.rows === Infinity }).filter((r) => r.found || r.stops.length); } catch { return; }
      return rows.length < 2 ? undefined : rows.map((r) => ({ file: r.file, found: r.found, stops: r.stops.map((x) => plain(vocab.sayAll(x))), why: plain(vocab.sayAll(r.text)) }));
    };
    unresolved = (base ?? f).query('unresolved_relative[code](F, L, S)').rows.map((r) => `${unquote(r.bindings.F)}:${r.bindings.L} ${r.bindings.S}`).sort();
    this.last = w;
    // a relation the cells read and nothing defines, a cell's left-out rule the usual cause: what rests on it is empty for no reason in the code
    /** A rule's positive conditions, each with the constants its equalities give its variables (`T = platfrom`, `F is "src/a.ts"`), and
     *  whether it has an exception: a negation or a `!=` (differs from). */
    const conditions = (cl: Clause): { pos: Lit[]; excepts: boolean } => {
      const eq = new Map<string, Term>(), ground = (t: Term) => t.k === 'a' || t.k === 's' || t.k === 'i';
      for (const b of cl.body) if (b.t === 'bi' && (b.op === '=' || b.op === 'is')) {
        if (b.l.k === 'v' && ground(b.r)) eq.set(b.l.name, b.r); else if (b.r.k === 'v' && ground(b.l)) eq.set(b.r.name, b.l);
      }
      const put = (l: Lit): Lit => ({ ...l, args: l.args.map((t) => t.k === 'v' && eq.has(t.name) ? eq.get(t.name)! : t) });
      return { pos: cl.body.flatMap((b) => b.t === 'pos' ? [put(b.lit)] : []), excepts: cl.body.some((b) => b.t === 'neg' || b.t === 'agg' || b.t === 'bi' && b.op === '!=') };
    };
    const deps = new Map<string, Set<string>>(), rules = new Map<string, { rel: string; cell: number }>(), bodies = new Map<string, { pos: Lit[]; excepts: boolean }[]>();
    texts.forEach((x, i) => { if (x.trim()) try { for (const cl of parseProgram(x)) {
      const d = deps.get(cl.head.rel) ?? deps.set(cl.head.rel, new Set()).get(cl.head.rel)!; for (const b of cl.body) for (const l of litsOf(b)) d.add(l.rel);
      if (cl.body.length) rules.set(ruleIdOf(cl), { rel: cl.head.rel, cell: i });
      if (cl.body.length) (bodies.get(cl.head.rel) ?? bodies.set(cl.head.rel, []).get(cl.head.rel)!).push(conditions(cl));
    } } catch { /* said by the load */ } });
    const worlds = base ? [base, f] : [f];
    // a rule reading a relation at an arity or in a book nothing writes is empty for no reason in the code: said where the rule is
    const warned = new Set<string>();
    texts.forEach((x, i) => { if (x.trim()) try { for (const cl of parseProgram(x)) for (const b of cl.body) for (const l of litsOf(b)) {
      const name = `${l.rel}${l.perspExplicit ? `[${canonTerm(l.persp)}]` : ''}`, key = `${i} ${name}/${l.args.length}`;
      if (warned.has(key) || name.endsWith('[$kernel]') || !worlds.every((w) => w.unpopulatable(l))) continue;
      warned.add(key);
      outs[i].notes.push(`the rule for ${plain(cl.head.rel).replace(/_/g, ' ')} reads ${plain(name)} with ${l.args.length} argument${l.args.length === 1 ? '' : 's'}, and nothing in the model can put a row there: ${elsewhere(`${name}(`, this.model + '\n' + all) ?? 'check the name, the book and the number of arguments'}`);
    } } catch { /* said by the load */ } });
    /** What `say` says of the first relation `rel` rests on, or of `rel` itself when `self`. */
    const under = (rel: string, say: (r: string) => string | undefined, self: boolean, seen = new Set<string>()): string | undefined => {
      const why = self ? say(rel) : undefined; if (why) return why;
      if (seen.has(rel)) return undefined;
      seen.add(rel);
      for (const d of deps.get(rel) ?? []) { const why = under(d, say, true, seen); if (why) return why; }
    };
    const declared = new Set(worlds.flatMap((w) => w.query('edb(R)').rows.map((r) => r.bindings.R)));
    const restsOn = (rel: string) => under(rel, (r) => !deps.has(r) && !(r in home) && !this.modelRels.has(r) && !declared.has(r) ? `it rests on ${plain(r).replace(/_/g, ' ')}, which nothing defines` : undefined, false);
    const unread = outs.map((o) => o.errors.length ? 'part of this cell was not read (its errors above)' : undefined);
    const seen = { failing: [] as string[][], blind: [] as string[][], unknown: [] as string[][] };   // the rows of the nevers, the unsures and unknown, as their terms
    // a cell's rule that met an expression it could not evaluate concluded nothing there, and the kernel said so only in its hole relation
    const holed = new Map<string, string>();
    for (const r of holesOf(f)) {
      const at = rules.get(/\$rule\((\w+)\)/.exec(r.H)?.[1] ?? '');
      if (!at || holed.has(at.rel)) continue;
      holed.set(at.rel, r.R);
      outs[at.cell].notes.push(`the rule for ${plain(at.rel).replace(/_/g, ' ')} met an expression it could not evaluate (${r.R}) and concluded nothing there${r.R === 'arith_type_error' ? `: arithmetic is on integers, with ${[...ARITH_OPS].join(' ')}, and the only string functions are ${[...STR_ARITY.keys()].join(', ')}` : ''}`);
    }
    const holedUnder = (rel: string) => under(rel, (r) => holed.has(r) ? `it rests on ${plain(r).replace(/_/g, ' ')}, whose rule could not evaluate an expression (${holed.get(r)})` : undefined, true);
    // a never over a cell's relation with exceptions (unless, differs from), every rule of which has a condition that finds no row on its own
    // (its variables apart): nothing reaches the exceptions, and the never holds whatever they say; the way a translation that wrote a name
    // where the model holds a string held. A rule with no exception whose condition finds nothing (no exec anywhere) is an answer, not this.
    // the conditions are matched against the evaluated store directly, stopping at the first row: a query would list every row of
    // relations as large as the model's own, for every never, and this only asks whether one exists (VACUITY_STEPS facts looked at at most)
    const VACUITY_STEPS = 200_000;
    /** Whether the conditions together find a row: true, false, or undefined when it cannot tell (a compound term, a book by variable, the steps spent). */
    const together = (pos: Lit[]): boolean | undefined => {
      let steps = VACUITY_STEPS;
      const ordered = [...pos].sort((a, b) => b.args.filter((t) => t.k !== 'v').length - a.args.filter((t) => t.k !== 'v').length);
      const go = (i: number, b: Map<string, string>): boolean | undefined => {
        if (i === ordered.length) return true;
        const l = ordered[i];
        if (l.persp.k !== 'a' || l.args.some((t) => t.k === 'f')) return undefined;
        const store = (base && !heads.has(l.rel) ? base : f).store, val = (t: Term) => t.k === 'v' ? b.get(t.name) : canonTerm(t);
        const pos = l.args.flatMap((t, k) => val(t) === undefined ? [] : [k]);
        const rows = (pos.length && store.indexed(l.rel, l.persp.name) ? store.argMatches(l.rel, l.persp.name, l.args.length, pos, pos.map((k) => val(l.args[k])!)) : null) ?? store.relPersp(l.rel, l.persp.name);
        let gaveUp = false;
        for (const r of rows) {
          if (--steps < 0) return undefined;
          if (r.args.length !== l.args.length) continue;
          const next = new Map(b);
          if (!l.args.every((t, k) => { const v = canonTerm(r.args[k]), w = t.k === 'v' ? next.get(t.name) : canonTerm(t); if (w === undefined) next.set((t as { name: string }).name, v); return w === undefined || w === v; })) continue;
          const x = go(i + 1, next);
          if (x) return true;
          if (x === undefined) gaveUp = true;
        }
        return gaveUp ? undefined : false;
      };
      return go(0, new Map());
    };
    /** The values a relation's column holds, each column read once, at most VACUITY_STEPS facts looked at. */
    const columns = new Map<string, Set<string>>();
    const column = (l: Lit, k: number): Set<string> => {
      const key = `${l.rel}[${(l.persp as { name: string }).name}]/${l.args.length}#${k}`;
      if (columns.has(key)) return columns.get(key)!;
      const out = new Set<string>();
      columns.set(key, out);
      let steps = VACUITY_STEPS;
      for (const r of (base && !heads.has(l.rel) ? base : f).store.relPersp(l.rel, (l.persp as { name: string }).name)) { if (--steps < 0) break; if (r.args.length === l.args.length) out.add(canonTerm(r.args[k])); }
      return out;
    };
    const plainOf = (c: string) => c.replace(/^["'`]|["'`]$/g, '');
    /** A value the column holds that `c` looks like a slip of: the same text as another kind (a name where the model holds a string),
     *  a letter or two apart, or one inside the other. A value simply not held now (`open` when every item is `done`) is none. */
    const near = (c: string, held: Set<string>): string | undefined => {
      const a = plainOf(c), far = (x: string, y: string) => { const d = Array.from({ length: y.length + 1 }, (_, j) => j); for (let i = 1; i <= x.length; i++) { let p = d[0]; d[0] = i; for (let j = 1; j <= y.length; j++) { const t = d[j]; d[j] = Math.min(d[j] + 1, d[j - 1] + 1, p + (x[i - 1] === y[j - 1] ? 0 : 1)); p = t; } } return d[y.length]; };
      return [...held].find((v) => { const b = plainOf(v); return b === a || far(a, b) <= Math.max(1, Math.floor(a.length / 4)) || Math.min(a.length, b.length) >= 4 && (a.includes(b) || b.includes(a)); });
    };
    /** Why a rule's conditions find no row because of a constant: the condition, the constant, and the value it looks like a slip of. */
    const slip = (pos: Lit[]): string | undefined => {
      // the constants first, which is cheap: most rules have none that looks like a slip, and then the conditions are not searched at all
      let why: string | undefined;
      for (const l of pos) {
        if (why || l.persp.k !== 'a') continue;
        for (const [k, t] of l.args.entries()) {
          if (t.k === 'v' || t.k === 'f') continue;
          const c = canonTerm(t), held = column(l, k);
          if (held.has(c)) continue;
          const v = near(c, held);
          if (!v) continue;
          let n = 0;
          const said = `${l.rel}[${l.persp.name}](${l.args.map((x) => x.k === 'v' ? `V_${n++}` : canonTerm(x)).join(', ')})`;
          const shown = (x: string) => /^[a-z]\w*$/.test(x) ? `\`${x}\`` : x;
          why = `its condition "${vocab.say(said)?.replace(/\bV_\d+\b/g, 'some') ?? said}" finds no row: ${shown(c)} is not a value there, ${shown(v)} is`;
          break;
        }
      }
      return why && together(pos) === false ? why : undefined;
    };
    const vacuous = (rel: string): string | undefined => {
      const rs = bodies.get(rel) ?? [];
      if (!rs.length || !rs.some((r) => r.excepts)) return;
      const why = rs.map((r) => slip(r.pos));
      if (why.some((x) => !x)) return;
      return `holds over nothing: ${why[0]}, so its exceptions are never tested`;
    };
    // a constant no fact mentions matches nothing, and a never over it holds whatever the code does; a rule's constants are facts too, in its reflection
    let known: Set<string> | null = null;
    const atoms = (): Set<string> => { if (!known) { known = new Set(); for (const w of worlds) if (!remote(w)) for (const r of w.store.allFacts()) atomsIn(r.args, known); } return known; };
    const named = (x: string) => atoms().has(x) || worlds.some((w) => holding(w, { atom: x }, 1)?.length);
    const nameless = (lit: string, text: string): string | undefined => {
      let l: ReturnType<typeof parseLiteral>;
      try { l = parseLiteral(lit); } catch { return; }
      const want = atomsIn(l.args);
      if (!want.size) return;
      const name = [...want].find((x) => !named(x));
      if (!name) return;
      // the sentence that names a node by this name, the node one the asked relation holds first, the shortest, a conclusion over a given fact
      const held = new Set<string>();
      if (l.persp.k === 'a') for (const w of worlds) for (const r of w.store.relPersp(l.rel, l.persp.name)) atomsIn(r.args, held);
      const rank = (r: FactRec) => [r.args.some((t) => t.k === 'a' && held.has(t.name)) ? 0 : 1, r.args.length, r.base ? 1 : 0];
      const before = (a: number[], b: number[]) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2];
      let by: FactRec | undefined;
      for (const w of worlds) for (const r of holding(w, { string: name }) ?? w.store.allFacts()) {
        if (!r.args.some((t) => t.k === 's' && t.v === name) || !r.args.some((t) => t.k === 'a' && t.name in nodes)) continue;
        if ((!by || before(rank(r), rank(by)) < 0) && vocab.say(r.key)) by = r;
      }
      const v = 'FGHJK';
      const asked = by && vocab.say(`${by.rel}[${by.persp}](${by.args.map((t, j) => t.k === 's' && t.v === name ? canonTerm(t) : v[j] ?? `X${j}`).join(', ')})`);
      const byName = asked ? `as in: ${asked}` : 'with a sentence npm run nb -- vocab lists';
      return `\`${name}\` names nothing in the model, so this line cannot match: ${Object.keys(files).length ? `a thing of the code is a node, not its name; ask with a variable (${text.split(`\`${name}\``).join('X')}) or by name, ${byName}` : `check the spelling${asked ? `, or ask by name, ${byName}` : ''}`}`;
    };
    /** Why a question in English over a sentence rules conclude finds nothing (E17): each rule's conditions, and the furthest of them whynot
     *  finds a row stops at, with the rows it stops for. */
    const emptied = (lit: string): string | undefined => {
      let y: { holds: boolean; text: string };
      try { y = w.whynot(lit, { depth: 1 }); } catch { return; }
      if (y.holds) return;
      const say = (x: string) => plain(vocab.sayAll(x)).replace(/ ?@(?:tick \d+|now)\b/g, '').replace(/, in the [\w ]+$/, '').replace(/\?_\$\d+(?:#\d+)?/g, 'something').replace(/\?([A-Z]\w*)(?:#\d+)?/g, '$1');
      const top = (s: string) => { const out: string[] = []; let depth = 0, from = 0; for (let k = 0; k < s.length; k++) { if ('([{'.includes(s[k])) depth++; else if (')]}'.includes(s[k])) depth--; else if (s[k] === ',' && !depth) { out.push(s.slice(from, k).trim()); from = k + 1; } } return [...out, s.slice(from).trim()]; };
      const rules: { head: string; body: string[]; stops: [number, string][] }[] = [];
      for (const l of y.text.split('\n')) {
        let m;
        if ((m = /^\s*rule \w+: (.*?) :- (.*)$/.exec(l))) rules.push({ head: m[1], body: top(m[2]), stops: [] });
        else if (rules.length && (m = /failed premise: (.*)$/.exec(l))) {
          const r = rules[rules.length - 1], p = m[1], blocked = /^not .* -- blocked: (.*) holds$/.exec(p), rel = /^(?:not )?(\w+)/.exec(p)?.[1];
          r.stops.push([r.body.findIndex((b) => b.replace(/^not /, '').startsWith(rel + '[') || b.replace(/^not /, '').startsWith(rel + '(')), blocked ? say(blocked[1]) : p.startsWith('[') ? p : `nothing says ${say(p)}`]);
        }
      }
      return rules.map((r) => {
        const last = Math.max(-1, ...r.stops.map(([k]) => k)), stops = [...new Set(r.stops.filter(([k]) => k === last).map(([, s]) => s))];
        return `"${say(r.head)}" needs ${r.body.map(say).join(' and ')}${stops.length ? `; it stops ${stops.length > 1 ? `for ${stops.length}` : 'at'}: ${stops.slice(0, 5).join(' · ')}${stops.length > 5 ? ' · …' : ''}` : ''}`;
      }).join('; or ') || undefined;
    };
    parts.forEach((_, i) => {
      if (refused.has(i)) return;
      for (const a of asks[i]) {
        // what a line of the cell says is said on that line: under a bare cell, when the line is the prose's
        const e0 = outs[i].errors.length, n0 = outs[i].notes.length;
        try {
          if (!a.lit) { const s = a.text.replace(/^\S+\s+/, ''), w = a.unread ? undefined : bare(s, vocab); outs[i].errors.push(`${a.text}: ${a.unread ?? (w ? BARE(w) : theVariable(s, (x) => !!vocab.literal(x)) ?? 'no sentence reads this question')}`); continue; }
          const blanks = a.q ? [] : [...a.text.replace(/`[^`]*`|"[^"]*"/g, '').matchAll(/\b[A-Z][A-Za-z0-9]*[a-z][A-Za-z0-9]*\b/g)].map((x) => x[0]).filter((x) => new RegExp(`\\b${x}\\b`).test(a.lit) && named(x.toLowerCase()));
          for (const x of blanks) outs[i].notes.push(`${a.text}: ${x} is read as a blank, which matches anything; \`${x.toLowerCase()}\` is a name here, and a name is in backticks`);
          if (a.kind === 'excise' || a.kind === 'draw') continue;
          const english = a.q && { line: a.q.line, note: a.q.note };
          if (a.q?.blank) {
            const b = a.q.blank, over = base && !heads.has(relOf(a.lit)) ? base : f, q = over.query(owned(b.lit));
            outs[i].errors.push(`${a.text}: ${b.say([...new Set(q.rows.map((r) => r.bindings[b.v]).filter(Boolean).map((x) => x.startsWith('"') ? unquote(x) : x))])}`); continue;
          }
          try {
            if (a.kind === 'why') { const y = w.why(a.lit), whole = y.ok && y.text.includes('[lemma') ? w.why(a.lit, { all: true }) : y; outs[i].lines.push({ unasked: unread[i], kind: 'why', text: a.text, lit: a.lit, rows: [], total: 0, ok: y.ok, why: plain(vocab.sayAll(y.text)), chain: y.ok ? chainOf(whole.ok ? whole.text : y.text, nodes, (k) => plain(vocab.say(k) ?? k)) : undefined, proof: y.ok ? this.explain(a.lit) : undefined, note: nameless(a.lit, a.text), english }); continue; }
            if (a.kind === 'whynot') { const y = w.whynot(a.lit, { all: this.rows === Infinity }); outs[i].lines.push({ unasked: unread[i], kind: 'whynot', text: a.text, lit: a.lit, rows: [], total: 0, ok: !y.holds, why: plain(vocab.sayAll(y.text)), files: byFile(a.lit), note: nameless(a.lit, a.text), english }); continue; }
          } catch (e) { outs[i].errors.push(`${a.text}: ${(e as Error).message}`); continue; }
          if (conjunction(a.lit)) { outs[i].errors.push(`${a.text}: a question is one literal; write a rule that joins these and ask its head`); continue; }
          if (this.foreign.has(relOf(a.lit)) && !/^\w+\[/.test(a.lit)) { outs[i].lines.push({ unasked: NOT_OURS(relOf(a.lit), home), kind: a.kind, text: a.text, lit: a.lit, rows: [], total: 0, ok: false }); continue; }
          const q = (base && !heads.has(relOf(a.lit)) ? base : f).query(a.lit);
          if (q.error) { outs[i].errors.push(`${a.text}: ${q.error}`); continue; }
          const rows = q.rows.slice(0, this.rows).map((r) => { const literal = ground(a.lit, r.bindings); return { literal: plain(literal), sentence: plain(vocab.say(literal) ?? literal) }; });
          if (a.kind === 'never' || a.kind === 'unsure') seen[a.kind === 'never' ? 'failing' : 'blind'].push(...q.rows.map((r) => Object.values(r.bindings)));
          const note = !q.unpopulatable && (holedUnder(relOf(a.lit)) || a.kind !== 'unsure' && nameless(a.lit, a.text) || a.kind === 'never' && !q.rows.length && vacuous(relOf(a.lit))) || (q.unpopulatable ? `nothing in the model can put a row here: ${elsewhere(a.lit, this.model + '\n' + all) ?? 'check the name, the book and the number of arguments'}` : q.partial ? 'the budget ran out before every answer was found' : undefined);
          const above = outs[i].lines[outs[i].lines.length - 1];
          if (a.kind === 'unsure' && above?.kind === 'never') { above.unsure = { text: a.text, lit: a.lit, rows, total: q.rows.length }; if (note) above.note = note; continue; }
          const counted = a.q?.count && new Set(q.rows.map((r) => r.bindings[a.q!.count!])).size;
          const empty = !note && a.q && a.kind === 'answers' && !q.rows.length ? emptied(a.lit) : undefined;
          const headline = a.q?.yesno ? (q.rows.length ? 'yes' : 'no') : counted !== undefined ? `${counted} ${counted === 1 || !a.q!.noun ? a.q!.noun ?? '' : plural(a.q!.noun)}`.trim() : empty ? 'none' : undefined;
          outs[i].lines.push({ unasked: unread[i] ?? restsOn(relOf(a.lit)), kind: a.kind, text: a.text, lit: a.lit, rows, total: q.rows.length, ok: a.kind === 'never' ? q.rows.length === 0 && !q.unpopulatable : true, note: a.kind === 'unsure' ? 'an unsure line says what the never line just above it cannot see' : note || empty, ...(english && { english: { ...english, ...(headline && { headline }) } }) });
        } finally {
          if (a.at !== undefined) { const at = outs[i].at ??= {}; for (const m of [...outs[i].errors.slice(e0), ...outs[i].notes.slice(n0)]) if (!(m in at)) at[m] = a.at; }
        }
      }
    });
    const excised = new Map<number, { world: Rofl; failing: string[][] }>();
    // what if: a cell's `excise F` lines take those facts out of the world every line was asked over, and say which lines' answers move
    parts.forEach((_, i) => {
      const cut = asks[i].filter((a) => a.kind === 'excise' && a.lit);
      if (!cut.length || refused.has(i)) return;
      let g: Rofl;
      try {
        const r = this.engine.excised(f, cut.map((a) => a.lit), { budget: BUDGET, stop });
        r.errors.forEach((e) => outs[i].errors.push(`${cut[0].text}: ${e}`));
        g = r.world; partial ||= g.store.partialEval;
      } catch (e) { outs[i].errors.push(`${cut[0].text}: ${(e as Error).message}`); return; }
      const rows: Row[] = [], failing: string[][] = [];
      excised.set(i, { world: g, failing });
      const said = (lit: string) => plain(vocab.say(lit) ?? lit);
      parts.forEach((_, j) => {
        if (refused.has(j)) return;
        for (const a of asks[j]) {
          if (!['answers', 'never', 'unsure'].includes(a.kind) || !a.lit || conjunction(a.lit)) continue;
          const set = (w: Rofl) => new Set(w.query(a.lit).rows.map((r) => ground(a.lit, r.bindings)));
          const was = set(f), now = set(g);
          if (a.kind === 'never') failing.push(...g.query(a.lit).rows.map((r) => Object.values(r.bindings)));
          const gone = [...was].filter((x) => !now.has(x)), come = [...now].filter((x) => !was.has(x));
          if (!gone.length && !come.length) continue;
          rows.push({ literal: a.lit, sentence: `${a.text}: ${was.size} -> ${now.size}` });
          for (const x of gone.slice(0, 10)) rows.push({ literal: x, sentence: `  no longer: ${said(x)}` });
          for (const x of come.slice(0, 10)) rows.push({ literal: x, sentence: `  now also: ${said(x)}` });
        }
      });
      const text = cut.map((a) => a.text).join('; ');
      outs[i].lines.push({ unasked: unread[i], kind: 'excise', text, lit: cut.map((a) => a.lit).join(', '), rows, total: rows.filter((r) => !r.sentence.startsWith('  ')).length, ok: true, note: rows.length ? undefined : 'no line of this notebook answers differently' });
    });
    // a picture: the view facts the cells concluded, tagged with what the run knows of them
    if (asks.some((as, i) => !refused.has(i) && as.some((a) => a.kind === 'draw'))) {
      const lostFiles = new Set(unresolved.map((u) => u.slice(0, u.search(/:\d+ /))));
      seen.blind.push(Object.keys(nodes).filter((id) => lostFiles.has(nodes[id].file)));
      for (const lit of ['unknown[epistemic](X)', 'unknown(X)']) { const q = f.query(lit); if (!q.error) seen.unknown.push(...q.rows.map((r) => [r.bindings.X])); }
    }
    // a picture's word the model names too is read where the notebook wrote it, as the picture's
    const pic = (lit: string) => this.pictures.includes(relOf(lit)) ? PIC + lit : lit;
    const world = (r: Rofl, proofsOf: Rofl): World => ({
      rows: (lit) => { lit = pic(lit); const q = (base && r === f && !heads.has(relOf(lit)) ? base : r).query(lit); return q.error || q.unpopulatable ? null : q.rows.map((x) => x.bindings); },
      from: (lit) => {
        const wit = proofsOf.store.witnessOf(keyOf(pic(lit))); if (!wit) return null;
        const keys = wit.prems.flatMap((p) => p.t === 'fact' ? [p.key] : []);
        return { said: keys.map((k) => plain(vocab.say(k) ?? k)), terms: keys.flatMap((k) => parseLiteral(k).args.map(canonTerm)) };
      },
      label: (t) => nodes[t] ? { label: nodes[t].label, at: [`${nodes[t].file}:${nodes[t].line}`] } : { label: termText(t) },
    });
    // a proof: the facts under each why of the cell, from the witnesses of the run
    const proven = (r: Rofl): Proven => (k) => r.store.has(k) ? { said: plain(vocab.say(k) ?? k), prems: r.store.witnessOf(k)?.prems.flatMap((p) => p.t === 'fact' ? [p.key] : []) ?? [], terms: parseLiteral(k).args.map(canonTerm) } : null;
    parts.forEach((_, i) => {
      if (refused.has(i)) return;
      const goals = asks[i].filter((x) => x.kind === 'why').flatMap((x) => { try { return [keyOf(x.lit)]; } catch { return []; } });
      const picture = (kind: DrawKind, r: Rofl, proofsOf: Rofl, own?: OwnKind) => kind === 'proof' && !own ? proofView(goals, proven(proofsOf), world(r, proofsOf).rows('collapsed(A)')?.map((b) => termText(b.A)) ?? []) : collect(kind, world(r, proofsOf), own);
      for (const a of asks[i].filter((x) => x.kind === 'draw')) {
        // `draw K`, or `draw K in F`: the view of the frame F alone (draw.ts scoped)
        const dm = /^([a-z][a-z0-9_]*)(?:\s+in\s+(?:the frame\s+)?`?([\w.:-]+)`?)?$/.exec(a.lit.trim());
        // a kind of the notebook's own: one its vocabulary declares (domains/cs/hci/visual/kind), drawn like the kind it names or as its own facts
        const own = dm && !KINDS.includes(dm[1] as DrawKind) ? ownKind(dm[1], world(f, w)) ?? undefined : undefined;
        if (!dm || !KINDS.includes(dm[1] as DrawKind) && !own) { outs[i].errors.push(`${a.text}: draw takes ${KINDS.join(', ')} or a kind of the notebook's own (@kind: "A picture kind K reads R with N places"), and after it "in F" for the marks in the frame F alone`); continue; }
        const kind = own ? own.like ?? 'own' : dm[1] as DrawKind, only = dm[2], cut = excised.get(i);
        let view = scoped(picture(kind, f, w, own), only);
        status(view, seen);
        if (cut) { const after = scoped(picture(kind, cut.world, cut.world, own), only); status(after, { ...seen, failing: cut.failing }); view = diff(view, after); }
        if (partial) view.notes.push('the run stopped at its limit, so marks may be missing');
        outs[i].lines.push({ unasked: unread[i], kind: 'draw', text: a.text, lit: a.lit, rows: [], total: Object.keys(view.marks).length, ok: true, view });
      }
    });
    lap('ask');
    return done();
  }

  /** The code's facts, scanned once per text of the files. */
  private code(files: Record<string, string>, data: string[]): Scanned {
    const same = this.scanned && sameText(this.scanned.files, files) && this.scanned.data.join('\0') === data.join('\0');
    if (same) return this.scanned!;
    return this.scanned = { files: { ...files }, data: [...data], ...codeFacts(files, data, this.fileScans) };
  }

  /** The model evaluated over the code, asked `cone` (undefined: every rule), once per text of the files: a kept world asked less answers as it is,
   *  one asked more grows its cone over what it holds. */
  private evaluated(sc: Scanned, cone: Set<string> | undefined, stop?: Stop): Rofl {
    const walls = { budget: BUDGET, stop, name: this.keepAs }, had = this.baseAsks, was = this.baseOf;
    let kept = was === sc ? this.base : this.base && was && this.engine.edited ? this.engine.edited(this.base, ...moved(was, sc), walls) ?? null : null;
    this.base = null;
    if (kept?.store.partialEval) kept = null;
    this.how = !kept ? 'evaluated' : was === sc ? 'kept' : 'edited';
    let b: Rofl;
    if (kept && (!had || cone && [...cone].every((r) => had.has(r)))) b = kept;
    else if (kept && cone) b = this.engine.asked(kept, [...cone].filter((r) => !had!.has(r)), walls);
    else b = this.engine.evaluated(this.core!, this.model, cone ? [...sc.lines, asksOf(cone)] : sc.lines, walls);
    if (b !== kept) this.baseAsks = cone && had && kept ? new Set([...had, ...cone]) : cone;
    this.baseOf = sc;
    return b.store.partialEval ? b : this.base = b;   // a world cut short is not kept for the next run
  }

  /** A proof as steps (playground/fold.ts), by the section of the model or the notebook cell each rule sits in. */
  explain(literal: string): Step | string {
    if (!this.last) return 'run the book first';
    return fold(this.last.store, this.reown(literal), {
      concernOf: (rid, key) => this.concerns.rules[rid] ?? this.notebook.get(rid) ?? this.concerns.rels[relOf(key)] ?? '',
      say: (key) => plain(this.vocab.say(key) ?? key),
      entities: NODE,
      own: (c) => c.startsWith('notebook'),
    });
  }

  /** The rows of a literal over the last run, null where nothing can put a row there. */
  query(literal: string): Record<string, string>[] | null {
    if (!this.last) return null;
    const q = this.last.query(this.reown(literal));
    return q.error || q.unpopulatable ? null : q.rows.map((r) => r.bindings);
  }

  /** `why` over the last run, without running again. */
  why(literal: string): string { return this.whyOf(literal).text; }

  /** `why` over the last run, and the chain of the value it explains. */
  whyOf(literal: string): { text: string; chain: string[] } {
    if (!this.last) return { text: 'run the book first', chain: [] };
    const y = this.last.why(this.reown(literal));
    return { text: plain(this.vocab.sayAll(y.text)), chain: y.ok ? chainOf(y.text, this.scanned?.nodes ?? {}, (k) => plain(this.vocab.say(k) ?? k)) : [] };
  }
}

/** A lowercase word where a name is wanted: the sentence reads once that one word is in backticks. */
function bare(s: string, vocab: Vocabulary): string | undefined {
  for (const m of s.matchAll(/(?<![`\w"])[a-z][\w-]*(?![`\w"])/g)) if (vocab.literal(s.slice(0, m.index) + '`' + m[0] + '`' + s.slice(m.index + m[0].length))) return m[0];
}
const BARE = (w: string) => `${w} is not a sentence word here: names go in backticks: \`${w}\``;

/** What the reader could not read, in the writer's words, not its own (FACT, TABLE, DECLARED, AGAIN). */
function unreadSaid(u: string, vocab: Vocabulary): string {
  const [kind, ...rest] = u.split(' '), t = rest.join(' ');
  if (kind === 'FACT') {
    const odd = /`([^`]*[^\w`$][^`]*)`/.exec(t), w = bare(t, vocab);
    return odd ? `not read (list item): ${t}: \`${odd[1]}\` is not a name; a name in backticks is one word, like \`${odd[1].replace(/\W+/g, '_')}\``
      : w ? `not read (list item): ${t}: ${BARE(w)}` : `not read (list item): ${t}`;
  }
  if (kind === 'TABLE') return `not read: the table ${t}: a table of facts goes under a line like "\`rel\` lists:"`;
  if (kind === 'DECLARED') return `not read: under "Declared as facts:": ${t}`;
  if (kind === 'AGAIN') { const [n, ...said] = rest; return `${said.join(' ')}: already declared at line ${n}: a sentence is declared once`; }
  return `not read: ${kind === 'HEAD' ? t : u}`;
}

/** What the translator of a plain-language cell may say: each relation the scanner gives or the model's rules conclude, as the sentence the reader reads it in,
 *  with a noun before each variable, `a call C resolves to a function F`, the sentence of a signature first where one is written;
 *  and the functions a condition may compute with, `L is the length of T`. `rels`: the relation of each sentence. */
export function translatorVocab(model: string, phrases: string): { vocab: string[]; functions: string[]; rels: string[] } {
  const v = new Vocabulary(); v.addText(phrases);
  const rels = new Set(['ast_node', 'ast_line', 'ast_child', 'ast_attr', ...booksOf(model).keys()]);
  const VALUE = new Set(['key', 'name', 'file', 'index', 'text', 'kind', 'line', 'attribute', 'number', 'score', 'value', 'child']);
  const vocab: string[] = [], of: string[] = [];
  for (const rel of [...rels].sort()) {
    const ts = v.templates.filter((t) => t.rel === rel);
    for (const t of rel.startsWith('ast_') ? ts.slice(1) : ts.slice(0, 1)) {
      const sig = /\((.*)\)$/.exec(t.src)?.[1].split(/,\s*/) ?? [];
      const holes = t.parts.filter((p) => p.t === 'hole') as { i: number; noun: string }[];
      const names = new Map<number, string>();
      for (const h of holes) {
        let n = /([A-Z]\w*)(?::\d+)?$/.exec(sig.find((x) => x.endsWith(`:${h.i}`)) ?? sig[h.i] ?? '')?.[1] ?? h.noun[0].toUpperCase();
        while ([...names.values()].includes(n)) n += String(h.i);
        names.set(h.i, n);
      }
      // a value (a name, a kind, a line) is written as its variable; anything else with the noun that says what it is
      const term = (h: { i: number; noun: string }) => VALUE.has(h.noun) ? names.get(h.i)! : `${/^[aeiou]/.test(h.noun) ? 'an' : 'a'} ${h.noun} ${names.get(h.i)}`;
      vocab.push(t.parts.map((p) => p.t === 'text' ? p.s : p.t === 'hole' ? term(p) : '').filter(Boolean).join(' ')); of.push(rel);
    }
  }
  const NAME: Record<string, string> = { text: 'T', index: 'I', number: 'N' };
  const functions = v.funs.map((t) => {
    const used: string[] = [];
    const name = (noun: string) => { let n = NAME[noun] ?? noun[0].toUpperCase(); while (used.includes(n)) n += '2'; used.push(n); return n; };
    return 'R is ' + t.parts.map((p) => p.t === 'text' ? p.s : p.t === 'hole' ? name(p.noun) : '').filter(Boolean).join(' ') + `   (${t.rel})`;
  });
  return { vocab, functions, rels: of };
}

/** What each rule is about, for folding a proof into steps: the numbered section of the model file it sits in, `dataflow: construction`.
 *  A rule is known by the id the kernel gives it, so a proof's witness names its section; a relation falls back to the first section concluding it. */
export function concernsOf(files: [string, string][]): Concerns {
  const concerns: Concerns = { rules: {}, rels: {} };
  for (const [f, text] of files) {
    for (const part of text.split(/^-- (?=\d+\. )/m).slice(1)) {
      const t = part.slice(0, part.indexOf('\n')).replace(/^\d+\. /, '').split(/ — |: |, |\. /)[0].replace(/[.`]/g, '').trim();
      const label = `${f.replace(/^.*\/|\.rofl$/g, '').replace(/^js-/, '')}: ${t.split(' ').map((w, i) => (/[A-Z]/.test(w) && w === w.toUpperCase()) || i === 0 ? w.toLowerCase() : w).join(' ')}`;
      for (const c of parseProgram(part.slice(part.indexOf('\n') + 1))) {
        if (!c.body.length) continue;
        concerns.rules[ruleIdOf(c)] ??= label;
        concerns.rels[c.head.rel] ??= label;
      }
    }
  }
  return concerns;
}

const page = new Host();
export const init = page.init.bind(page), run = page.run.bind(page), explain = page.explain.bind(page), why = page.why.bind(page);
