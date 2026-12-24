// npm run rs:record -- DIR [--src SUBDIR]... [--run CMD]... [--out OUT] [--model DIR] [--again]
//
// The Rust model set against what the code of DIR really does. A copy of DIR is made and CMD (`cargo test`) runs there,
// each binary it starts under callgrind, which writes every call of a function by a function with their files and lines
// (seen.ts). Those between two functions of SUBDIR (`src`) stand as facts beside the model over the same files, and
// check.rofl compares. Printed: how many of the real calls the model names, and what it names at a line that ran and no
// test saw. Every pair is in OUT/pairs.txt with its line of code. `--again` asks a record that is there, with the model
// as it is now; `--model` is `domains/cs/software/code/rust` of another tree instead of `@rust`. Nothing in DIR is written.
import * as fs from 'node:fs';
import * as path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { seen } from './seen.ts';

const here = path.dirname(fileURLToPath(import.meta.url)), root = path.resolve(here, '../../../../../..');
const rust = path.join(root, 'domains/cs/software/code/rust'), rofl = path.join(root, 'rust/target/release/rofl');
const src: string[] = [], runs: string[] = [];
let dir = '', out = '', model = '@rust', again = false;
for (let a = process.argv.slice(2), i = 0; i < a.length; i++) {
  if (a[i] === '--src') src.push(a[++i]);
  else if (a[i] === '--run') runs.push(a[++i]);
  else if (a[i] === '--out') out = path.resolve(a[++i]);
  else if (a[i] === '--model') model = a[++i];
  else if (a[i] === '--again') again = true;
  else dir = path.resolve(a[i]);
}
if (!dir) { console.error('usage: npm run rs:record -- DIR [--src SUBDIR]... [--run CMD]... [--out OUT] [--model DIR] [--again]'); process.exit(4); }
if (!src.length) src.push('src');
if (!runs.length) runs.push('cargo test');
out ||= path.join(root, '.cache/rs-record', path.basename(dir));
const at = (f: string) => path.join(out, f);

if (!again) {
  if (spawnSync('valgrind', ['--version']).status !== 0) { console.error('rs:record runs the tests under valgrind (callgrind), which is not installed'); process.exit(3); }
  for (const d of ['run', 'log', 'log.txt', 'asm']) fs.rmSync(at(d), { recursive: true, force: true });
  fs.mkdirSync(at('log'), { recursive: true });
  execFileSync('cp', ['-a', dir, at('run')]);
  fs.rmSync(at('run/target'), { recursive: true, force: true });
  const host = /^host: (.*)$/m.exec(execFileSync('rustc', ['-vV'], { encoding: 'utf8' }))![1].toUpperCase().replaceAll('-', '_');
  for (const c of runs) {
    const t = Date.now(), r = spawnSync('sh', ['-c', c], { cwd: at('run'), encoding: 'utf8', maxBuffer: 1 << 30, env: { ...process.env, CARGO_TARGET_DIR: at('target'), CARGO_PROFILE_DEV_OPT_LEVEL: '0', CARGO_PROFILE_TEST_OPT_LEVEL: '0',
      // no function is written into its caller, so that none is missing from the record
      RUSTC_BOOTSTRAP: '1', RUSTFLAGS: `${process.env.RUSTFLAGS ?? ''} -Zinline-mir=no`,
      [`CARGO_TARGET_${host}_RUNNER`]: `valgrind -q --tool=callgrind --trace-children=yes --callgrind-out-file=${at('log')}/%p` } });
    fs.appendFileSync(at('log.txt'), `$ ${c}\n${r.stdout}${r.stderr}\n`);
    const said = [...r.stdout.matchAll(/(\d+) passed; (\d+) failed/g)].reduce((s, m) => [s[0] + +m[1], s[1] + +m[2]], [0, 0]);
    console.error(`${c}: exit ${r.status}, ${Math.round((Date.now() - t) / 1000)} s, ${said[0]} passed, ${said[1]} failed`);
  }
  if (!fs.readdirSync(at('log')).length) { console.error(`no process of the run was recorded: see ${at('log.txt')}`); process.exit(3); }
}
const tree = src.map((d) => execFileSync(path.join(rust, 'scanner/rs_tree/target/release/rs_tree'), [at('run/' + d), d + '/'], { encoding: 'utf8', maxBuffer: 2 ** 31 - 1 })).join('');
// the crates of DIR by the names other files call them by
const crates = fs.globSync('**/Cargo.toml', { cwd: at('run') }).flatMap((f) => {
  const t = fs.readFileSync(at('run/' + f), 'utf8'), sect = (s: string) => new RegExp(`^\\[${s}\\]([^]*?)(?=^\\[|(?![^]))`, 'm').exec(t)?.[1] ?? '';
  const get = (s: string, k: string) => new RegExp(`^${k}\\s*=\\s*"(.*?)"`, 'm').exec(sect(s))?.[1], name = get('lib', 'name') ?? get('package', 'name')?.replaceAll('-', '_');
  const lib = path.join(path.dirname(f), get('lib', 'path') ?? 'src/lib.rs');
  return name && fs.existsSync(at('run/' + lib)) ? [`extern_crate("${name}", "${lib}").\n`] : [];
});
const { facts, show, left } = seen(at('log'), at('run'), tree);
const unmade = new Set([...tree.matchAll(/^file\[ast_rs\]\("(\w+)_root", "([^"]+)"\)/gm)].filter((m) => left.includes(m[2])).map((m) => m[1]));
fs.writeFileSync(at('src.rofl'), tree.split('\n').filter((l) => !unmade.has(/"(n\w+?)_/.exec(l)?.[1] ?? '')).join('\n') + crates.join(''));
if (left.length) console.log(`left out, as no test compiled them: ${left.join(', ')}`);
fs.writeFileSync(at('ran.rofl'), facts);
// a model of another tree: its files, and the vocabulary of roles they stand on
const listed = (d: string, f: string) => fs.readFileSync(path.join(d, f), 'utf8').trim().split('\n').filter((l) => l && !l.startsWith('--')).map((x) => path.join(d, x));
const files = model === '@rust' ? [model] : [...new Set([...listed(path.join(model, '../roles'), 'roles.files'), ...listed(model, 'rust.files')])];
const world = spawnSync(rofl, ['mesh', '--world', '--print', 'n[seen]', ...files, at('src.rofl'), at('ran.rofl'), path.join(here, 'check.rofl')], { encoding: 'utf8', maxBuffer: 1 << 30 });
if (world.status || / refused: /.test(world.stderr)) { process.stderr.write(world.stderr); process.exit(world.status || 2); }

const count = new Map<string, number>(), pairs: string[] = [], told = new Set<string>(), unrun: string[] = [];
for (const m of world.stdout.matchAll(/^n\[seen\]\((\w+), "([^"]*)", (\d+), "([^"]*)"\)\.$/gm)) {
  const k = m.slice(2, 5).join();
  if (m[1] === 'unrun') { unrun.push(k); continue; }
  if (['compiled', 'indirect', 'inlined'].includes(m[1])) told.add(k);
  count.set(m[1], (count.get(m[1]) ?? 0) + 1);
  pairs.push(`${m[1]}\t${show(m[2], +m[3])}\t${show(m[4])}`);
}
fs.writeFileSync(at('pairs.txt'), pairs.sort().join('\n') + '\n');
const c = (k: string) => count.get(k) ?? 0, pc = (a: number, b: number) => (b ? `${((100 * a) / b).toFixed(1)} %` : '-');
console.log(`calls of the run the model names: ${c('found')} of ${c('found') + c('missed')} (${pc(c('found'), c('found') + c('missed'))}); of the missed it says itself it does not know: ${c('admits')}`);
console.log(`what the model names at the lines that ran: ${c('found') + c('unseen')}; seen by no test: ${c('unseen')} (${pc(c('unseen'), c('found') + c('unseen'))}); a namesake of what really ran: ${c('namesake')}`);
const false_ = c('unseen') - told.size;
console.log(`of the unseen the compiler wrote ${c('compiled')}, ${c('indirect')} go through \`dyn\` or the library and ${c('inlined')} are always inlined; false: ${false_} (${pc(false_, c('found') + c('unseen'))}), of them ${unrun.filter((k) => !told.has(k)).length} a function no test ran anywhere, of which the run says nothing`);
console.log(`of the missed the model gives as a candidate (callers_unsure): ${c('unsure')}`);
if (c('dropped') + c('kept')) console.log(`drops at the end of a scope it names: ${c('dropped')} of ${c('dropped') + c('kept')}; and ${c('undropped')} the run did not make in a function it entered`);
console.log(`functions the run entered and the model names no call of: ${c('unled')}`);
console.log(`functions of ${src.join(', ')} the run entered: ${c('entered')} of ${c('entered') + c('never')}`);
console.log(`every pair with its code: ${at('pairs.txt')}`);
