// npm run js:record -- DIR --src GLOB... --run CMD... [--in SUB] [--out OUT] [--model DIR] [--again]
//
// The JS model set against what the code of DIR really does. A copy of DIR is made, the files GLOB names (`!GLOB` takes
// out) are instrumented (instrument.ts), CMD runs the repository's own tests in the copy, from SUB, and what they did
// (runtime.cjs) stands as facts beside the model over the same files (facts.ts, check.rofl, outside.rofl). Printed: how many of the
// real calls, throws and effects the model names, and what it names at a place that ran and no test saw. Every pair is
// in OUT/pairs.txt with its two lines of code. `--again` asks a record that is there, with the model as it is now;
// `--model` is `domains/cs/software/code/js` of another tree instead of `@js`. Nothing in DIR is written.
import * as fs from 'node:fs';
import * as path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { builtinModules } from 'node:module';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url)), root = path.resolve(here, '../../../../../..');
const js = path.join(root, 'domains/cs/software/code/js'), rofl = path.join(root, 'rust/target', process.env.ROFL_PROFILE ?? 'release', 'rofl');
const src: string[] = [], runs: string[] = [];
let dir = '', sub = '.', out = '', model = '@js', again = false;
for (let a = process.argv.slice(2), i = 0; i < a.length; i++) {
  if (a[i] === '--src') src.push(a[++i]);
  else if (a[i] === '--run') runs.push(a[++i]);
  else if (a[i] === '--in') sub = a[++i];
  else if (a[i] === '--out') out = path.resolve(a[++i]);
  else if (a[i] === '--model') model = a[++i];
  else if (a[i] === '--again') again = true;
  else dir = path.resolve(a[i]);
}
if (!dir || (!again && (!src.length || !runs.length))) { console.error('usage: npm run js:record -- DIR --src GLOB... --run CMD... [--in SUB] [--out OUT] [--model DIR] [--again]'); process.exit(4); }
out ||= path.join(root, '.cache/js-record', path.basename(dir));
const at = (f: string) => path.join(out, f);
const node = (f: string, args: string[], o = {}) => execFileSync(process.execPath, ['--experimental-strip-types', '--no-warnings', path.join(here, f), ...args], { maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'], ...o });

/** What the model's tables say a call of Node does, for runtime.cjs to wrap: a row of a module of Node or of a global, by its root and key; the literals its argument is asked for. */
function hosts() {
  const r = spawnSync(rofl, ['mesh', '--world', ...['api_effect', 'api_argc', 'api_arg_lit', 'api_arg_guard'].flatMap((x) => ['--print', `${x}[main]`]), '@js'], { encoding: 'utf8', maxBuffer: 1 << 30 });
  if (r.status) { process.stderr.write(r.stderr); process.exit(r.status); }
  const does: Record<string, string[]> = {}, tables: Record<string, any> = { api_argc: {}, api_arg_lit: {}, api_arg_guard: {} };
  const add = (l: unknown[], x: unknown) => { if (!l.includes(x)) l.push(x); };
  for (const [, rel, args] of r.stdout.matchAll(/^(api_\w+)\[main\]\((.*)\)\.$/gm)) {
    if (args.startsWith('typescript')) continue;
    const [root, key, a, b] = JSON.parse(`[${args.replace(/^javascript, /, '').replace(/, \w+$/, '')}]`), first = root.split('.')[0];
    if (!(builtinModules.includes(first) || first in globalThis) || /^global(This)?$/.test(first)) continue;
    if (rel === 'api_effect') { if (key || root.includes('.')) add(does[root] ??= [], key); else add(does[''] ??= [], root); } else {
      const t = ((tables[rel][root] ??= {})[key] ??= rel === 'api_argc' ? [] : {});
      add(rel === 'api_argc' ? t : (t[a] ??= []), rel === 'api_argc' ? a : b);
    }
  }
  fs.writeFileSync(at('hosts.json'), JSON.stringify({ does, argc: tables.api_argc, lit: tables.api_arg_lit, guard: tables.api_arg_guard }));
}

if (!again) {
  for (const d of ['run', 'src', 'log']) fs.rmSync(at(d), { recursive: true, force: true });
  for (const d of ['src', 'log']) fs.mkdirSync(at(d), { recursive: true });
  execFileSync('cp', ['-a', dir, at('run')]);
  const not = new Set(src.filter((g) => g[0] === '!').flatMap((g) => fs.globSync(g.slice(1), { cwd: dir })));
  const manifests = fs.globSync('**/{package,jsconfig,tsconfig*}.json', { cwd: dir, exclude: (f) => path.basename(String(f)) === 'node_modules' });
  for (const f of new Set([...src.filter((g) => g[0] !== '!').flatMap((g) => fs.globSync(g, { cwd: dir })), ...manifests])) {
    if (not.has(f) || /(^|\/)node_modules\//.test(f) || !fs.statSync(path.join(dir, f)).isFile()) continue;
    fs.mkdirSync(path.dirname(at('src/' + f)), { recursive: true });
    fs.copyFileSync(path.join(dir, f), at('src/' + f));
  }
  hosts();
  node('instrument.ts', [at('run'), at('sites'), ...src]);
  for (const c of runs) {
    const t = Date.now(), r = spawnSync('sh', ['-c', c], { cwd: path.join(at('run'), sub), encoding: 'utf8', maxBuffer: 1 << 30,
      env: { ...process.env, ROFL_RECORD: at('log'), ROFL_HOSTS: at('hosts.json'), NODE_OPTIONS: `${process.env.NODE_OPTIONS ?? ''} --require ${path.join(here, 'runtime.cjs')}` } });
    fs.appendFileSync(at('log.txt'), `$ ${c}\n${r.stdout}${r.stderr}\n`);
    const said = (r.stdout + r.stderr).split('\n').filter((l) => /\b\d+ (passing|failing|passed|failed)|^. (pass|fail) \d+/.test(l)).map((l) => l.trim()).slice(-4).join(', ');
    console.error(`${c}: exit ${r.status}, ${Math.round((Date.now() - t) / 1000)} s${said ? ', ' + said : ''}`);
  }
  if (!fs.readdirSync(at('log')).length) { console.error(`no process of the run was recorded: see ${at('log.txt')}`); process.exit(3); }
}
node('../scanner/cli.ts', [at('src'), '--out', at('src.rofl')]);
execFileSync(path.join(js, 'scanner/oxc_scan/target/release/oxc_scan'), [at('src'), '--out', at('tree')], { stdio: ['ignore', 'ignore', 'inherit'] });
fs.writeFileSync(at('ran.rofl'), node('facts.ts', [at('sites'), at('log'), at('tree')]));
// a model of another tree: its files, and those of the vocabulary of roles beside it
const listed = (d: string, f: string) => fs.readFileSync(path.join(d, f), 'utf8').trim().split('\n').map((x) => path.join(d, x));
const files = model === '@js' ? [model] : [...new Set([...listed(path.join(model, '../roles'), 'roles.files'), ...listed(model, 'js.files')])];
const world = spawnSync(rofl, ['mesh', '--world', '--print', 'n[seen]', ...files, at('src.rofl'), at('ran.rofl'), path.join(here, 'check.rofl'), path.join(here, 'outside.rofl')], { encoding: 'utf8', maxBuffer: 1 << 30 });
if (world.status) { process.stderr.write(world.stderr); process.exit(world.status); }

// where each node stands, for the pairs
const where = new Map<string, string>(), text = new Map<string, string>();
for (const l of fs.readFileSync(at('tree'), 'utf8').split('\n')) { const m = /^node\[ast_oxc\]\((\S+), \w+, "(.*)"\)|^start\[ast_oxc\]\((\S+), (\d+)\)/.exec(l); if (m) m[1] ? where.set(m[1], m[2]) : where.set(m[3], where.get(m[3]) + '\0' + m[4]); }
const show = (n: string) => {
  const [f, o] = (where.get(n) ?? '').split('\0');
  if (!o) return n;
  if (!text.has(f)) text.set(f, fs.readFileSync(at('src/' + f), 'utf8'));
  const t = text.get(f)!, b = t.lastIndexOf('\n', +o - 1) + 1, line = t.slice(b, (t.indexOf('\n', +o) + 1 || t.length + 1) - 1);
  return `${f}:${t.slice(0, b).split('\n').length}:${+o - b + 1} ${line.trim().slice(0, 100)}`;
};
const count = new Map<string, number>(), pairs: string[] = [];
for (const m of world.stdout.matchAll(/^n\[seen\]\((\w+), (\w+|"[^"]*"), (.*)\)\.$/gm)) { count.set(m[1], (count.get(m[1]) ?? 0) + 1); pairs.push(`${m[1]}\t${show(m[2])}\t${show(m[3])}`); }
fs.writeFileSync(at('pairs.txt'), pairs.sort().join('\n') + '\n');
const c = (k: string) => count.get(k) ?? 0, pc = (a: number, b: number) => (b ? `${((100 * a) / b).toFixed(1)} %` : '-');
const row = (what: string, k: string) => console.log(`${what.padEnd(46)} ${String(c(k + '_found')).padStart(6)} of ${String(c(k + '_found') + c(k + '_missed')).padStart(6)}  ${pc(c(k + '_found'), c(k + '_found') + c(k + '_missed')).padStart(7)}`);
console.log(`what the run saw, and the model names`);
row('a call and the function it entered', 'call');
console.log(`  besides, calls whose function only the tests brought, or a package that ran them (outside.rofl): ${c('call_outside')}`);
row('a function handed to the engine\'s own code', 'handed'); row('a getter or a setter', 'getter');
row('a throw and the try that took it', 'throw'); row('a call of the host and its effect', 'host'); row('a function and what it does outside', 'effect');
console.log(`  besides, effects the model says of the one who handed over the function that does them, and not of who ran it: ${c('effect_elsewhere')}`);
console.log('effects the model names of a function that ran, by what each hangs on, and how many of them the run saw: ' + ['always', 'under_a_test', 'only_if', 'in_a_catch'].map((k) => `${k.replaceAll('_', ' ')} ${c('seen_' + k)} of ${c('seen_' + k) + c('unseen_' + k)}`).join(', '));
console.log(`effects missed though the model names every call on the way (it says there: one of several): ${c('effect_unsure')} of ${c('effect_missed')}`);
console.log(`effects missed only because a call on the way to them was: ${c('effect_by_a_call')} of ${c('effect_missed')}`);
console.log(`effects missed, and said at a call of the function as another's (a listener, one of several it was handed): ${c('effect_by_other')}; an unknown call at it or below is named: ${c('effect_open')}`);
console.log(`effects missed in silence (no unknown call that led there is named either): ${c('effect_silent')} of ${c('effect_missed')}`);
const extra = c('strange') + c('untried'), named = c('call_found') + c('handed_found') + extra;
console.log(`what the model names at the calls that ran: ${named}; seen by no test: ${extra} (${pc(extra, named)}), of them the function ran elsewhere ${c('strange')}, never ran at all ${c('untried')}; false whatever the tests did: ${c('impossible')}${c('unrecorded') ? `; ${c('unrecorded')} more name functions of files the run did not record, of which it says nothing` : ''}`);
console.log(`at the calls that ran 100 times and more: ${c('named_often')}; the function ran, but not from there: ${c('strange_often')} (${pc(c('strange_often'), c('named_often'))})`);
console.log(`calls of which the model is wrong and says nothing right: ${c('only_wrong')}; it says itself it does not know: ${c('admits')} of ${c('missed_site')} missed`);
console.log(`every pair with its code: ${at('pairs.txt')}`);
