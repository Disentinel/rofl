// npm run test:nb runs this. A notebook answers a cell edit from the model it evaluated over the code once (playground/host.ts), and must answer
// what the whole world answers. Each notebook below takes one way out of that shortcut; with the guard it takes spoilt, its answers must differ.
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import { inputs } from '../notebook/cli.ts';

const ROOT = new URL('..', import.meta.url).pathname;
const FILE = path.join(ROOT, 'examples/notebook/small.rofl.md');
const PROBES: Record<string, string> = {
  none: '',
  model: 'completion_deferred(foo_statement, a_reason).\nknown_here(K) :- completion_known(K).\n? known_here(foo_statement)',
  asked: 'mine(N) :- fn_node[code](N).\n? mine(N)\n? has_return[code](F)',
  kernel: 'mine(N) :- fn_node[code](N).\nflat(R) :- edb(R).\n? flat(fn_node)',
  why: 'why unawaited(CALL)\nwhynot recurses(CALL)',
  agg: 'item(a).\nitem(b).\ntotal(N) :- N is count(X : item(X)).\nwhy total(2)\nwhynot total(3)',
};
const BREAK: Record<string, [string, string]> = {
  model: ['&& ![...heads].some((r) => this.modelRels.has(r) || sc.rels.has(r))', ''],
  asked: ['(base && !heads.has(relOf(a.lit)) ? base : f).query', 'f.query'],
  kernel: ['&& !over.some((r) => this.kernelRels.has(r))', ''],
  why: ['const one = (rel: string) => heads.has(rel) ? cells : model;', 'const one = (rel: string) => cells;'],
  agg: ['    recAny: (key: string) => byKey(key, (s) => s.recAny(key)),\n', ''],
};

/** The kernel, or a copy of it over a host with one guard spoilt. */
async function kernelOf(broken?: string): Promise<typeof import('../notebook/kernel.ts').Kernel> {
  if (!broken) return (await import('../notebook/kernel.ts')).Kernel;
  const dir = mkdtempSync(path.join(os.tmpdir(), 'nb-layers-'));
  const absolute = (from: string, t: string) => t.replace(/from '(\.\.?\/[^']+)'/g, (_, p) => `from '${path.join(ROOT, path.dirname(from), p)}'`);
  const [at, to] = BREAK[broken];
  const host = readFileSync(path.join(ROOT, 'playground/host.ts'), 'utf8');
  if (!host.includes(at)) throw new Error(`--break ${broken}: the guard is not in playground/host.ts any more`);
  writeFileSync(path.join(dir, 'host.ts'), absolute('playground/host.ts', host.replace(at, to)));
  writeFileSync(path.join(dir, 'kernel.ts'), absolute('notebook/kernel.ts', readFileSync(path.join(ROOT, 'notebook/kernel.ts'), 'utf8')).replace(/from '[^']*\/playground\/host\.ts'/, `from '${path.join(dir, 'host.ts')}'`));
  return (await import(path.join(dir, 'kernel.ts'))).Kernel;
}

const text = readFileSync(FILE, 'utf8'), { input } = inputs(FILE, text), rel = path.relative(ROOT, FILE);
const answersOver = (k: { run: (p: string, t: string, i: typeof input) => object }, t: string, over: typeof input) => JSON.stringify({ ...k.run(rel, t, over), ms: 0, cost: 0 }, (_, v) => typeof v === 'string' && v.includes('\n') ? v.replace(/\?_\$v\d+/g, '?_').split('\n').sort() : v);
// what a page evaluates: the whole model, on the TypeScript engine
const page = answersOver(new (await kernelOf())(), text, input);
if (/"status":"unread"/.test(page)) throw new Error(`a page does not evaluate the JS model: ${page.slice(0, 600)}`);
const call = /unawaited\((\w+)\)/.exec(page)?.[1];
if (!call) throw new Error(`no call of small.js is unawaited: ${page.slice(0, 600)}`);
PROBES.why = PROBES.why.replaceAll('CALL', call);
// the shortcut is the host's, not the model's: the rest runs over the part of the model the notebook reads
const PART = /boot|roles|model-units|js-(callgraph|structure|dataflow|model|controlflow|modules|globals|host|effects|attrs|ambient|surface|concat|phrases)\.rofl$|oxc-|phrases/;
for (const f of Object.keys(input.lib)) if (!PART.test(f)) input.lib[f] = '';
const withProbe = (cell: string) => cell ? `${text}\n\`\`\`datalog\n${cell}\n\`\`\`\n` : text;
/** what it says: not what the saying took, nor the number a nameless variable got, nor which premise of a rule a proof lists first (the order of its join) */
const answers = (k: { run: (p: string, t: string, i: typeof input) => object }, t: string) => answersOver(k, t, input);
const Kernel = await kernelOf();
const whole = new Kernel({ whole: true }), truth = Object.fromEntries(Object.entries(PROBES).map(([name, cell]) => [name, answers(whole, withProbe(cell))]));
if (/"status":"unread"/.test(truth.none)) throw new Error(`the whole world is not evaluated: ${truth.none.slice(0, 600)}`);
/** The probes a kernel answers otherwise than the whole world, run in order over one kernel, so every run after the first keeps the code's model. */
const differ = (k: { run: (p: string, t: string, i: typeof input) => object }, names: string[]) => names.filter((name) => answers(k, withProbe(PROBES[name])) !== truth[name]);
const kept = differ(new Kernel(), Object.keys(PROBES));
console.log(kept.length ? `differ: ${kept.join(' ')}` : 'same');
for (const g of Object.keys(BREAK)) console.log(`--break ${g}: differ: ${differ(new (await kernelOf(g))(), ['none', g]).join(' ')}`);
