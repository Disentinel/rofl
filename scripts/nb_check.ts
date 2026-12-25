// npm run test:nb — the notebook's behavioural gate (what runs around the kernel is npm run test:nb:product): the example notebooks by exit code and a few answer lines, and planted defects that must
// turn it red. The invariants it stands for are named in examples/notebook/self.rofl.md; each check below names its own.
import { pathToFileURL } from 'node:url';
import { chmodSync, existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, writeFileSync } from 'node:fs';
import * as os from 'node:os';
import { stripTypeScriptTypes } from 'node:module';
import * as path from 'node:path';
import * as vm from 'node:vm';
import { execFileSync, spawnSync } from 'node:child_process';
import ts from 'typescript';
import { Kernel, type NbLine } from '../notebook/kernel.ts';
import { runFile } from '../notebook/cli.ts';
import { engineOf } from '../playground/rust.ts';
import { Vocabulary } from '../src/say.ts';
import { check, cli, fake, good, has, is, linked, mutate, NB, planted, put, report, REVIEW, ROOT, smallJs, spinning, spy, tmp, verdict, withCell, withNatural, type Out } from './nb_lib.ts';

const t0 = performance.now();

// the planted defects' trees
// every defect a run of this file must turn red goes into one copy of the code, each on its own line, so one run names them all
const runLine = /^  const r = kernel\.run\(path\.relative\(ROOT, path\.resolve\(file\)\), text, input\);/m;
const redFile = planted('red', 'self.rofl.md', (t) => t, [
  ['notebook/world.ts', mutate('notebook/world.ts', /^  const b = readBook\(/m, (m) => `  console.log('read');\n${m}`)],
  ['notebook/kernel.ts', mutate('notebook/kernel.ts', /^export class Kernel \{/m, (m) => `import { readFileSync } from 'node:fs';\nexport const peek = (f: string) => readFileSync(f, 'utf8');\n\n${m}`)],
  ['notebook/front.ts', mutate('notebook/front.ts', /^export function normal\(p: string\): string \{/m, (m) => `${m}\n  if (!p) process.exit(3);`)],
  ['notebook/cli.ts', mutate('notebook/cli.ts', runLine, (m) => `${m}\n  writeFileSync(file, text + JSON.stringify(r));\n  spawn('claude', ['-p', 'check this']);`)],
  ['notebook/reader.ts', mutate('notebook/reader.ts', /^export const readable = /m, (m) => `export const leak = (f: string) => openSync(f, 'w');\n${m}`)],
  ['notebook/model.ts', mutate('notebook/model.ts', /^  const runnable = /m, (m) => `  spawn('which', [bin]);\n${m}`)],
  ['vscode/worker.ts', mutate('vscode/worker.ts', /const r = runFile\(file, kernel, text, unsaved\);/, (m) => `${m} translateText(file, text, llm, kernel);`)],
]);
// and every one it cannot see into another: the run must name each as out of sight, outside the boundary
const cellsLine = /^    const cells = cellsOf\(text\);/m;
const blindFile = planted('blind', 'self.rofl.md', (t) => t, [['notebook/kernel.ts', mutate('notebook/kernel.ts', cellsLine, (m) => `${m}\n    void import("node:fs").then((fs) => fs.readFileSync(path));\n    globalThis["process"].stdout.write("x");`)]]);
const unpopulated = planted('unpopulated', 'review.rofl.md', (t) => t.replace('never waits_on(C, payments)', 'never waits_onn(C, payments)'));
const failing = planted('review', 'review.rofl.md', withCell('never C is blocked by T'));
const unread = planted('unread', 'review.rofl.md', withCell('A change C is frobbed if C wibbles the moon.'));
const loose = planted('loose', 'review.rofl.md', withCell('A change C touches a module M if C is written by some person.'));
const extend = planted('extend', 'review.rofl.md', withCell('A change C is blocked by a team T if C is written by some person and T owns some module.\n\nextends blocked\n\n? C is blocked by `payments`'));
const collide = planted('collide', 'review.rofl.md', withCell('A change C is blocked by a team T if C is written by some person and T owns some module.\n\n? C is blocked by `payments`'));
// and a name in a question over code: a node is not its name, so a never over the name could only hold
const recursion = planted('recursion', 'small.rofl.md', withCell('never `spin` calls `spin`\nnever `nosuchfunction` calls some function\nnever F calls F'), [['examples/notebook/small.js', spinning]]);
const natural = planted('natural', 'review.rofl.md', withNatural);
const unparsed = planted('unparsed', 'review.rofl.md', withCell('whynot calls itself(c2)\nwhy calls itself(c2)', 'datalog'));
// the command line run from a tree whose kernel exits 0 before it answers: a gate executed by the code it checks
const exec = linked('exec', 'notebook/kernel.ts', mutate('notebook/kernel.ts', /^  run\(path: string, text: string, input: Inputs\): NbResult \{/m, (m) => `${m}\n    new Function('return process')().exit(0);`));
const bad = fake('bad.sh', '```rofl\nA module M is gloriously unowned whenever nobody.\n```');
const translateOk = planted('tr-ok', 'review.rofl.md', withNatural);
const translateBad = planted('tr-bad', 'review.rofl.md', withNatural);
const translateGone = planted('tr-gone', 'review.rofl.md', withNatural);
// what the first user of the notebook hit auditing the ledger (examples/notebook/ledger.FRICTION.md), each where it could mislead
const friction = planted('friction', 'review.rofl.md', (t) => `${t}
\`\`\`datalog
flagged[audit](C) :- blocked(C, _).

? flagged(C)
? blocked(C, T), touches(C, M)
\`\`\`

\`\`\`rofl
never blocked(C, payments)
\`\`\`

\`\`\`rofl
A change C is stalled if C wibbles.

never C is stalled
\`\`\`

\`\`\`datalog
held_up(C) :- stalled(C).

never held_up(C)
\`\`\`

\`\`\`natural
Payments blocks nothing.
\`\`\`

\`\`\`datalog
never blocked(C, payments)
\`\`\`

\`\`\`datalog
one_arg(C) :- blocked(C).
edb(quiet).
hushed(C) :- quiet(C).

? one_arg(C)
? hushed(C)
\`\`\`
`);
const holey = planted('holey', 'review.rofl.md', withCell('short_name(C, L) :- blocked(C, _), L is str_len(C) - 1.\n\nnever short_name(C, L)', 'datalog'));
// a what-if in the notebook against the same notebook over a world without the fact
const excised = planted('excise', 'review.rofl.md', withCell('excise `c1` is approved by `ben`'));
const without = planted('without', 'review.rofl.md', (t) => t, [['examples/review.rofl.md', readFileSync(path.join(ROOT, 'examples/review.rofl.md'), 'utf8').replace('- `c1` is approved by `ben`.\n', '')]]);
put(path.join(tmp, 'badread/examples/notebook/bad.rofl'), 'p(1).\np(2).\nq(`x`).\n');
put(path.join(tmp, 'badread/examples/notebook/badread.rofl.md'), '---\nreads:\n  - bad.rofl\n---\n\n```datalog\n? p(X)\n```\n');
// a world that reads a world that reads another, and the same middle world with the words of its rule never read
const chain = path.join(tmp, 'chain');
put(path.join(chain, 'teams.rofl.md'), 'Declared as facts:\n\n- <a id="owns"></a>A team T owns a service S\n\nThe teams:\n\n- `checkout` owns `payments`.\n');
const services = 'Declared as facts:\n\n- <a id="runs"></a>A service S runs in production\n\nRunning:\n\n- `payments` runs in production.\n- `billing` runs in production.\n\n<a id="orphan"></a>A service S is an orphan if S runs in production, unless some team owns S.\n';
put(path.join(chain, 'sub/services.rofl.md'), `---\nreads:\n  - ../teams.rofl.md\n---\n\n${services}`);
put(path.join(chain, 'lone.rofl.md'), services);
put(path.join(chain, 'asks.rofl.md'), '---\nreads:\n  - sub/services.rofl.md\n  - teams.rofl.md\n---\n\n```rofl\n? S is an orphan\n```\n');
put(path.join(chain, 'asksLone.rofl.md'), '---\nreads:\n  - lone.rofl.md\n---\n\n```rofl\nwhynot `billing` is an orphan\n```\n');
const slow = path.join(tmp, 'slow.sh'); writeFileSync(slow, '#!/bin/sh\ncat > /dev/null\nexec sleep 30\n'); chmodSync(slow, 0o755);
// the barrel stops re-exporting one handler file: the never must name what the dispatcher no longer reaches
const xdirRed = planted('xdir-red', 'xdir.rofl.md', (t) => t, [['examples/notebook/xdir/handlers/index.ts', "export { handleGet, handlePut } from './store-handlers.js';\n"]]);
const translateSlow = planted('tr-slow', 'review.rofl.md', withNatural);
// a relative require the model cannot resolve: the never over the rest holds only as far as the model sees
const cjsLost = planted('cjs-lost', 'cjs.rofl.md', (t) => t, [['examples/notebook/cjs/cart.js', `${readFileSync(path.join(NB, 'cjs/cart.js'), 'utf8')}\nexports.tax = require('./missing');\n`], ['examples/notebook/cjs/package.json', readFileSync(path.join(NB, 'cjs/package.json'), 'utf8')]]);
// a name misspelt in a world, and one only a cell's rule mentions
const misspelt = planted('misspelt', 'review.rofl.md', withCell('A change C is escalated if C is blocked by `legal`.\n\nnever C is blocked by `legal`\nnever C is blocked by `paymnets`'));
// a rule that climbs for ever
const runaway = path.join(tmp, 'runaway/runaway.rofl.md');
put(runaway, '```datalog\nn(0).\nn(Y) :- n(X), Y is X + 1.\n\n? n(5)\n```\n');
const doubling = path.join(tmp, 'doubling/doubling.rofl.md');   // twice the facts a round: the heap goes before the time does
put(doubling, '```datalog\nn(1).\nn(Y) :- n(X), Y is 2 * X.\nn(Y) :- n(X), Y is 2 * X + 1.\n\n? n(5)\n```\n');

const before = (f: string) => readFileSync(f, 'utf8');
const reviewText = before(REVIEW), selfText = before(path.join(NB, 'self.rofl.md')), naturalText = before(natural), badText = before(translateBad);

// what an outside user met on unfamiliar code
const kept2 = smallJs + "\nexport async function keep() {\n  const p = load('c');\n  return p;\n}\n\nclass Cache {\n  async #fetch(k) { return k; }\n  get(k) { this.#fetch(k); }\n}\n";
const outsider = planted('outsider', 'small.rofl.md', (t) => withCell('A function F is risky if F contains a throw T.\n\n? F is risky')(t.replace('  - small.js', '  - small.js\n  - broken.js')),
  [['examples/notebook/small.js', kept2], ['examples/notebook/broken.js', 'export function (\n']]);
const lines3 = planted('lines3', 'review.rofl.md', withCell('A change C is lonely if C is written by some person.\nA team T is busy if some change is blocked by T.\nA change C is idle if C is written by some person, unless C is blocked by some team.\n\n? C is lonely\n? T is busy\n? C is idle'));
const partial = planted('tr-part', 'review.rofl.md', (t) => `${withNatural(t)}\n\`\`\`natural\n  \n\`\`\`\n\n\`\`\`natural\nEvery change is approved.\n\`\`\`\n`);
const none = planted('tr-none', 'review.rofl.md', (t) => t);
const once = path.join(tmp, 'once.sh'), count = path.join(tmp, 'once.count');
writeFileSync(once, `#!/bin/sh\ncat > /dev/null\necho x >> ${count}\n[ $(wc -l < ${count}) -gt 1 ] && exec sleep 30\ncat <<'EOF'\n\`\`\`rofl\nA module M is unowned if some change touches M, unless some team owns M.\n\nnever M is unowned\n\`\`\`\nEOF\n`); chmodSync(once, 0o755);
const SIDES = path.join(ROOT, 'examples/vscode/side-effects.rofl.md');
const whys = (o: Out) => (JSON.parse(o.stdout ?? '{}').cells ?? []).flatMap((c: { lines: NbLine[] }) => c.lines).filter((l: NbLine) => l.kind === 'why') as NbLine[];
// WHAT V8 OBSERVES AND @js 2.0 DOES NOT SAY, a run's values by the item of facts/worklist.rofl that is to close them. A check over such a run holds the list exact:
// a value missing beside these is a red, and so is one of these the model says again, to be taken out of the list.
const GAPS: Record<string, Record<string, string[]>> = {
  destructureV8: {},
  handedV8: {},
  restV8: {},
  putsV8: {},
  formsV8: { w_js_forms_left: ['ran_app2:run', 'ran_ea:run', 'ran_iter_pat:run', 'ran_obj_pat:run', 'ran_proxy:run'] },
  orderV8: { w_js_v8_order_of_a_field: ['tally.loop:7', 'loose.before:undefined', 'undef.ret:undefined', 'lack.param:undefined', 'deep.drop:undefined', 'lib.either:26'] },
};
/** Whether what `run` found missing is what GAPS names for it, no more and no less. */
const onlyGaps = (run: string, o: Out): boolean => {
  const said = /(?:missing from the model|differs at): (\[.*?\])(?:;|$)/m.exec(o.out);
  return !!said && JSON.stringify((JSON.parse(said[1]) as string[]).sort()) === JSON.stringify(Object.values(GAPS[run]).flat().sort());
};
/** The names a `never silent(Tag)` or `never unreached(Name)` lists, exactly these. */
const listed = (o: Out, rel: string, names: string[]) => JSON.stringify([...o.out.matchAll(new RegExp(`- ${rel}\\("([^"]+)"\\)`, 'g'))].map((m) => m[1]).sort()) === JSON.stringify([...names].sort());
const tags = (run: string) => [...new Set(Object.values(GAPS[run]).flat().map((g) => g.replace(/:[^:]*$/, '')))];

// every run a check reads, started only when a check chosen reads it; the three over the self notebook's size first, so that each is the first of a shard
const RUNS: Record<string, () => Promise<Out>> = {
  self: () => cli([path.join(NB, 'self.rofl.md'), '--json'], { ROFL_NB_CLAUDE: spy }),
  red: () => cli([redFile]),
  blind: () => cli([blindFile, '--json']),
  review: () => cli([REVIEW], { ROFL_NB_CLAUDE: spy }),
  small: () => cli([path.join(NB, 'small.rofl.md')]),
  orderNb: () => cli([path.join(NB, 'order.rofl.md')]),
  reviewJson: () => cli([REVIEW, '--json']),
  fails: () => cli([failing]),
  notRead: () => cli([unread]),
  rewrite: () => cli([loose]),
  extended: () => cli([extend]),
  collided: () => cli([collide]),
  recurse: () => cli([recursion]),
  unpop: () => cli([unpopulated]),
  early: () => cli([path.join(exec, 'examples/notebook/review.rofl.md')], {}, exec),
  nat: () => cli([natural]),
  trOk: () => cli(['translate', translateOk], { ROFL_NB_CLAUDE: good }),
  trBad: () => cli(['translate', translateBad], { ROFL_NB_CLAUDE: bad }),
  trGone: () => cli(['translate', translateGone], { ROFL_NB_CLAUDE: path.join(tmp, 'no-such-claude') }),
  unparsedOut: () => cli([unparsed]),
  fr: () => cli([friction]),
  badRead: () => cli([path.join(tmp, 'badread/examples/notebook/badread.rofl.md')]),
  chained: () => cli([path.join(chain, 'asks.rofl.md')]),
  lone: () => cli([path.join(chain, 'asksLone.rofl.md')]),
  trSlow: () => cli(['translate', translateSlow], { ROFL_NB_CLAUDE: slow, ROFL_NB_MODEL_TIMEOUT: '2' }),
  spat: () => cli([path.join(NB, 'spat.rofl.md')]),
  ex: () => cli([excised, '--json']),
  wo: () => cli([without, '--json']),
  hol: () => cli([holey]),
  xdir: () => cli([path.join(NB, 'xdir.rofl.md')]),
  xdirFails: () => cli([xdirRed]),
  cjs: () => cli([path.join(NB, 'cjs.rofl.md')]),
  cjsBlind: () => cli([cjsLost]),
  external: () => cli([path.join(NB, 'external.rofl.md')]),
  decorated: () => cli([path.join(NB, 'decorated.rofl.md')]),
  scoped: () => cli([path.join(NB, 'scoped.rofl.md')]),
  destructure: () => cli([path.join(NB, 'destructure.rofl.md')]),
  rest: () => cli([path.join(NB, 'rest.rofl.md')]),
  assigned: () => cli([path.join(NB, 'assigned.rofl.md')]),
  assign: () => cli([path.join(NB, 'assign.rofl.md')]),
  guard: () => cli([path.join(NB, 'guard.rofl.md')]),
  passes: () => cli([path.join(NB, 'passes.rofl.md')]),
  scopedV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'scoped.rofl.md'), '--json', '--all']);
    const model: Record<string, Set<string>> = {};
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^seen\("(\w+)", "\w+", (.+)\)$/.exec(a.literal);
      if (m) (model[m[1]] ??= new Set()).add(m[2]);
    }
    const observed: string[] = [];
    const record = (v: unknown, stack: string) => observed.push(`${/at (\w+) /.exec(stack.split('\n')[2])?.[1]}:${typeof v === 'string' ? JSON.stringify(v) : String(v)}`);
    vm.runInNewContext(readFileSync(path.join(NB, 'scoped/assign.js'), 'utf8'), { __seen: record });
    const missing = [...new Set(observed)].filter((o) => !model[o.slice(0, o.indexOf(':'))]?.has(o.slice(o.indexOf(':') + 1)));
    return { code: 0, out: `V8 observed ${new Set(observed).size} values over ${Object.keys(model).length} functions the model answers for; missing from the model: ${JSON.stringify(missing)}`, stdout: '' };
  },
  destructureV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'destructure.rofl.md'), '--json', '--all']);
    const model = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^seen\("([\w.]+)", (.+)\)$/.exec(a.literal);
      if (m) model.add(`${m[1]}:${m[2].replace(/^"(.*)"$/, '$1')}`);
    }
    const observed = new Set<string>();
    const dir = path.join(NB, 'destructure');
    const required = () => { const module = { exports: {} }; vm.runInNewContext(readFileSync(path.join(dir, 'config.js'), 'utf8'), { module }); return module.exports; };
    vm.runInNewContext(readFileSync(path.join(dir, 'shapes.js'), 'utf8'), { __seen: (tag: string, v: unknown) => observed.add(`${tag}:${String(v)}`), require: required });
    const missing = [...observed].filter((o) => !model.has(o));
    return { code: 0, out: `V8 observed ${observed.size} values; missing from the model: ${JSON.stringify(missing)}`, stdout: '' };
  },
  restV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'rest.rofl.md'), '--json', '--all']);
    const model = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^seen\("([\w.]+)", (.+)\)$/.exec(a.literal);
      if (m) model.add(`${m[1]}:${m[2].replace(/^"(.*)"$/, '$1')}`);
    }
    const observed = new Set<string>();
    vm.runInNewContext(readFileSync(path.join(NB, 'rest/rest.js'), 'utf8'), { __seen: (tag: string, v: unknown) => observed.add(`${tag}:${String(v)}`) });
    const missing = [...observed].filter((o) => !model.has(o));
    return { code: 0, out: `V8 observed ${observed.size} values; missing from the model: ${JSON.stringify(missing)}`, stdout: '' };
  },
  assignedV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'assigned.rofl.md'), '--json', '--all']);
    const model = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^seen\("([\w.]+)", (.+)\)$/.exec(a.literal);
      if (m) model.add(`${m[1]}:${m[2].replace(/^"(.*)"$/, '$1')}`);
    }
    const observed = new Set<string>();
    vm.runInNewContext(readFileSync(path.join(NB, 'assigned/patterns.js'), 'utf8'), { __seen: (tag: string, v: unknown) => observed.add(`${tag}:${String(v)}`) });
    const missing = [...observed].filter((o) => !model.has(o));
    return { code: 0, out: `V8 observed ${observed.size} values; missing from the model: ${JSON.stringify(missing)}`, stdout: '' };
  },
  runs: () => cli([path.join(NB, 'runs.rofl.md')]),
  runsV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'runs.rofl.md'), '--json', '--all']);
    const model = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^(hits|fails_in|writes)\((.+)\)$/.exec(a.literal);
      if (m) model.add(`${m[1]}(${m[2]})`);
    }
    const observed = new Set<string>();
    let current = '', sync = false;
    const later: (() => void)[] = [];
    const ctx = vm.createContext({ __hit: (tag: string) => { if (sync) observed.add(`hits("${current}", "${tag}")`); }, setTimeout: (f: () => void) => later.push(f) });
    vm.runInContext(readFileSync(path.join(NB, 'runs/runs.js'), 'utf8'), ctx);
    const total = () => vm.runInContext('total', ctx) as number;
    const probes = (vm.runInContext('Object.keys(globalThis)', ctx) as string[]).filter((k) => typeof ctx[k] === 'function' && !k.startsWith('__') && k !== 'hit' && k !== 'setTimeout');
    for (const p of probes) {
      current = p; const before = total(); sync = true;
      try { ctx[p](); } catch { observed.add(`fails_in("${p}")`); }
      sync = false;
      const quiet = () => {}; process.on('unhandledRejection', quiet);
      await new Promise((r) => setImmediate(r));
      process.off('unhandledRejection', quiet);
      for (const f of later.splice(0)) f();
      if (!Object.is(total(), before)) observed.add(`writes("${p}")`);
    }
    const missing = [...observed].filter((o) => !model.has(o));
    const extra = [...model].filter((o) => !o.startsWith('writes') && !observed.has(o));
    return { code: 0, out: `V8 ran ${probes.length} probes, observed ${observed.size}; missing from the model: ${JSON.stringify(missing)}; said and not run: ${JSON.stringify(extra)}`, stdout: '' };
  },
  handed: () => cli([path.join(NB, 'handed.rofl.md')]),
  handedV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'handed.rofl.md'), '--json', '--all']);
    const model = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^seen\("([\w.]+)", (.+)\)$/.exec(a.literal);
      if (m) model.add(`${m[1]}:${m[2].replace(/^"(.*)"$/, '$1')}`);
    }
    const observed = new Set<string>();
    const later: (() => void)[] = [];
    vm.runInNewContext(readFileSync(path.join(NB, 'handed/handed.js'), 'utf8'), {
      __seen: (tag: string, v: unknown) => observed.add(`${tag}:${String(v)}`),
      setTimeout: (f: (...a: unknown[]) => void, _ms: number, ...a: unknown[]) => later.push(() => f(...a)),
    });
    await new Promise((r) => setImmediate(r));
    for (const f of later.splice(0)) f();
    const missing = [...observed].filter((o) => !model.has(o));
    return { code: 0, out: `V8 observed ${observed.size} values; missing from the model: ${JSON.stringify(missing)}`, stdout: '' };
  },
  returns: () => cli([path.join(NB, 'returns.rofl.md')]),
  returnsV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'returns.rofl.md'), '--json', '--all']);
    const model = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^seen\("([\w.\[\]]+)", (.+)\)$/.exec(a.literal);
      if (m) model.add(`${m[1]}:${m[2].replace(/^"(.*)"$/, '$1')}`);
    }
    const observed = new Set<string>();
    vm.runInNewContext(readFileSync(path.join(NB, 'returns/returns.js'), 'utf8'), { __seen: (tag: string, v: unknown) => observed.add(`${tag}:${String(v)}`) });
    await new Promise((r) => setImmediate(r));
    const missing = [...observed].filter((o) => !model.has(o));
    return { code: 0, out: `V8 observed ${observed.size} values; missing from the model: ${JSON.stringify(missing)}`, stdout: '' };
  },
  opened: () => cli([path.join(NB, 'opened.rofl.md')]),
  openedV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'opened.rofl.md'), '--json', '--all']);
    const model = new Set<string>(), open = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^seen\("([\w.\[\]+=-]+)", (.+)\)$/.exec(a.literal);
      if (m) model.add(`${m[1]}:${m[2].replace(/^"(.*)"$/, '$1')}`);
      const o = /^opened\("([\w.\[\]+=-]+)"\)$/.exec(a.literal);
      if (o) open.add(o[1]);
    }
    const observed: [string, string][] = [];
    vm.runInNewContext(readFileSync(path.join(NB, 'opened/opened.js'), 'utf8'), { __seen: (tag: string, v: unknown) => observed.push([tag, String(v)]) });
    const named = observed.filter(([t, v]) => model.has(`${t}:${v}`)).length;
    const byOpen = observed.filter(([t, v]) => !model.has(`${t}:${v}`) && open.has(t)).length;
    const missing = observed.filter(([t, v]) => !model.has(`${t}:${v}`) && !open.has(t)).map(([t, v]) => `${t}:${v}`);
    return { code: 0, out: `V8 observed ${observed.length} values: ${named} named by the model, ${byOpen} at a read it says is open; missing: ${JSON.stringify(missing)}`, stdout: '' };
  },
  puts: () => cli([path.join(NB, 'puts.rofl.md')]),
  putsV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'puts.rofl.md'), '--json', '--all']);
    const model = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^seen\("([\w.\[\]]+)", (.+)\)$/.exec(a.literal);
      if (m) model.add(`${m[1]}:${m[2].replace(/^"(.*)"$/, '$1')}`);
    }
    const observed = new Set<string>();
    vm.runInNewContext(readFileSync(path.join(NB, 'puts/puts.js'), 'utf8'), { __seen: (tag: string, v: unknown) => observed.add(`${tag}:${String(v)}`) });
    await new Promise((r) => setImmediate(r));
    const missing = [...observed].filter((o) => !model.has(o));
    return { code: 0, out: `V8 observed ${observed.size} values; missing from the model: ${JSON.stringify(missing)}`, stdout: '' };
  },
  reached: () => cli([path.join(NB, 'reached.rofl.md')]),
  reachedV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'reached.rofl.md'), '--json', '--all']);
    const now = new Set<string>(), later = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^(seen_called|called_later)\("(t_\w+)"\)$/.exec(a.literal);
      if (m) (m[1] === 'seen_called' ? now : later).add(m[2]);
    }
    const hitNow = new Set<string>(), hitLater = new Set<string>();
    let hits = hitNow;
    const queued: (() => void)[] = [];
    vm.runInNewContext(readFileSync(path.join(NB, 'reached/reached.js'), 'utf8'), {
      __hit: (name: string) => hits.add(name),
      setTimeout: (f: () => void) => queued.push(f),
      Promise, Reflect, Map, Object,
    });
    hits = hitLater;
    await new Promise((r) => setImmediate(r));
    for (const f of queued.splice(0)) f();
    const model = new Set([...now, ...later]), hit = new Set([...hitNow, ...hitLater]);
    const wrong = [...hit].filter((n) => !model.has(n)).concat([...model].filter((n) => !hit.has(n)), [...later].filter((n) => !hitLater.has(n)));
    return { code: 0, out: `V8 ran ${hit.size}, ${hitLater.size} of them after the script; the model differs at: ${JSON.stringify(wrong)}`, stdout: '' };
  },
  formsV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'forms.rofl.md'), '--json', '--all']);
    const model = new Set([...(ran.stdout ?? '').matchAll(/seen_run\(\\"(\w+)\\"\)/g)].map((m) => m[1]));
    const all = new Set<string>(), hit = new Set<string>();
    for (const f of ['forms', 'tables']) {
      const text = readFileSync(path.join(NB, `forms/${f}.js`), 'utf8')
        .replace(/function ((?:ran|idle)_\w+)\([^)]*\) \{/g, (m, n) => { all.add(n); return `${m}__hit("${n}");`; });
      vm.runInNewContext(text, { __hit: (n: string) => hit.add(n), setTimeout, queueMicrotask });
    }
    await new Promise((r) => setTimeout(r, 50));
    const missing = [...hit].filter((n) => !model.has(n)).map((n) => `${n}:run`);
    return { code: 0, out: `V8 ran ${hit.size} of ${all.size}; missing from the model: ${JSON.stringify(missing)}; said and not run: ${JSON.stringify([...model].filter((n) => !hit.has(n)))}`, stdout: '' };
  },
  exported: () => cli([path.join(NB, 'exported.rofl.md')]),
  exportedNode: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'exported.rofl.md'), '--json', '--all']);
    const model = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^seen\("(\w+)", (.+)\)$/.exec(a.literal);
      if (m) model.add(`${m[1]}:${m[2].replace(/^"(.*)"$/, '$1')}`);
    }
    const seen = 'data:text/javascript,globalThis.__seen=(t,v)=>console.log(t+":"+String(v))';
    const observed = new Set<string>();
    for (const entry of ['main.js', 'e.cjs'])
      for (const line of execFileSync(process.execPath, ['--import', seen, path.join(NB, 'exported', entry)], { encoding: 'utf8' }).split('\n'))
        if (line) observed.add(line);
    const missing = [...observed].filter((o) => !model.has(o));
    return { code: 0, out: `node observed ${observed.size} values; missing from the model: ${JSON.stringify(missing)}`, stdout: '' };
  },
  settles: () => cli([path.join(NB, 'settles.rofl.md')]),
  settlesV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'settles.rofl.md'), '--json', '--all']);
    const model = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^seen\("([\w.\[\]]+)", (.+)\)$/.exec(a.literal);
      if (m) model.add(`${m[1]}:${m[2].replace(/^"(.*)"$/, '$1')}`);
    }
    const observed = new Set<string>();
    vm.runInNewContext(readFileSync(path.join(NB, 'settles/settles.js'), 'utf8'), { __seen: (tag: string, v: unknown) => observed.add(`${tag}:${String(v)}`) });
    await new Promise((r) => setImmediate(r));
    const missing = [...observed].filter((o) => !model.has(o));
    return { code: 0, out: `V8 observed ${observed.size} values; missing from the model: ${JSON.stringify(missing)}`, stdout: '' };
  },
  typed: () => cli([path.join(NB, 'typed.rofl.md')]),
  typedV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'typed.rofl.md'), '--json', '--all']);
    const model = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^seen\("([\w.\[\]]+)", (.+)\)$/.exec(a.literal);
      if (m) model.add(`${m[1]}:${m[2].replace(/^"(.*)"$/, '$1')}`);
    }
    const observed = new Set<string>();
    vm.runInNewContext(ts.transpileModule(readFileSync(path.join(NB, 'typed/typed.ts'), 'utf8'), { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText, { __seen: (tag: string, v: unknown) => observed.add(`${tag}:${String(v)}`) });
    await new Promise((r) => setImmediate(r));
    const missing = [...observed].filter((o) => !model.has(o));
    return { code: 0, out: `V8 observed ${observed.size} values; missing from the model: ${JSON.stringify(missing)}`, stdout: '' };
  },
  missing: () => cli([path.join(NB, 'missing.rofl.md')]),
  missingV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'missing.rofl.md'), '--json', '--all']);
    const said: Record<string, Set<string>> = { missing: new Set(), unknown: new Set(), found: new Set() };
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^(missing|unknown|found)\("([\w.]+)"\)$/.exec(a.literal);
      if (m) said[m[1]].add(m[2]);
    }
    const thrown = new Set<string>();
    vm.runInNewContext(readFileSync(path.join(NB, 'missing/calls.js'), 'utf8'), { __thrown: (tag: string, e: Error) => { if (e.constructor.name === 'TypeError') thrown.add(tag); }, require: () => ({}) });
    const wrong = [...said.missing].filter((t) => !thrown.has(t)).concat([...said.found].filter((t) => thrown.has(t)));
    return { code: 0, out: `V8 threw at ${thrown.size} calls; the model said ${said.missing.size} missing, ${said.unknown.size} unknown, ${said.found.size} found; wrong: ${JSON.stringify(wrong)}`, stdout: '' };
  },
  imports: () => cli([path.join(NB, 'imports.rofl.md')]),
  importsNode: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'imports.rofl.md'), '--json', '--all']);
    const said: Record<string, Set<string>> = { missing: new Set(), unknown: new Set(), found: new Set() };
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^(missing|unknown|found)\("([\w.]+)"\)$/.exec(a.literal);
      if (m) said[m[1]].add(m[2]);
    }
    const src = path.join(NB, 'imports'), out = path.join(tmp, 'imports');
    mkdirSync(out, { recursive: true });
    for (const f of readdirSync(src).filter((f) => f.endsWith('.ts'))) {
      const js = ts.transpileModule(readFileSync(path.join(src, f), 'utf8'), { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } }).outputText;
      writeFileSync(path.join(out, f.replace(/\.ts$/, '.mjs')), js.replace(/from '(\.\/\w+)'/g, "from '$1.mjs'"));
    }
    const run = `const t = []; globalThis.probe = (tag, f) => { try { f(); } catch (e) { if (e instanceof TypeError) t.push(tag); } };
await import(${JSON.stringify('file://' + path.join(out, 'use.mjs'))}); console.log(JSON.stringify(t));`;
    const thrown = new Set<string>(JSON.parse(execFileSync(process.execPath, ['--input-type=module', '-e', run], { encoding: 'utf8' })));
    const wrong = [...said.missing].filter((t) => !thrown.has(t)).concat([...said.found].filter((t) => thrown.has(t)));
    return { code: 0, out: `Node threw at ${thrown.size} calls; the model said ${said.missing.size} missing, ${said.unknown.size} unknown, ${said.found.size} found; wrong: ${JSON.stringify(wrong)}`, stdout: '' };
  },
  declared: () => cli([path.join(NB, 'declared.rofl.md')]),
  declaredTsc: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'declared.rofl.md'), '--json', '--all']);
    const said = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^missing_by_type\((\d+), "(\w+)"\)$/.exec(a.literal);
      if (m) said.add(`${m[1]}:${m[2]}`);
    }
    const file = path.join(NB, 'declared/calls.ts');
    const program = ts.createProgram([file], { noEmit: true, strict: true, target: ts.ScriptTarget.ES2022 });
    const errors = new Set(ts.getPreEmitDiagnostics(program).filter((d) => (d.code === 2339 || d.code === 2551) && d.file?.fileName === file).map((d) => {
      const at = d.file!.getLineAndCharacterOfPosition(d.start!);
      return `${at.line + 1}:${d.file!.text.slice(d.start!, d.start! + d.length!)}`;
    }));
    const wrong = [...said].filter((k) => !errors.has(k)).concat([...errors].filter((k) => !said.has(k)));
    return { code: 0, out: `TypeScript names ${errors.size} members that do not exist; the model said ${said.size} missing by type; differ: ${JSON.stringify(wrong)}`, stdout: '' };
  },
  v8Saw: async (): Promise<Out> => {
    const r = spawnSync(process.execPath, ['--experimental-strip-types', '--no-warnings', 'domains/cs/software/code/js/record/v8.ts', '--check'], { encoding: 'utf8' });
    return { code: r.status ?? 1, out: r.stdout + r.stderr, stdout: '' };
  },
  orderV8: async (): Promise<Out> => {
    const ran = await cli([path.join(NB, 'order.rofl.md'), '--json', '--all']);
    const model = new Set<string>(), unordered = new Set<string>();
    for (const c of JSON.parse(ran.stdout ?? '{}').cells ?? []) for (const l of c.lines) for (const a of l.answers) {
      const m = /^(seen|unordered)\("([\w.]+)", (.+)\)$/.exec(a.literal);
      if (m) (m[1] === 'seen' ? model : unordered).add(`${m[2]}:${m[3].startsWith('"') ? JSON.parse(m[3]) : m[3]}`);
    }
    const observed = new Set<string>();
    const __seen = (tag: string, v: unknown) => { observed.add(`${tag}:${String(v)}`); };
    vm.runInNewContext(readFileSync(path.join(NB, 'keyed/order.js'), 'utf8'), { __seen, process: { argv: [] } });
    vm.runInNewContext(stripTypeScriptTypes(readFileSync(path.join(NB, 'keyed/order_ts.ts'), 'utf8')), { __seen });
    (globalThis as { __seen?: typeof __seen }).__seen = __seen;
    await import(pathToFileURL(path.join(NB, 'keyed/order_use.mjs')).href);
    delete (globalThis as { __seen?: typeof __seen }).__seen;
    await new Promise((done) => setImmediate(done));
    const missing = [...observed].filter((o) => !model.has(o));
    const extra = [...model].filter((o) => !observed.has(o) && !unordered.has(o));
    return { code: 0, out: `V8 observed ${observed.size} values; missing from the model: ${JSON.stringify(missing)}; in the model where the order is known and V8 never saw it: ${JSON.stringify(extra)}`, stdout: '' };
  },
  climb: () => cli([runaway], { ROFL_NB_LIMIT: '3' }),
  heavy: () => cli([doubling], { ROFL_NB_LIMIT: '100', ROFL_NB_MEMORY: '0.3' }),
  nmWorld: () => cli([misspelt]),
  out: () => cli([outsider]),
  three: () => cli([lines3]),
  part: () => cli(['translate', partial], { ROFL_NB_CLAUDE: once, ROFL_NB_MODEL_TIMEOUT: '3' }),
  nothing: () => cli(['translate', none]),
  sides: () => cli([SIDES]),
  sidesAll: () => cli([SIDES, '--all']),
  sidesJson: () => cli([SIDES, '--json']),
  engines: async (): Promise<Out> => {
    const rust = engineOf('rust');
    if (rust.name !== 'rust') return { code: 1, out: 'no Rust engine: cargo build --release --bin rofl in rust/', stdout: '' };
    // what a run spent is each engine's own count, and the Rust engine spends less: it is said, not compared
    // a proof the Rust engine stops at a lemma is its own (the TypeScript engine keeps none): the answers and chains are compared, not the proof's text
    const unspent = new Set<string>(), on = (f: string, k: Kernel, proofs: boolean) => {
      const r = runFile(f, k);
      if (!r.cost?.steps) unspent.add(`${path.basename(f)} on ${k.engine}`);
      return JSON.stringify(r, (key, v) => key === 'ms' || key === 'cost' || (!proofs && (key === 'why' || key === 'whyRaw' || key === 'brief')) ? undefined : v);
    };
    // the JS model is the Rust engine's alone (facts/checks.rofl, one_engine): a notebook over it is not among these
    const differ = [REVIEW, path.join(NB, 'spat.rofl.md')].filter((f) => {
      const rust = on(f, new Kernel({ engine: engineOf('rust') }), true), proofs = !rust.includes('(a lemma');
      return on(f, new Kernel(), proofs) !== (proofs ? rust : on(f, new Kernel({ engine: engineOf('rust') }), false));
    });
    const out = [differ.length ? `not the same on the two engines: ${differ.join(', ')}` : 'the same on both engines', ...unspent.size ? [`no cost said: ${[...unspent].join(', ')}`] : []].join('; ');
    return { code: differ.length + unspent.size, out, stdout: '' };
  },
};
let v8Saw!: Out, engines!: Out, formsV8!: Out, review!: Out, small!: Out, orderNb!: Out, self!: Out, reviewJson!: Out, fails!: Out, notRead!: Out, rewrite!: Out, extended!: Out, collided!: Out, recurse!: Out, red!: Out, blind!: Out, unpop!: Out, early!: Out, nat!: Out, trOk!: Out, trBad!: Out, trGone!: Out, unparsedOut!: Out, fr!: Out, badRead!: Out, chained!: Out, lone!: Out, trSlow!: Out, spat!: Out, ex!: Out, wo!: Out, hol!: Out, xdir!: Out, xdirFails!: Out, cjs!: Out, cjsBlind!: Out, external!: Out, decorated!: Out, scoped!: Out, scopedV8!: Out, assign!: Out, guard!: Out, passes!: Out, destructure!: Out, destructureV8!: Out, rest!: Out, restV8!: Out, assigned!: Out, assignedV8!: Out, runs!: Out, runsV8!: Out, handed!: Out, handedV8!: Out, returns!: Out, returnsV8!: Out, puts!: Out, putsV8!: Out, opened!: Out, openedV8!: Out, reached!: Out, reachedV8!: Out, exported!: Out, exportedNode!: Out, settles!: Out, settlesV8!: Out, typed!: Out, typedV8!: Out, orderV8!: Out, missing!: Out, missingV8!: Out, imports!: Out, importsNode!: Out, declared!: Out, declaredTsc!: Out, climb!: Out, heavy!: Out, nmWorld!: Out, out!: Out, three!: Out, part!: Out, nothing!: Out, sides!: Out, sidesAll!: Out, sidesJson!: Out;
type Test = { name: string; needs: string[]; ok: () => boolean; o?: () => Out };
const TESTS: Test[] = [];
/** A check, by the runs it reads; it is judged once they are done. */
const test = (name: string, needs: string[], ok: () => boolean, o?: () => Out) => void TESTS.push({ name, needs, ok, o });


test('review: exit 0 and its answers', ['review'], () => is(review, 0) && has(review, '`c2` is blocked by `platform`') && has(review, 'never C is blocked by `payments`  ->  holds'), () => review);
test('review: whynot answers', ['review'], () => has(review, 'it stops at: not `c2` is blocked by some team, and `c2` is blocked by `platform` does'), () => review);
test('small: exit 0, an answer at its file:line', ['small'], () => is(small, 0) && has(small, '[load() at small.js:7] is unawaited') && has(small, 'never C recurses  ->  holds'), () => small);
/** The rows a run could not see, and those outside the boundary I6 step 4 names: imports into the unscanned engine, reader, scanner and proof folder, and calls on keys pinned here. */
const BOUNDARY = [/"(\.\.\/src\/|\.\.\/scripts\/|\.\.\/scanners\/|\.\/fold\.ts|\.\/chain\.ts|\.\.\/playground\/(chain|rofl-serve)\.ts|\.\.\/domains\/cs\/software\/code\/js\/scanner\/)/, /^unseen\(\w+, "(get|fork|assert)"\)$/];
const unseen = (o: Out) => { const r = JSON.parse(o.stdout ?? ''); return r.cells.flatMap((c: { lines: { unsure?: { answers: { literal: string; sentence: string }[] } }[] }) => c.lines.flatMap((l) => l.unsure?.answers ?? [])) as { literal: string; sentence: string }[]; };
// and two calls of the engine, each where it stands
const ENGINE_CALLS = /^\[(serve\(\)\(\) at vscode\/serial|this\.host\.engine\.close\(\) at notebook\/kernel)\.ts:\d+\] /;
const outside = (o: Out) => { try { return unseen(o).filter((a) => !BOUNDARY.some((b) => b.test(a.literal)) && !ENGINE_CALLS.test(a.sentence)); } catch { return [{ literal: 'no JSON', sentence: o.out.slice(-300) }]; } };
test('self: exit 3 (the gate): every never holds, some as far as it sees', ['self'], () => is(self, 3) && unseen(self).length > 0, () => self);
test('I3 every row self cannot see is of a kind I6 names', ['self'], () => outside(self).length === 0, () => ({ code: self.code, out: JSON.stringify(outside(self)) }));
test('I6 a print planted in the kernel turns self red', ['red'], () => is(red, 1) && has(red, 'console.log() at notebook/world.ts'), () => red);
test('I6 a node:fs import and read planted in the kernel turns self red', ['red'], () => is(red, 1) && has(red, 'readFileSync() at notebook/kernel.ts'), () => red);
test('I6 an exit planted in the kernel turns self red', ['red'], () => is(red, 1) && has(red, 'process.exit() at notebook/front.ts'), () => red);
test('I4 a write planted in a run turns self red', ['red'], () => is(red, 1) && has(red, 'never C writes outside translation  ->  FAILS'), () => red);
test('I4 a file opened to write beside the repository reads, in notebook/reader.ts, turns self red (one opened to read does not)', ['red'], () => is(red, 1) && /\[openSync\(\) at notebook\/reader\.ts:\d+\] writes outside translation/.test(red.out) && (red.out.match(/openSync\(\) at notebook\/reader\.ts/g) ?? []).length === 1, () => red);
test('I5 a process started in a run turns self red', ['red'], () => is(red, 1) && has(red, 'never C starts a process outside the model call  ->  FAILS'), () => red);
test('I5 a process started beside the harness call, in notebook/model.ts, turns self red', ['red'], () => is(red, 1) && /\[spawn\(\) at notebook\/model\.ts:\d+\] starts a process outside the model call/.test(red.out), () => red);
test('I5 the model handed over on the editor\'s run path turns self red', ['red'], () => is(red, 1) && /\[translateText\(\) at vscode\/worker\.ts:\d+\] hands the model over outside translation/.test(red.out), () => red);
test('I3 a dynamic import of node:fs in the kernel does io, and its import and the call in its callback are named out of sight, outside the boundary', ['blind'], () => is(blind, 1) && blind.out.includes('[import.then() at notebook/kernel.ts:') && outside(blind).some((a) => /import\(\)/.test(a.literal) && /notebook\/kernel\.ts:\d+/.test(a.sentence)) && outside(blind).some((a) => /"readFileSync"/.test(a.literal)), () => ({ code: blind.code, out: JSON.stringify(outside(blind)) }));
test('I3 a computed globalThis["process"] write in the kernel is named out of sight, outside the boundary', ['blind'], () => is(blind, 1) && outside(blind).some((a) => /"write"/.test(a.literal) && /notebook\/kernel\.ts:\d+/.test(a.sentence)), () => ({ code: blind.code, out: JSON.stringify(outside(blind)) }));
test('I2 a kernel that exits early is not green', ['early'], () => early.code === 0 && verdict(early) === null && !is(early, 0), () => early);
test('I1 a never over a relation nothing can populate fails with the reason', ['unpop'], () => is(unpop, 1) && has(unpop, 'FAILS · 0 · nothing in the model can put a row here'), () => unpop);
test('I2 a failing never is exit 1 and names its row', ['fails'], () => is(fails, 1) && has(fails, 'FAILS · 1') && has(fails, '`c2` is blocked by `platform`'), () => fails);
test('I2 an unread cell is exit 2 and named', ['notRead'], () => is(notRead, 2) && has(notRead, 'not read: C wibbles the moon'), () => notRead);
test('I2 a failing never over code is exit 1', ['recurse'], () => is(recurse, 1) && has(recurse, 'never C recurses  ->  FAILS · 1') && has(recurse, 'small.js:12'), () => recurse);
test('I7 a cell concluding a model sentence with a loose variable is refused, exit 2', ['rewrite'], () => is(rewrite, 2) && has(rewrite, 'would rewrite the model'), () => rewrite);
test('I7 a bound conclusion into a model relation, marked `extends`, is allowed and labelled', ['extended'], () => is(extended, 1) && has(extended, '`c1` is blocked by `payments`') && has(extended, "note: extends the model's blocked"), () => extended);
test('I7 the same conclusion without the marker is refused, naming the sentence it collided with', ['collided'], () => is(collided, 2) && has(collided, 'lands in the model\'s own sentence "C is blocked by T" (blocked)') && has(collided, 'extends blocked') && !has(collided, '`c1` is blocked by `payments`'), () => collided);
test('B a never in a cell whose rule was left out is not asked, not FAILS or holds', ['fr'], () => is(fr, 2) && has(fr, 'never C is stalled  ->  not asked') && !has(fr, 'never C is stalled  ->  FAILS') && !has(fr, 'never C is stalled  ->  holds'), () => fr);
test('B a never resting on a relation nothing defines is not asked and says which', ['fr'], () => has(fr, 'never held_up(C)  ->  not asked: it rests on stalled, which nothing defines'), () => fr);
test('I1 a whynot that does not parse is an error of its cell, a why says so on its line, the other cells still answer, exit 2', ['unparsedOut'], () => is(unparsedOut, 2) && has(unparsedOut, 'error: whynot calls itself(c2): ') && /why calls itself\(c2\)\n +line 1, column 7, at `itself`: /.test(unparsedOut.out) && has(unparsedOut, '`c2` is blocked by `platform`'), () => unparsedOut);
test('I1 an untranslated natural cell is named, not dropped', ['nat'], () => is(nat, 0) && has(nat, 'not translated yet'), () => nat);
test('xdir: a call reaches across directories, through a barrel and a TypeScript `.js` specifier', ['xdir'], () => is(xdir, 0) && has(xdir, '? handler(F, N)  ->  3 answers') && has(xdir, 'never undispatched(N)  ->  holds') && has(xdir, 'calls [function keys() at xdir/lib/store.ts:3]'), () => xdir);
test('  and a handler the barrel stops re-exporting is named', ['xdirFails'], () => is(xdirFails, 1) && has(xdirFails, 'never undispatched(N)  ->  FAILS · 1') && has(xdirFails, 'undispatched("handleList")'), () => xdirFails);
test('cjs: calls and depends cross files through require, module.exports and exports.a', ['cjs'], () => is(cjs, 0) && has(cjs, 'never unreached(N)  ->  holds') && has(cjs, '"cjs/index.js" depends on "cjs/format.js"') && has(cjs, '"cjs/index.js" depends on "cjs/package.json"') && !has(cjs, 'not resolved'), () => cjs);
test('external: a value from a module outside the corpus is one object, written through one file and read back through another', ['external'], () => is(external, 0) && has(external, 'read_back([http.get() at external/svc/bat/bat_wbm.js:10], 8080)') && has(external, 'never read_back(C, 9090)  ->  holds') && has(external, 'never resolved_external(F)  ->  holds') && has(external, 'never local_made_external(N)  ->  holds') && has(external, '"node:fs" is an external module'), () => external);
test('decorated: what a decorator calls and does is the class\'s, never the decorated method\'s: no call edge, no effect row, no recursion through it', ['decorated'], () => is(decorated, 0) && has(decorated, 'never eff_calls_from("stock", "mark")  ->  holds') && has(decorated, 'never latent_of("stock", L, H)  ->  holds') && has(decorated, 'never decorator_div(C)  ->  holds') && has(decorated, 'root_calls("mark")'), () => decorated);
test('scoped: an assignment reaches the readers of its own binding and what no binder owns is a queue', ['scoped'], () => is(scoped, 0) && has(scoped, 'never seen("sibOne", "v", 4)  ->  holds') && has(scoped, 'never seen("shadowing", "shared", 0)  ->  holds') && has(scoped, 'never seen("sum", "t", "b")  ->  holds') && has(scoped, 'seen("bare", "b", 8)') && has(scoped, '? assign_unscoped[flow](A)  ->  2 answers'), () => scoped);
test('scoped: every value V8 observes at a read is in the model\'s may-set; the one miss is the concatenation `t += "b"`', ['scopedV8'], () => has(scopedV8, 'missing from the model: ["sum:\\"ab\\""]'), () => scopedV8);
test('destructure: a name bound from an object pattern, in a declarator or a parameter, with a default or off a required module, and a conversion, carry their values; process.env handed to a function or given back by one is still read', ['destructure'], () => is(destructure, 0) && has(destructure, 'never seen("object.port", 3030)  ->  holds') && has(destructure, 'never seen("default.port", 8082)  ->  holds') && has(destructure, 'never seen("require.port", 5)  ->  holds') && has(destructure, 'never seen("field.size", undefined)  ->  holds') && has(destructure, '? seen(Tag, V)  ->  16 answers') && has(destructure, '? read_of_env(Name)  ->  2 answers'), () => destructure);
test('destructure: every value V8 observes at a read is in the model\'s may-set', ['destructureV8'], () => onlyGaps('destructureV8', destructureV8), () => destructureV8);
test('rest: an object or array rest binds its name in a declarator, a parameter or a for-of head, at any depth, without the keys its pattern took, and a spread copies it', ['rest'], () => is(rest, 0) && has(rest, 'never silent(Tag)  ->  holds') && has(rest, 'never rest_key(R, "a")  ->  holds') && has(rest, '? seen(Tag, V)  ->  22 answers'), () => rest);
test('rest: every value V8 observes at a read is in the model\'s may-set', ['restV8'], () => onlyGaps('restV8', restV8), () => restV8);
test('assigned: a pattern on the left of = or in a catch takes its value apart, nested, defaulted and with a rest, and a literal index reads its element', ['assigned'], () => is(assigned, 0) && has(assigned, 'never silent(Tag)  ->  holds') && has(assigned, 'never seen("assign.arrayRest", "a")  ->  holds') && has(assigned, '? seen(Tag, V)  ->  22 answers'), () => assigned);
test('assigned: every value V8 observes at a read is in the model\'s may-set', ['assignedV8'], () => has(assignedV8, 'missing from the model: []'), () => assignedV8);
test('runs: a call runs what a host calls back at once, a getter of a pattern, f.call, and the constructor and field initialisers of new C(), throws what they throw and writes what they write; an executor and a later callback write and do not throw; a declared function and a class have Function.prototype', ['runs'], () => is(runs, 0) && has(runs, 'never hits(P, "then")  ->  holds') && has(runs, 'never fails_in("viaThen")  ->  holds') && has(runs, '? hits(P, Tag)  ->  14 answers') && has(runs, '? builtin(Obj, Key)  ->  6 answers'), () => runs);
test('handed: a host hands its callback the elements, the index, the array, what a promise settles to and the arguments of setTimeout; a bound function takes its calls\' arguments, and a catch takes what a callback threw', ['handed'], () => is(handed, 0) && has(handed, '? silent(Tag)  ->  0 answers') && has(handed, '? seen(Tag, V)  ->  22 answers'), () => handed);
test('handed: every value V8 observes at a read is in the model\'s may-set', ['handedV8'], () => has(handedV8, 'observed 20 values') && onlyGaps('handedV8', handedV8), () => handedV8);
test('returns: a host member returns elements of what it holds (filter, find, at, slice, concat, Array.from, [...xs], Object.keys, values, entries), arguments[i] what the calls hand', ['returns'], () => is(returns, 0) && has(returns, '? seen(Tag, V)  ->  49 answers'), () => returns);
test('returns: every value V8 observes at a read is in the model\'s may-set', ['returnsV8'], () => has(returnsV8, 'observed 33 values; missing from the model: []'), () => returnsV8);
test('opened: an operator, x += v, x++, a host member no table values and what reads them are open; an index the model cannot name reads every element; known reads stay closed', ['opened'], () => is(opened, 0) && has(opened, 'never silent(Tag)  ->  holds') && has(opened, '? opened(Tag)  ->  25 answers') && has(opened, 'never opened("plain")  ->  holds'), () => opened);
test('opened: every value V8 observes is named by the model or at a read it says is open', ['openedV8'], () => has(openedV8, 'V8 observed 31 values: 10 named by the model, 21 at a read it says is open; missing: []'), () => openedV8);
test('puts: push, unshift and add put into the receiver, new Set(xs) holds xs, { [k]: v } has v at k, Object.freeze, create and fromEntries, map, reduce, then and catch give what the callback returns, Promise.all an array of the values, a Map keyed by an object finds what was put under it, g.next().value, [Symbol.iterator], spread and Array.from walk a generator, call, apply and bind hand this, defineProperty puts a value, for-in takes the keys', ['puts'], () => is(puts, 0) && has(puts, 'never silent(Tag)  ->  holds') && has(puts, 'never seen("weakmapOther", "wm")  ->  holds') && has(puts, '? seen(Tag, V)  ->  42 answers'), () => puts);
test('puts: every value V8 observes at a read is in the model\'s may-set', ['putsV8'], () => onlyGaps('putsV8', putsV8), () => putsV8);
test('reached: a function is seen called through a map of handlers, an array, an emitter, a field, a returned object, Reflect.apply, a class in a variable, a getter, a Map, bind with arguments, a rest parameter, a default, super and await; then and setTimeout call later', ['reached'], () => is(reached, 0) && has(reached, '? called_later(Name)  ->  2 answers'), () => reached);
test('reached: what V8 runs is what the model says is called, and what it calls later V8 runs after the script', ['reachedV8'], () => has(reachedV8, 'V8 ran 26, 3 of them after the script') && has(reachedV8, 'the model differs at: []'), () => reachedV8);
test('exported: named, default and namespace imports, re-exports, a live binding, import() and require carry a value across modules', ['exported'], () => is(exported, 0) && has(exported, 'never silent(Tag)  ->  holds') && has(exported, '? seen(Tag, V)  ->  18 answers'), () => exported);
test('exported: every value node observes at a read is in the model\'s may-set', ['exportedNode'], () => has(exportedNode, 'node observed 17 values; missing from the model: []'), () => exportedNode);
test('settles: new Promise(res => res(v)) settles to v, allSettled gives outcomes whose value is it, a static method called on a subclass has it as this', ['settles'], () => is(settles, 0) && has(settles, '? seen(Tag, V)  ->  23 answers'), () => settles);
test('settles: every value V8 observes at a read is in the model\'s may-set', ['settlesV8'], () => has(settlesV8, 'observed 18 values; missing from the model: []'), () => settlesV8);
test('typed: a TypeScript enum is an object of its members, a parameter property a member each new sets, a namespace an object of its exports', ['typed'], () => is(typed, 0) && has(typed, 'never silent(Tag)  ->  holds') && has(typed, '? seen(Tag, V)  ->  14 answers'), () => typed);
test('typed: every value V8 observes at a read is in the model\'s may-set', ['typedV8'], () => has(typedV8, 'observed 14 values; missing from the model: []'), () => typedV8);
test('forms: a function handed on by any form of the language, kept in a table or in a promise, is seen run where V8 runs it, and one beside it is not', ['formsV8'], () => onlyGaps('formsV8', formsV8) && has(formsV8, 'V8 ran 137 of 145') && has(formsV8, 'said and not run: []'), () => formsV8);
test('runs: what V8 runs, throws and writes is what the model says', ['runsV8'], () => has(runsV8, 'observed 30; missing from the model: []; said and not run: []'), () => runsV8);
test('missing: a call of a member a receiver seen whole has not got is said missing, and never over a package or a parameter', ['missing'], () => is(missing, 0) && has(missing, '? missing(T)  ->  9 answers') && has(missing, 'never missing("path.nosuch")  ->  holds'), () => missing);
test('js_v8: V8 shows what examples/checks/js-v8-saw.rofl keeps for the world js_v8 to be held against', ['v8Saw'], () => v8Saw.code === 0, () => v8Saw);
test('imports: an imported class, a namespace and a module object are seen whole, and what re-exports a package is not', ['imports'], () => is(imports, 0) && has(imports, '? missing(T)  ->  8 answers') && has(imports, 'never missing("O.join")  ->  holds'), () => imports);
test('imports: Node throws a TypeError at every call said missing and at no call said found', ['importsNode'], () => has(importsNode, 'wrong: []') && has(importsNode, 'said 8 missing'), () => importsNode);
test('declared: a member a declared type has not got is said missing by type, and not where the code narrows it', ['declared'], () => is(declared, 0) && has(declared, '? missing_by_type(L, K)  ->  21 answers') && has(declared, 'never missing_by_type(25, "extra")  ->  holds'), () => declared);
test('declared: TypeScript\'s "does not exist" errors are exactly the calls said missing by type', ['declaredTsc'], () => has(declaredTsc, 'differ: []') && has(declaredTsc, 'said 21 missing'), () => declaredTsc);
test('missing: V8 throws a TypeError at every call said missing and at no call said found', ['missingV8'], () => has(missingV8, 'wrong: []') && has(missingV8, 'said 9 missing'), () => missingV8);
test('order: a whynot by file prints each file\'s nearest failure, the delete that takes the put out, within fourteen lines, and the whole walk is --all', ['orderNb'], () => {
  const at = (orderNb.stdout ?? '').split('\n'), i = at.findIndex((l) => l.includes('whynot left_in("order.gone", 2)'));
  // one never fails: the walk of @js 2.0 lets a put in a callback reach a read written before it (w_js_v8_order_of_a_field)
  return is(orderNb, 1) && has(orderNb, 'never seen("batch.before", 5)  ->  FAILS · 1') && has(orderNb, '1 fails') && i >= 0 && at.slice(i, i + 14).some((l) => l.includes('by [m.delete() at keyed/order.js:9], in the code does')) && at.slice(i, i + 14).some((l) => l.trim() === '(every failure: --all)');
}, () => orderNb);
test('order: a Map read holds what V8 holds where the order is known, and every other value is named as unordered', ['orderV8'], () => onlyGaps('orderV8', orderV8) && has(orderV8, 'V8 never saw it: ["lib.either:undefined"]'), () => orderV8);
test('assign: Object.assign, by the library member the callee is, writes its sources onto its first argument and returns it, across files; a method of the program called assign does neither', ['assign'], () => is(assign, 0) && has(assign, 'seen("E.port", 4000)') && has(assign, 'seen("lib.port", 4000)') && has(assign, 'seen("merged.host", "localhost")') && has(assign, 'is_run("start")') && has(assign, 'is_run("late")') && has(assign, 'never seen("bystander.leak", 1)  ->  holds'), () => assign);
test('guard: a call under `!module.parent` or `require.main === module`, or in a function only they mention, hands its callee no argument; the required arm, an exported function and a file read as the script keep theirs', ['guard'], () => is(guard, 0) && has(guard, '? seen(Tag, V)  ->  5 answers') && has(guard, 'seen("listen.port", 7777)') && has(guard, 'seen("note.n", 1212)') && has(guard, 'seen("report.n", 2222)') && has(guard, 'seen("listen.port", 4444)') && has(guard, '? dead_fn[code](F)  ->  2 answers') && has(guard, 'never seen("listen.port", 9999)  ->  holds') && has(guard, 'never seen("listen.port", 3333)  ->  holds'), () => guard);
test('passes: a function handed to a call is passed by name, in place (anonymous) or as a member; a computed call reaches what its receiver holds; a parameter handed two functions is named', ['passes'], () => is(passes, 0) && has(passes, '? hands_over(I, F, N)  ->  4 answers') && has(passes, 'anonymous)') && has(passes, '"onMsg")') && has(passes, '? picks(B)  ->  2 answers') && has(passes, 'on() at passes/handlers.js:20] merges its parameter') && has(passes, '? fires(B)  ->  1 answer') && has(passes, 'fires("onUser")'), () => passes);
test('I3 a relative require that resolves to no file makes a holding never blind, exit 3, and the head names it', ['cjsBlind'], () => is(cjsBlind, 3) && has(cjsBlind, 'note: 1 relative import or require was not resolved') && /cjs\/cart\.js:\d+ "\.\/missing"/.test(cjsBlind.out) && has(cjsBlind, 'never unreached(N)  ->  holds as far as it sees · 1 relative import or require was not resolved'), () => cjsBlind);
test('I1 every directive line of review is answered', ['reviewJson'], () => (() => { const r = JSON.parse(reviewJson.stdout ?? ''); const asked = (reviewText.match(/^(\?|never|why|whynot|unsure) /gm) ?? []).length; const said = r.cells.flatMap((c: { lines: { unsure?: unknown }[] }) => c.lines.flatMap((l) => l.unsure ? [l, l] : [l])).length; return asked === said && asked > 0; })(), () => reviewJson);
test('I4 a run writes nothing into the file', ['review', 'self', 'nat'], () => before(REVIEW) === reviewText && before(path.join(NB, 'self.rofl.md')) === selfText && before(natural) === naturalText);
test('I5 a run never calls a model', ['review', 'self'], () => !(() => { try { return readFileSync(path.join(tmp, 'called'), 'utf8').includes('spy.sh'); } catch { return false; } })());
test('I5 a translation that reads is inserted under its natural cell, which stays', ['trOk'], () => trOk.code === 0 && before(translateOk).includes('No change touches a module nobody owns.\n```\n\n```rofl\nA module M is unowned') && before(translateOk).startsWith(reviewText.slice(0, 200)), () => trOk);
test('I5 a translation that does not read after a retry is not written, exit 2', ['trBad'], () => trBad.code === 2 && before(translateBad) === badText && has(trBad, 'nothing written') && readFileSync(path.join(tmp, 'called'), 'utf8').split('\n').filter((l) => l.endsWith('bad.sh')).length === 2, () => trBad);
test('I5 translate says when the notebook reads files outside its folder, whose sentences go to the model with the request', ['trOk'], () => has(trOk, "review.rofl.md: note: reads files outside this notebook's folder: ../review.rofl.md, and what they say goes to the model with the request"), () => trOk);
test('I5 translate says on stderr before the model answers, and it is not on stdout', ['trOk', 'trBad'], () => trOk.out.includes('Claude is writing the cell (usually 30–120 s)…') && trOk.out.indexOf('usually 30–120 s') < trOk.out.indexOf('translated') && !trOk.stdout!.includes('usually 30–120 s') && trBad.out.includes('the first try did not read (') && trBad.out.includes('); asking again…') && !trBad.stdout!.includes('asking again'), () => trOk);
test('E1 a legible proof keeps every line and every fact of the engine\'s', ['reviewJson'], () => (() => {
  const r = JSON.parse(reviewJson.stdout ?? ''); const l = r.cells.flatMap((c: { lines: NbLine[] }) => c.lines).find((x: NbLine) => x.kind === 'why');
  const raw = (l?.whyRaw ?? '').split('\n'), nice = (l?.why ?? '').split('\n');
  return raw.length > 3 && raw.length === nice.length && raw.every((x: string, k: number) => !/\[axiom\]$/.test(x) || nice[k].endsWith('(given)') && nice[k].includes(x.replace(/ \[axiom\]$/, '').trim()))
    && !/@tick|\?_\$|\?\d|#\d|\[main\]/.test(l?.why ?? '');
})(), () => reviewJson);
test('W1 a why of a value says first the steps the value took, one line each, where it changes file, and the whole proof is --all', ['sides'], () => is(sides, 0)
  && has(sides, `why side_effect_at("mini/node/pfs.ts", 5, fs_mutation, "/tmp/settings.json")
    the value's steps, from where it is written:
      mini/node/main.ts:14  "/tmp/settings.json"  the literal
      mini/node/main.ts:14  writeAtomic()         argument 0 of function writeAtomic() at mini/node/pfs.ts:4
      mini/node/pfs.ts:5    path                  across files: the parameter path
      mini/node/pfs.ts:5    fs.writeFileSync()    argument 0 at the answer
    the proof:
    side_effect_at("mini/node/pfs.ts",5,fs_mutation,"/tmp/settings.json"), because
      side_effect_value([fs.writeFileSync() at mini/node/pfs.ts:5],fs_mutation,"/tmp/settings.json"), because`)
  && has(sides, `      mini/common/channels.ts:2  8080             the literal
      mini/common/channels.ts:2  DEFAULT_PORT     exported
      mini/node/server.ts:11     DEFAULT_PORT     across files: imported from mini/common/channels.ts
      mini/node/server.ts:11     listenOn()       argument 0 of function listenOn() at mini/node/server.ts:4
      mini/node/server.ts:6      port             the parameter port
      mini/node/server.ts:6      server.listen()  argument 0 at the answer`)
  && (sides.stdout?.match(/\(the whole proof: --all\)/g) ?? []).length === 3, () => sides);
test('R1 the Rust engine and the TypeScript one say the same, answers, whys and pictures: review, the excises of spat; each says what its run spent', ['engines'], () => engines.code === 0, () => engines);
test('W2 the proof under a chain counts its side conditions instead of writing them and names a node by its code and place', ['sidesJson'], () => (() => {
  const ws = whys(sidesJson);
  // a proof stopped at lemmas has no side conditions left to count
  const counted = (l: (typeof ws)[number]) => /\(a lemma/.test(l.why!) && !/\(nothing says so\)/.test(l.why!)
    || l.brief!.split('\n').length < l.why!.split('\n').length && /side conditions? holds?/.test(l.brief!) && /\(nothing says so\)/.test(l.why!);
  return ws.length === 3 && ws.every((l) => l.chain!.length >= 3 && counted(l) && !/\(nothing says so\)|n[0-9a-f]{8,16}_[0-9a-z]+/.test(l.brief!));
})(), () => sidesJson);
test('W3 --all prints each why whole, the proof as it was before the chain, and no chain', ['sidesAll', 'sidesJson'], () => is(sidesAll, 0) && !has(sidesAll, "the value's steps")
  && whys(sidesJson).every((l) => sidesAll.stdout!.includes(`: ${l.text}\n${l.why!.split('\n').map((x) => `    ${x}`).join('\n')}\n`)), () => sidesAll);
test('W4 a phrase that names an argument the fact has not is passed over, not a crash of the proof', [], () => {
  const v = new Vocabulary(); v.addText('phrase(held, "<0:node> is held by <5:node>").');
  try { return v.sayAll('rule r1: kept(?A)@now :- held(?A,?B)@now').includes('held(?A,?B)'); } catch { return false; }
});
test('E2 a relation a read world derives answers in the sentence the notebook gives it', ['spat'], () => is(spat, 1) && has(spat, 'never Ch is alone on D at S  ->  FAILS · 4') && has(spat, '- `kit` is alone on `thu` at 1060'), () => spat);
test('E3 an excise in the notebook moves the lines the same as the notebook over a world without the fact', ['ex', 'wo'], () => (() => {
  const lines = (o: Out) => JSON.parse(o.stdout ?? '').cells.flatMap((c: { lines: NbLine[] }) => c.lines) as NbLine[];
  const moved = lines(ex).find((l) => l.kind === 'excise')?.answers.filter((a) => !a.sentence.startsWith(' ')) ?? [];
  const after = new Map(lines(wo).filter((l) => l.kind !== 'excise').map((l) => [l.text, l.total]));
  const before = new Map(lines(ex).filter((l) => l.kind !== 'excise').map((l) => [l.text, l.total]));
  const said = new Map(moved.map((a) => { const m = /^(.*): (\d+) -> (\d+)$/.exec(a.sentence)!; return [m[1], [Number(m[2]), Number(m[3])]]; }));
  return moved.length > 0 && [...before].every(([t, n]) => (said.get(t)?.[0] ?? n) === n && (said.get(t)?.[1] ?? n) === after.get(t));
})(), () => ({ code: ex.code, out: (ex.stdout ?? '') + (wo.stdout ?? '') }));
test('E5 a never over a rule that met an expression it could not evaluate holds only as far as it sees', ['hol'], () => is(hol, 3) && has(hol, 'note: the rule for short name met an expression it could not evaluate') && has(hol, 'never short_name(C, L)  ->  holds as far as it sees · it rests on short name'), () => hol);
test('I1 a never over a backticked name no fact holds is blind, not holds, and says to ask by variable or by name', ['recurse'], () => has(recurse, 'never `spin` calls `spin`  ->  holds as far as it sees · `spin` names nothing in the model')
  && /ask with a variable \(never X calls X\) or by name, as in: [^\n]*"spin"/.test(recurse.out) && has(recurse, 'never `nosuchfunction` calls some function  ->  holds as far as it sees · `nosuchfunction` names nothing'), () => recurse);
test('  and with a variable it fails on the function that calls itself', ['recurse'], () => has(recurse, 'never F calls F  ->  FAILS · 1') && has(recurse, '[function spin() at small.js:11] calls [function spin() at small.js:11]'), () => recurse);
test('  and over a world: a misspelt name is said, one a cell\'s rule mentions is not, one a fact has is not (review)', ['nmWorld', 'review'], () => is(nmWorld, 3) && has(nmWorld, 'never C is blocked by `paymnets`  ->  holds as far as it sees · `paymnets` names nothing in the model, so this line cannot match: check the spelling')
  && has(nmWorld, 'never C is blocked by `legal`  ->  holds\n') && !has(review, 'names nothing'), () => nmWorld);
test('H2 a rule that climbs for ever stops at ROFL_NB_LIMIT, says the budget ran out and the run was cut short, exit 3', ['climb'], () => is(climb, 3) && has(climb, '? n(5)  ->  at least 1 answer, cut short · the budget ran out before every answer was found') && has(climb, 'CUT SHORT') && climb.ms! < 20_000, () => climb);
test('H2 one that doubles, with the time far off, stops at ROFL_NB_MEMORY gigabytes of heap instead, exit 3', ['heavy'], () => is(heavy, 3) && has(heavy, 'the budget ran out') && heavy.ms! < 30_000, () => heavy);
test('F1 an empty relation asked in one book the program writes in another says which', ['fr'], () => has(fr, 'flagged is written in [audit], not in [main]: ask flagged[audit](...)'), () => fr);
test('F8 a rule reading a relation at an arity nothing writes says so on its cell', ['fr'], () => has(fr, 'note: the rule for one arg reads blocked with 1 argument, and nothing in the model can put a row there'), () => fr);
test('F9 a relation declared by edb and holding nothing is an empty answer, not one nothing defines', ['fr'], () => has(fr, '? hushed(C)  ->  0 answers') && !has(fr, 'it rests on quiet'), () => fr);
test('F2 a positional never works in a rofl cell', ['fr'], () => has(fr, 'never blocked(C, payments)  ->  holds'), () => fr);
test('F4 a datalog cell under a natural cell answers it', ['fr'], () => has(fr, 'note: answered by the cell below it') && !has(fr, 'not translated yet'), () => fr);
test('F5 a conjunctive question is refused with what to write instead', ['fr'], () => is(fr, 2) && has(fr, 'a question is one literal; write a rule that joins these'), () => fr);
test('M1 a notebook that reads a file outside its folder says so; one reading only inside does not', ['review', 'small', 'badRead'], () => has(review, "review.rofl.md: note: reads files outside this notebook's folder: ../review.rofl.md") && !has(small, 'outside this notebook') && !has(badRead, 'outside this notebook'), () => review);
test('M2 a read world\'s own reads are read, from its folder, each file once', ['chained'], () => is(chained, 0) && has(chained, '? S is an orphan  ->  1 answer\n    - `billing` is an orphan'), () => chained);
test('M2 a rule a read world leaves out is said, and whynot names it rather than calling it a gap', ['lone'], () => is(lone, 2) && has(lone, 'lone.rofl.md: left out: A service S is an orphan: a condition was not read') && has(lone, 'the rule left out of lone.rofl.md concludes it'), () => lone);
test('F3 an error in a read file is at that file\'s line', ['badRead'], () => is(badRead, 2) && has(badRead, 'bad.rofl:3: unexpected character'), () => badRead);
test('F6 a model that does not answer is stopped in bounded time and said', ['trSlow'], () => trSlow.code === 2 && has(trSlow, 'gave no answer in 2 s'), () => trSlow);
const argv = () => { try { return readFileSync(path.join(tmp, 'argv'), 'utf8').trim().split('\n'); } catch { return []; } };
test('H1 the model is called with no MCP server and no settings, from a directory of its own outside the notebook\'s project, gone after', ['review', 'self', 'trOk', 'trBad'], () => argv().length > 0 && argv().every((l) => l.includes('[--tools][][--strict-mcp-config][--setting-sources][][--no-session-persistence] ') && l.includes(` ${realpathSync(os.tmpdir())}/rofl-nb-model-`) && !existsSync(l.split(' ').pop()!)), () => ({ code: 0, out: argv().join('\n') }));
test('I5 no model to call is exit 2 and said plainly', ['trGone'], () => trGone.code === 2 && has(trGone, 'not installed'), () => trGone);
const at = (s: string) => `small.js:${kept2.split('\n').findIndex((l) => l.includes(s)) + 1}]`;
test('U1 a sentence not read names the nearest the vocabulary has', ['out'], () => /not read: F contains a throw T; the nearest sentences: [^\n]*throw/.test(out.out), () => out);
test('U2 three rules one to a line are read as three', ['three'], () => is(three, 0) && has(three, '? C is lonely  ->  2 answers') && has(three, '? T is busy  ->  1 answer') && has(three, '? C is idle  ->  1 answer'), () => three);
test('U3 translate keeps the cell that landed when a later one hangs, and sends no empty cell', ['part'], () => part.code === 2 && before(partial).includes('nobody owns.\n```\n\n```rofl\nA module M is unowned') && has(part, 'an empty natural cell, skipped') && readFileSync(count, 'utf8').split('\n').length === 3, () => part);
test('U3 translate over no natural cell says so, exit 0', ['nothing'], () => nothing.code === 0 && has(nothing, 'no natural cells to translate') && before(none) === reviewText, () => nothing);
test('U4 a promise kept and returned is not unawaited; one standing as a statement is', ['out'], () => has(out, `[load() at ${at("load('b')")} is unawaited`) && !has(out, at('const p')), () => out);
test('U5 a private method call is labelled as written', ['out'], () => has(out, `[this.#fetch() at ${at('this.#fetch(k);')} is unawaited`), () => out);
test('U6 a code file that did not parse is named on the verdict line', ['out'], () => / — not everything was read: not parsed: broken\.js \(exit 2; see npm run nb -- --help\)$/.test(out.stdout!.trim()), () => out);

// `--only PATTERN` the checks whose name it matches; `--shard I/N` the I-th of N fixed parts, which together hold every check once;
// `--shards N` each part's checks, that they hold every check once, and that a part dropping one is seen to
const arg = (flag: string) => { const i = process.argv.indexOf(flag); return i >= 0 ? process.argv[i + 1] : undefined; };
const order = Object.keys(RUNS);
const home = (t: Test, n: number) => (t.needs.length ? Math.min(...t.needs.map((r) => order.indexOf(r))) : 0) % n;
const parts = (n: number, at = home) => Array.from({ length: n }, (_, i) => TESTS.filter((t) => at(t, n) === i));
const whole = (ps: Test[][]) => ps.flat().length === TESTS.length && new Set(ps.flat()).size === TESTS.length;
const shards = Number(arg('--shards') ?? 0), shard = arg('--shard'), only = arg('--only');
if (shards) {
  parts(shards).forEach((p, i) => console.log(`shard ${i + 1}/${shards}: ${p.length} checks, runs ${[...new Set(p.flatMap((t) => t.needs))].join(' ')}\n${p.map((t) => `  ${t.name}`).join('\n')}`));
  const dropped = !whole(parts(shards, (t, n) => t === TESTS[0] ? -1 : home(t, n)));
  console.log(`${whole(parts(shards)) ? 'ok  ' : 'FAIL'} the ${shards} shards hold each of the ${TESTS.length} checks once\n${dropped ? 'ok  ' : 'FAIL'} a partition that drops a check is seen to`);
  process.exit(whole(parts(shards)) && dropped ? 0 : 1);
}
let chosen = TESTS;
if (shard) {
  const [i, n] = shard.split('/').map(Number);
  if (!(i >= 1 && i <= n)) throw new Error(`--shard takes I/N with 1 <= I <= N, not ${shard}`);
  if (!whole(parts(n))) throw new Error(`the ${n} shards do not hold each check once: npm run test:nb -- --shards ${n}`);
  chosen = parts(n)[i - 1];
}
if (only) chosen = chosen.filter((t) => new RegExp(only).test(t.name));
// a run evaluates the JS model, 1 to 3 GB of it: as many at once as the cores and the memory hold (all at once, 37 of them met the wall and answered nothing)
const queue = [...new Set(chosen.flatMap((t) => t.needs))], got: Record<string, Out> = {};
const lanes = Math.max(1, Math.min(Number(process.env.ROFL_JOBS) || os.availableParallelism(), Math.floor(os.freemem() / 3e9)));
await Promise.all(Array.from({ length: lanes }, async () => { for (let r = queue.shift(); r; r = queue.shift()) got[r] = await RUNS[r](); }));
({ engines, formsV8, review, small, self, reviewJson, fails, notRead, rewrite, extended, collided, recurse, red, blind, unpop, early, nat, trOk, trBad, trGone, unparsedOut, fr, badRead, chained, lone, trSlow, spat, ex, wo, hol, xdir, xdirFails, cjs, cjsBlind, external, decorated, scoped, scopedV8, assign, guard, passes, destructure, destructureV8, rest, restV8, assigned, assignedV8, runs, runsV8, handed, handedV8, returns, returnsV8, puts, putsV8, opened, openedV8, reached, reachedV8, exported, exportedNode, settles, settlesV8, typed, typedV8, orderV8, orderNb, v8Saw, missing, missingV8, imports, importsNode, declared, declaredTsc, climb, heavy, nmWorld, out, three, part, nothing, sides, sidesAll, sidesJson } = got);
for (const t of chosen) {
  let ok = false, o: Out | undefined;
  try { ok = t.ok(); o = t.o?.(); } catch (e) { o = { code: -1, out: `the check threw, a run it reads not named among its needs? ${(e as Error).stack}` }; }
  check(t.name, ok, o);
}
report(`notebook checks${shard ? `, shard ${shard}` : ''}${only ? `, matching ${only}` : ''}`, t0);
