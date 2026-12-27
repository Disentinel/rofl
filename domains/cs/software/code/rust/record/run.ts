// npm run rs:record -- DIR [--src SUBDIR]... [--run CMD]... [--out OUT] [--model DIR] [--again]
//
// The Rust model set against what the code of DIR really does. A copy of DIR is made, with what its repository keeps
// beside it, and CMD (`cargo test`) runs there. The tests cargo starts run in processes of their own, several at once,
// under callgrind, which writes every call of a function by a function with their files and lines (seen.ts); one that
// does not end in LIMIT is stopped, named, and what it did until then counts. The calls between two functions of SUBDIR
// (`src`) stand as facts beside the model over the same files, and check.rofl compares. Printed: how many of the real
// calls the model names, and what it names at a line that ran and no test saw. Every pair is in OUT/pairs.txt with its
// line of code. `--again` asks a record that is there, with the model as it is now; `--model` is
// `domains/cs/software/code/rust` of another tree instead of `@rust`. Nothing in DIR is written.
import * as fs from 'node:fs';
import * as path from 'node:path';
import * as os from 'node:os';
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { callgrind } from './runner.ts';
import { bins, seen } from './seen.ts';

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

const LIMIT_S = 20, jobs = Number(process.env.ROFL_JOBS) || os.availableParallelism(), node = ['--experimental-strip-types', '--no-warnings'];
const pool = async (work: (() => Promise<unknown>)[]) => { await Promise.all(Array.from({ length: jobs }, async () => { for (let w; (w = work.shift());) await w(); })); };
const since = (t: number) => `${Math.round((Date.now() - t) / 1000)} s`;

if (!again) {
  if (spawnSync('valgrind', ['--version']).status !== 0) { console.error('rs:record runs the tests under valgrind (callgrind), which is not installed'); process.exit(3); }
  for (const d of ['run', 'tree', 'log', 'log.txt', 'tests.jsonl', 'asm']) fs.rmSync(at(d), { recursive: true, force: true });
  fs.mkdirSync(at('log'), { recursive: true });
  // what the repository holds beside DIR stands beside the copy: a build may read `../../boot.rofl`
  const top = spawnSync('git', ['-C', dir, 'rev-parse', '--show-toplevel'], { encoding: 'utf8' }).stdout.trim(), rel = top ? path.relative(top, fs.realpathSync(dir)) : '';
  fs.mkdirSync(path.dirname(at(path.join('tree', rel))), { recursive: true });
  if (rel) execFileSync('sh', ['-c', 'git -C "$1" ls-files -z -- . ":!$2" | tar -C "$1" --null -T - -cf - | tar -C "$3" -xf -', 'sh', top, rel, at('tree')]);
  execFileSync('cp', ['-a', dir, at(path.join('tree', rel))]);
  fs.rmSync(at(path.join('tree', rel, 'target')), { recursive: true, force: true });
  fs.symlinkSync(path.join('tree', rel), at('run'));
  const host = /^host: (.*)$/m.exec(execFileSync('rustc', ['-vV'], { encoding: 'utf8' }))![1].toUpperCase().replaceAll('-', '_');
  for (const c of runs) {
    let t = Date.now();
    // the lines alone of what the compiler knows for a debugger: the binaries are half as long, and nothing else is read
    const debug = Object.fromEntries(['DEV', 'TEST'].flatMap((p) => [[`CARGO_PROFILE_${p}_OPT_LEVEL`, '0'], [`CARGO_PROFILE_${p}_DEBUG`, 'line-tables-only']]));
    const r = spawnSync('sh', ['-c', c], { cwd: fs.realpathSync(at('run')), encoding: 'utf8', maxBuffer: 1 << 30, env: { ...process.env, CARGO_TARGET_DIR: at('target'), ...debug,
      // no function is written into its caller, so that none is missing from the record; the library's checks of its own pointers are a third of the work and call nobody; and a call of another crate is written by name, not through a table
      RUSTC_BOOTSTRAP: '1', RUSTFLAGS: `${process.env.RUSTFLAGS ?? ''} -Zinline-mir=no -Zub-checks=no -Zplt=yes`,
      // under valgrind threads take turns, and an engine of several workers waits for itself
      ROFL_JOBS: '1',
      [`CARGO_TARGET_${host}_RUNNER`]: [process.execPath, ...node, path.join(here, 'runner.ts'), out].join(' ') } });
    const log = (s: string) => fs.appendFileSync(at('log.txt'), s);
    log(`$ ${c}\n${r.stdout}${r.stderr}\n`);
    console.error(`${c}: exit ${r.status}, ${since(t)}`);
    t = Date.now();
    const count = { passed: 0, failed: 0 }, cut: string[] = [];
    const tally = (s: string) => { for (const m of s.matchAll(/(\d+) (passed|failed)[;.]/g)) count[m[2] as 'passed'] += +m[1]; };
    tally(r.stdout);
    type Bin = { bin: string; args: string[]; tests: string[]; cwd: string; env: NodeJS.ProcessEnv };
    const found: Bin[] = fs.existsSync(at('tests.jsonl')) ? fs.readFileSync(at('tests.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l)) : [];
    fs.rmSync(at('tests.jsonl'), { force: true });
    const work: (() => Promise<unknown>)[] = [];
    // a process of valgrind takes a second to stand up, so a binary of many tests gives several to each
    const few = ({ tests, ...b }: Bin): Bin[] => { const n = Math.ceil(tests.length / (4 * jobs)); return Array.from({ length: Math.ceil(tests.length / n) }, (_, i) => ({ ...b, tests: tests.slice(i * n, i * n + n) })); };
    const run = (b: Bin) => () => new Promise<void>((done) => {
      const p = spawn('valgrind', [...callgrind(at('log')), b.bin, ...b.args, '--exact', ...b.tests], { cwd: b.cwd, env: { ...b.env, RUST_TEST_THREADS: '1' }, detached: true, stdio: ['ignore', 'pipe', 'pipe'] });
      let said = '', over = false;
      for (const s of [p.stdout, p.stderr]) s.on('data', (d: Buffer) => { said += d; });
      // callgrind writes what it has when it is asked to end; whatever the test started ends with it
      const end = (s: NodeJS.Signals) => { try { process.kill(-p.pid!, s); } catch { /* it ended */ } };
      const clock = setTimeout(() => { over = true; end('SIGTERM'); }, LIMIT_S * 1000), last = setTimeout(() => end('SIGKILL'), (LIMIT_S + 60) * 1000);
      p.on('exit', () => end('SIGTERM'));
      p.on('close', () => {
        clearTimeout(clock); clearTimeout(last);
        log(`$ ${path.basename(b.bin)} ${b.tests.join(' ')}\n${said}\n`);
        tally(said);
        if (over) {
          const begun = b.tests.filter((x) => new RegExp(`^test ${x.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}( - .*)? \\.\\.\\. `, 'm').test(said)), at = begun.at(-1) ?? b.tests[0], rest = b.tests.slice(b.tests.indexOf(at) + 1);
          count.passed += (said.match(/\.\.\. ok$/gm) ?? []).length; count.failed += (said.match(/\.\.\. FAILED$/gm) ?? []).length;
          // it may have come late in its process: once more alone, before it is given up
          if (b.tests.length > 1 && at !== b.tests[0]) work.push(run({ ...b, tests: [at] })); else cut.push(`${path.basename(b.bin).replace(/-[0-9a-f]{16}$/, '')} ${at}`);
          if (rest.length) work.push(run({ ...b, tests: rest }));
        }
        done();
      });
    });
    work.push(...found.flatMap(few).map(run));
    await pool(work);
    // a test may leave a process behind (`rofl ask` keeps a world live): it ends too, and says what it did
    const left = (s: string) => spawnSync('pkill', [s, '-f', `callgrind-out-file=${at('log')}/`]).status === 0;
    if (left('-TERM')) for (const end = Date.now() + 60_000; left('-0') && Date.now() < end;) await new Promise((r) => setTimeout(r, 500));
    console.error(`${found.length} test binaries under callgrind: ${since(t)}, ${count.passed} passed, ${count.failed} failed, ${cut.length} stopped at ${LIMIT_S} s, what they did until then is counted${cut.map((x) => `\n  ${x}`).join('')}`);
  }
  if (!fs.readdirSync(at('log')).length) { console.error(`no process of the run was recorded: see ${at('log.txt')}`); process.exit(3); }
}
// the folder whole, so that a macro of one part is known in another, then what is of `src`
const whole = execFileSync(path.join(rust, 'scanner/rs_tree/target/release/rs_tree'), [at('run')], { encoding: 'utf8', maxBuffer: 2 ** 31 - 1 });
const beside = new Set([...whole.matchAll(/^file\[ast_rs\]\("(\w+)_root", "([^"]+)"\)/gm)].filter((m) => !src.some((d) => d === '.' || m[2].startsWith(d + '/'))).map((m) => m[1]));
const tree = whole.split('\n').filter((l) => !beside.has(/"(n\w+?)_/.exec(l)?.[1] ?? '')).join('\n');
// what the compiler wrote into each binary that ran: read once and kept
{
  const t = Date.now(), unread = [...bins(at('log'))].filter((b) => !fs.existsSync(at(`asm/${path.basename(b)}`)));
  fs.mkdirSync(at('asm'), { recursive: true });
  fs.writeFileSync(at('files.txt'), [...new Set([...whole.matchAll(/^(?:file|written)\[ast_rs\]\("[^"]+", "([^"]+)"/gm)].map((m) => m[1]))].join('\n'));
  // the compiler says a file of the sources from the workspace's folder
  const home = path.dirname(spawnSync('cargo', ['locate-project', '--workspace', '--message-format', 'plain'], { cwd: fs.realpathSync(at('run')), encoding: 'utf8' }).stdout.trim() || at('run/x'));
  await pool(unread.map((b) => () => new Promise<void>((done, no) => spawn(process.execPath, [...node, path.join(here, 'built.ts'), b, home, at('run'), at('files.txt'), at(`asm/${path.basename(b)}`)], { stdio: ['ignore', 'ignore', 'inherit'] })
    .on('close', (code) => (code ? no(new Error(`${b} was not read`)) : done())))));
  if (unread.length) console.error(`${unread.length} binaries read: ${since(t)}`);
}
const { facts, show, left } = seen(at('log'), at('run'), tree);
const unmade = new Set([...tree.matchAll(/^file\[ast_rs\]\("(\w+)_root", "([^"]+)"\)/gm)].filter((m) => left.includes(m[2])).map((m) => m[1]));
fs.writeFileSync(at('src.rofl'), tree.split('\n').filter((l) => !unmade.has(/"(n\w+?)_/.exec(l)?.[1] ?? '')).join('\n'));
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
