// foreign.ts — `npm run js:v8 -- DIR --src GLOB... --run CMD... [--out OUT] [--again]`: the values of code nobody marked.
// A copy of DIR is rewritten (values.ts), CMD runs its tests there, and the value V8 showed at every expression is set
// against what @js names there. OUT/values.txt has every place with its line of code; `--again` asks a kept run anew.
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { instrument, nodes, type Place } from './values.ts';

const here = import.meta.dirname, root = path.resolve(here, '../../../../../..'), js = path.join(here, '..');
const rofl = path.join(root, `rust/target/${process.env.ROFL_PROFILE ?? 'release'}/rofl`);

export function foreign(args: string[]): void {
  const src: string[] = [], runs: string[] = [];
  let dir = '', out = '', again = false;
  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--src') src.push(args[++i]);
    else if (args[i] === '--run') runs.push(args[++i]);
    else if (args[i] === '--out') out = path.resolve(args[++i]);
    else if (args[i] === '--again') again = true;
    else dir = path.resolve(args[i]);
  }
  out ||= path.join(root, '.cache/js-values', path.basename(dir));
  const at = (f: string) => path.join(out, f);
  if (!again) {
    for (const d of ['run', 'src', 'log']) fs.rmSync(at(d), { recursive: true, force: true });
    for (const d of ['src', 'log']) fs.mkdirSync(at(d), { recursive: true });
    execFileSync('cp', ['-a', dir, at('run')]);
    const all = (g: string) => fs.globSync(g, { cwd: dir }).filter((f) => !/(^|\/)node_modules\//.test(f));
    const not = new Set(src.filter((g) => g[0] === '!').flatMap((g) => all(g.slice(1)))), places: Place[] = [];
    for (const f of new Set(src.filter((g) => g[0] !== '!').flatMap(all))) {
      if (not.has(f)) continue;
      const text = fs.readFileSync(path.join(dir, f), 'utf8'), n = places.length;
      fs.mkdirSync(path.dirname(at('src/' + f)), { recursive: true });
      fs.writeFileSync(at('src/' + f), text);
      try { fs.writeFileSync(at('run/' + f), instrument(text, f, places)); } catch (e) { places.length = n; console.error(`left as it is: ${(e as Error).message}`); }
    }
    for (const f of all('**/package.json')) { fs.mkdirSync(path.dirname(at('src/' + f)), { recursive: true }); fs.copyFileSync(path.join(dir, f), at('src/' + f)); }
    fs.writeFileSync(at('places.json'), JSON.stringify(places));
    for (const c of runs) {
      const r = spawnSync('sh', ['-c', c], { cwd: at('run'), encoding: 'utf8', maxBuffer: 1 << 30, env: { ...process.env, ROFL_RECORD: at('log'), NODE_OPTIONS: `--require ${path.join(here, 'values.cjs')}` } });
      fs.writeFileSync(at('log.txt'), r.stdout + r.stderr);
      console.error(`${c}: exit ${r.status}`);
    }
  }
  const places: Place[] = JSON.parse(fs.readFileSync(at('places.json'), 'utf8'));
  execFileSync(process.execPath, ['--experimental-strip-types', '--no-warnings', path.join(js, 'scanner/cli.ts'), at('src'), '--out', at('src.rofl')], { stdio: ['ignore', 'ignore', 'inherit'] });
  execFileSync(path.join(js, 'scanner/oxc_scan/target/release/oxc_scan'), [at('src'), '--out', at('tree')], { stdio: 'ignore' });
  const node = nodes(places, fs.readFileSync(at('tree'), 'utf8')), rows = new Set<string>(), lost = new Map<string, number>();
  const tag = (i: number) => `"${places[i].file}", "${i}"`;
  for (const g of fs.readdirSync(at('log'))) for (const l of fs.readFileSync(at('log/' + g), 'utf8').trimEnd().split('\n')) {
    const [i, v] = l.split('\t');
    if (!node[+i]) { lost.set(places[+i].kind, (lost.get(places[+i].kind) ?? 0) + 1); continue; }
    if (v === '*' || v === 'promise') continue; // a promise is asked for what it brings
    rows.add(`read_at[v8](${tag(+i)}, ${node[+i]}).`); rows.add(`saw[v8](${tag(+i)}, ${v}).`);
  }
  if (lost.size) console.error(`not in the tree: ${[...lost].map((x) => x.join(' ')).join(', ')}`);
  fs.writeFileSync(at('saw.rofl'), [...rows].sort().join('\n') + '\n');
  const w = spawnSync(rofl, ['mesh', '--world', ...['missed', 'open', 'whole', 'sure', 'more'].flatMap((r) => ['--print', `v8_${r}[main]`]), '@js', at('src.rofl'), at('saw.rofl'), path.join(root, 'examples/checks/js-v8-check.rofl')], { encoding: 'utf8', maxBuffer: 1 << 30 });
  if (w.status !== 0 || /^\S+ refused/m.test(w.stderr)) { process.stderr.write(w.stderr ?? String(w.error)); process.exit(w.status ?? 1); }
  const text = new Map<string, string[]>(), said: string[] = [], n = new Map<string, Set<string>>();
  for (const m of w.stdout.matchAll(/^v8_(\w+)(?:\[main\])?\("(.*?)", "(\d+)"(?:, (.*))?\)\.?$/gm)) {
    const p = places[+m[3]];
    if (!text.has(p.file)) text.set(p.file, fs.readFileSync(at('src/' + p.file), 'utf8').split(/\r\n|[\n\r\u2028\u2029]/));
    const line = text.get(p.file)![p.line - 1];
    said.push(`${m[1]}\t${p.kind}\t${p.file}:${p.line}:${p.col}\t${m[4] ?? ''}\t${line.slice(p.col - 1, p.col + 60)}\t| ${line.trim().slice(0, 100)}`);
    n.set(m[1], (n.get(m[1]) ?? new Set()).add(m[3]));
  }
  fs.writeFileSync(at('values.txt'), said.sort().join('\n') + '\n');
  const c = (k: string) => n.get(k)?.size ?? 0, all = new Set(['missed', 'open', 'whole'].flatMap((k) => [...(n.get(k) ?? [])])).size;
  console.log(`${all} places: ${c('whole')} named whole (${c('sure')} of them for certain), ${c('open')} open, ${c('missed')} missed; more is named at ${c('more')}; ${at('values.txt')}`);
}
