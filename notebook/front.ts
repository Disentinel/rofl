// What a notebook is before anything runs: its front matter, its cells, and the files a host must read for it. No I/O, no dependencies.
// A notebook is a world written as Markdown (`X.rofl.md`); the fenced ```rofl, ```datalog and ```natural blocks are its cells.

/** The JS model, which is `@js`: the roles it needs (domains/cs/software/code/roles/roles.files), then domains/cs/software/code/js/js.files (scripts/goldens.ts holds the two to each other) and what `rofl scan` reads: structure, dataflow, calls, control flow, effects, globals, the host and the module graph between the files. */
export const MODEL_FILES = ['boot.rofl', 'domains/cs/software/code/roles/roles.rofl', 'domains/cs/software/code/js/facts/model-units.rofl',
  'domains/cs/software/code/js/facts/js-callgraph.rofl', 'domains/cs/software/code/js/facts/js-modules.rofl',
  'domains/cs/software/code/js/facts/js-effects.rofl', 'domains/cs/software/code/js/facts/js-globals.rofl', 'domains/cs/software/code/js/facts/js-host.rofl', 'domains/cs/software/code/js/facts/js-host-surface.rofl', 'domains/cs/software/code/js/facts/js-lib-surface.rofl', 'domains/cs/software/code/js/facts/js-attrs.rofl',
  'domains/cs/software/code/js/rules/js-structure.rofl', 'domains/cs/software/code/js/rules/js-dataflow.rofl', 'domains/cs/software/code/js/rules/js-model.rofl', 'domains/cs/software/code/js/rules/js-callgraph.rofl', 'domains/cs/software/code/js/rules/js-controlflow.rofl',
  'domains/cs/software/code/js/rules/js-effects.rofl', 'domains/cs/software/code/js/rules/js-globals.rofl', 'domains/cs/software/code/js/rules/js-host.rofl', 'domains/cs/software/code/js/rules/js-ambient.rofl', 'domains/cs/software/code/js/rules/js-attrs.rofl', 'domains/cs/software/code/js/rules/js-modules.rofl',
  'domains/cs/software/code/js/rules/js-concat.rofl', 'domains/cs/software/code/js/rules/js-surface.rofl',
  'domains/cs/software/code/graph/effects/vocabulary.rofl', 'domains/cs/software/code/graph/effects/typescript.rofl', 'domains/cs/software/code/js/rules/js-api-effects.rofl',
  'domains/cs/software/code/js/rules/js-declared-host.rofl',
  'domains/cs/software/code/js/rules/js-es-effects.rofl',
  'domains/cs/software/code/js/rules/js-taint-checks.rofl', 'domains/cs/software/code/js/rules/js-taint.rofl', 'domains/cs/software/code/js/rules/js-errors.rofl', 'domains/cs/software/code/js/rules/js-would-catch.rofl', 
  'domains/cs/software/code/concurrency/races.rofl',
  'domains/cs/software/code/js/rules/js-concurrency.rofl', 'domains/cs/software/code/js/rules/js-races.rofl', 'domains/cs/software/code/js/rules/js-guards.rofl', 'domains/cs/software/code/js/rules/js-types.rofl', 'domains/cs/software/code/js/rules/js-fields.rofl', 'domains/cs/software/code/js/rules/js-search.rofl',
  'domains/cs/software/code/js/rules/js-text.rofl', 'domains/cs/software/code/js/rules/js-bundles.rofl', 'domains/cs/software/code/js/rules/js-jsx.rofl', 'domains/cs/software/code/js/rules/js-prototypes.rofl', 'domains/cs/software/code/js/rules/js-named-calls.rofl', 'domains/cs/software/code/js/rules/js-walk.rofl', 'domains/cs/software/code/js/rules/js-walk-objects.rofl', 'domains/cs/software/code/js/rules/js-walk-sources.rofl', 'domains/cs/software/code/js/rules/js-walk-closures.rofl', 'domains/cs/software/code/js/rules/js-walk-arms.rofl', 'domains/cs/software/code/js/rules/js-walk-lists.rofl', 'domains/cs/software/code/js/rules/js-walk-rows.rofl', 'domains/cs/software/code/js/rules/js-walk-literals.rofl', 'domains/cs/software/code/js/rules/js-walk-questions.rofl', 'domains/cs/software/code/js/rules/js-walk-copies.rofl', 'domains/cs/software/code/js/rules/js-walk-throws.rofl', 'domains/cs/software/code/js/rules/js-walk-forms.rofl', 'domains/cs/software/code/js/rules/js-walk-options.rofl', 'domains/cs/software/code/js/rules/js-walk-keys.rofl', 'domains/cs/software/code/js/rules/js-walk-tables.rofl', 'domains/cs/software/code/js/rules/js-walk-origins.rofl', 'domains/cs/software/code/js/rules/js-walk-effects.rofl', 'domains/cs/software/code/js/rules/js-libraries.rofl', 'domains/cs/software/code/js/rules/js-walk-values.rofl', 'domains/cs/software/code/js/rules/js-walk-language.rofl', 'domains/cs/software/code/js/rules/js-walk-promises.rofl', 'domains/cs/software/code/js/rules/js-walk-proxy.rofl', 'domains/cs/software/code/js/rules/js-walk-made.rofl', 'domains/cs/software/code/js/rules/js-walk-derived.rofl', 'domains/cs/software/code/js/rules/js-walk-container.rofl', 'domains/cs/software/code/js/rules/js-walk-own-names.rofl', 'domains/cs/software/code/js/rules/js-walk-wrapped.rofl', 'domains/cs/software/code/js/rules/js-walk-paths.rofl', 'domains/cs/software/code/js/rules/js-answers.rofl', 'domains/cs/software/code/js/rules/js-effect-under.rofl',
  'domains/cs/software/code/js/oxc-roles.rofl'];
/** What a notebook host loads: the model, and oxc-to-code.rofl so a cell's own rules may still name ast_node, ast_child, ast_attr, ast_line and ast_file. */
export const NB_MODEL_FILES = [...MODEL_FILES, 'domains/cs/software/code/js/oxc-to-code.rofl'];
export const PHRASE_FILES = ['facts/phrases.rofl', 'domains/cs/software/code/js/facts/js-phrases.rofl'];

/** The libraries of pictures ROFL ships, each at its version: domains/cs/hci/visual/NAME holds its manifest (library.rofl), NAME.files and NAME.rofl.md,
 *  the words a notebook draws `draw NAME` in. `reads:` names one as `'@NAME'`, `'@cs/hci/visual/NAME'` or with a requirement, `'@NAME@^1.0'`, as
 *  `rofl ask` names a model library; scripts/goldens.ts holds this list to the manifests. */
export const VIEW_LIBRARIES: Record<string, string> = Object.fromEntries(['ask', 'atlas', 'blocks', 'flowchart', 'graph', 'kind', 'lesson', 'motion', 'notation', 'scene', 'space', 'stage', 'style', 'table', 'terrain', 'time', 'tour', 'viewpoints'].map((v) => [v, '1.0.0']));
/** What ROFL ships for a notebook to read: the picture libraries, and the inquiry rules named as `rofl:rules/inquiry/epistemic.rofl`, that file
 *  of the tree or of the installed package. */
export const SHIPPED = [...Object.keys(VIEW_LIBRARIES).map((v) => `domains/cs/hci/visual/${v}/${v}.rofl.md`),
  ...['epistemic', 'intents', 'obligations', 'ontology', 'perspectives', 'terminology'].map((r) => `rules/inquiry/${r}.rofl`)];
/** Whether a version meets a requirement as Cargo writes it: `^1.2` (the default), `~1.2`, `=1.2.3`, `*`. */
export function meets(version: string, req: string): boolean {
  const [op, rest] = /^[\^~=]/.test(req) ? [req[0], req.slice(1)] : req === '*' ? ['*', ''] : ['^', req];
  if (op === '*') return true;
  const v = version.split('.').map(Number), r = rest.split('.').map(Number);
  if (r.some((x) => !Number.isInteger(x))) return false;
  const cmp = () => { for (let i = 0; i < 3; i++) if ((v[i] ?? 0) !== (r[i] ?? 0)) return (v[i] ?? 0) - (r[i] ?? 0); return 0; };
  if (op === '=') return r.every((x, i) => v[i] === x);
  if (cmp() < 0) return false;
  return op === '~' ? v[0] === r[0] && (r.length < 2 || v[1] === r[1]) : v[0] === r[0] && (r[0] !== 0 || v[1] === r[1]);
}
/** A key of what a notebook reads that is read as a notebook: a `.rofl.md`, or a library of pictures, `@NAME`. */
export const readAsNotebook = (k: string) => k.endsWith('.rofl.md') || k.startsWith('@');
/** A `reads:` name's file from the root of the tree: undefined for a path, which the notebook's folder resolves; null for a `@` or `rofl:` name
 *  ROFL does not ship, or a requirement its version does not meet. */
export const builtin = (name: string): string | null | undefined => {
  if (name.startsWith('@')) {
    const m = /^@(?:(?:cs\/hci\/)?visual\/)?(\w+)(?:@(.+))?$/.exec(name), v = m && VIEW_LIBRARIES[m[1]];
    return v && (!m[2] || meets(v, m[2])) ? `domains/cs/hci/visual/${m[1]}/${m[1]}.rofl.md` : null;
  }
  return name.startsWith('rofl:') ? SHIPPED.find((v) => v.startsWith('rules/') && name === `rofl:${v}`) ?? null : undefined;
};
export const NOT_BUILTIN = (name: string) => `${name}: not a library or a file shipped with ROFL, which are ${Object.entries(VIEW_LIBRARIES).map(([v, n]) => `@${v} ${n}`).join(', ')}, ${SHIPPED.filter((v) => v.startsWith('rules/')).map((v) => `rofl:${v}`).join(', ')}`;

export type Front = { model: 'js' | 'none'; code: string[]; reads: string[]; keys: Record<string, string | string[]> };
export type CellKind = 'prose' | 'rofl' | 'datalog' | 'natural';
/** `line`: the file's line of the cell's first line; the prose cell is the whole file. */
export type NbCell = { index: number; kind: CellKind; line: number; text: string };

/** `key: value`, `key: [a, b]`, or `key:` followed by `- item` lines, between the two `---`. */
export function parseFront(text: string): Front {
  const keys: Record<string, string | string[]> = {};
  const lines = text.replace(/^\n+/, '').split('\n');
  if (lines[0] === '---') {
    let last = '';
    for (let i = 1; i < lines.length && lines[i] !== '---'; i++) {
      const item = /^\s+-\s+(.*)$/.exec(lines[i]);
      if (item && last) { const v = keys[last]; keys[last] = [...(Array.isArray(v) ? v : v ? [v] : []), unq(item[1])]; continue; }
      const m = /^(\w+):\s*(.*)$/.exec(lines[i]); if (!m) continue;
      last = m[1];
      const v = m[2].trim();
      keys[last] = /^\[.*\]$/.test(v) ? v.slice(1, -1).split(',').map(unq).filter(Boolean) : unq(v);
    }
  }
  const list = (k: string) => { const v = keys[k]; return Array.isArray(v) ? v : v ? [v] : []; };
  return { model: keys.model === 'js' ? 'js' : 'none', code: list('code'), reads: list('reads'), keys };
}

const unq = (v: string) => v.trim().replace(/^(["'])(.*)\1$/, '$2');

const FENCE = /^```\s*(\w*)\s*$/;
const KINDS = new Set(['rofl', 'datalog', 'natural']);

/** The prose (the whole file, which the reader reads for its sentences and whose fences it skips), then every fenced cell in order. */
export function cellsOf(text: string): NbCell[] {
  const cells: NbCell[] = [{ index: 0, kind: 'prose', line: 1, text }];
  const lines = text.split('\n');
  for (let i = 0; i < lines.length; i++) {
    const m = FENCE.exec(lines[i]); if (!m) continue;
    const start = i + 1; let j = start;
    while (j < lines.length && !/^```\s*$/.test(lines[j])) j++;
    if (KINDS.has(m[1])) cells.push({ index: cells.length, kind: m[1] as CellKind, line: start + 1, text: lines.slice(start, j).join('\n') });
    i = j;
  }
  return cells;
}

/** A natural cell that is answered: a rofl or a datalog cell follows it in the same section, no heading between. */
export const translated = (cells: NbCell[], c: NbCell): boolean => {
  const n = cells[c.index + 1];
  if (n?.kind !== 'rofl' && n?.kind !== 'datalog') return false;
  return cells[0].text.split('\n').slice(c.line + c.text.split('\n').length, n.line - 2).every((l) => !/^#/.test(l));
};

/** The files, from the root of the tree, whose text the kernel needs (the model over oxc's tree: every host that reads them runs the scanner): the model and the vocabulary it is read in. A rendered model's file is read in that model's words. */
export function libFiles(path: string, front: Front): { model: string[]; phrases: string[] } {
  const phrases = ['facts/phrases.rofl'];
  if (front.model === 'js' || /(^|\/)lang\/js\/docs\//.test(path)) phrases.push('domains/cs/software/code/js/facts/js-phrases.rofl');
  if (/(^|\/)docs\/rings\//.test(path)) phrases.push('facts/kernel-phrases.rofl', 'facts/ring1-phrases.rofl');
  return { model: front.model === 'js' ? NB_MODEL_FILES : ['boot.rofl'], phrases };
}

/** A `reads:` name of the file read as `from` (a key itself; '' for the notebook) as a key of Inputs.reads: a `rofl:` name as is, a path from the
 *  notebook's folder; a name in a shipped file is shipped beside it. */
export function readKey(from: string, name: string): string {
  if (name.startsWith('rofl:') || name.startsWith('@') || name.startsWith('/') || name.startsWith('~')) return name;
  const dir = from.replace(/[^/]*$/, '');
  return dir.startsWith('rofl:') ? `rofl:${normal(dir.slice(5) + name)}` : normal(dir + name);
}

/** The keys a notebook reads, and every `.rofl.md` it reads reads in turn, that `have` lacks: fetch them and ask again until none is left. */
export function unread(text: string, have: Record<string, string>): string[] {
  const seen = new Set<string>(), out: string[] = [];
  const walk = (from: string, t: string) => {
    for (const r of parseFront(t).reads) {
      const k = readKey(from, r);
      if (seen.has(k)) continue;
      seen.add(k);
      if (have[k] === undefined) out.push(k); else if (readAsNotebook(k)) walk(k, have[k]);
    }
  };
  walk('', text);
  return out;
}

/** `a/b/../c` -> `a/c`. */
/** A glob of `code:`, `*`, `?` and `**`, as a pattern over paths. */
export const globRe = (g: string) => new RegExp(`^${normal(g).split('/').map((s) => s === '**' ? '\u0000' : s.replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '[^/]*').replace(/\?/g, '[^/]')).join('/').replace(/\u0000\//g, '(?:.*/)?').replace(/\u0000/g, '.*')}$`);

export function normal(p: string): string {
  const out: string[] = [];
  for (const s of p.split('/')) { if (s === '..' && out.length && out[out.length - 1] !== '..') out.pop(); else if (s !== '.' && s !== '') out.push(s); }
  return (p.startsWith('/') ? '/' : '') + out.join('/');
}

/** A code file's name in the book: its path from the deepest directory holding the notebook and every code file, the same whoever runs it and from wherever. */
export function codeNames(nbPath: string, paths: string[]): Record<string, string> {
  const dirs = [nbPath, ...paths].map((p) => normal(p).split('/').slice(0, -1));
  let n = 0;
  while (dirs.every((d) => n < d.length && d[n] === dirs[0][n])) n++;
  return Object.fromEntries(paths.map((p) => [p, normal(p).split('/').slice(n).join('/')]));
}
