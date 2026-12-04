// The new engine (`rofl mesh --world`, rust/rofl/src/bin/rofl/mesh) over every world `npm test` checks, against the golden census:
// rows per relation as facts/goldens.rofl pins them. The engine's own bookkeeping ([$kernel], witnesses, cells) is
// not the new engine's and is left out. Writes a table to stdout: world, verdict, seconds, what moved.
//   node --experimental-strip-types scripts/mesh_goldens.ts [--jobs N] [--bin PATH] [--only W...]
import { spawn } from 'node:child_process';
import * as path from 'node:path';
import { worlds, declared, placed, parse, expectedRefusal, type World } from './goldens.ts';
import { belowFiles } from './agg_select.ts';

const ROOT = path.resolve(import.meta.dirname, '..');
const args = process.argv.slice(2);
const BIN = args.includes('--bin') ? path.resolve(args[args.indexOf('--bin') + 1]) : path.join(ROOT, 'rust/target', process.env.ROFL_PROFILE || 'fast', 'rofl');
const jobs = Number(args.includes('--jobs') ? args[args.indexOf('--jobs') + 1] : 3);
const only = args.includes('--only') ? new Set(args.slice(args.indexOf('--only') + 1)) : null;
const golden = parse();
const seen = new Set<string>();
const all: World[] = [...worlds(), ...declared()].filter((w) => !seen.has(w.name) && seen.add(w.name) && golden.has(w.name) && (!only || only.has(w.name)));

// the engine's own books ($kernel, $explain) and the raw trees of the scanners, which its lower stage cuts, are not compared
// and a name the golden census cannot spell (a digit in the name or book) is counted there under @other, not compared
const ours = (rel: string): boolean => /^[a-z_]+\[[a-z$]+\]$/.test(rel) && !/\[(\$|ast_)/.test(rel);

// a fixture written to be refused is offered alone, as the golden harness offers it, and left out of the world when refused
function alone(f: string, retract: string[], want: string, ticks?: number, strata?: boolean): Promise<string> {
  return new Promise((done) => {
    const p = spawn(BIN, ['mesh', '-w', '1', '--world', ...(strata ? ['--strata'] : []), ...(ticks ? ['--ticks', String(ticks)] : []), ...retract.flatMap((x) => ['--retract', x]), ...belowFiles([f]).flatMap((b) => ['--below', b]), path.join(ROOT, 'boot.rofl'), f], { cwd: ROOT });
    let err = '';
    p.stdout.on('data', () => {});
    p.stderr.on('data', (d) => (err += d));
    const timer = setTimeout(() => p.kill('SIGKILL'), 60_000);
    p.on('close', (code) => {
      clearTimeout(timer);
      // refused whole, or the file refused at the door and the world left without it
      const said = err.split('\n').filter((l) => /refused|broken/.test(l)).join(' ');
      // a world in sentences is refused by a sentence the reader could not read, as the golden harness refuses it
      const unread = /not everything was read/.test(err) && err.includes(want);
      done(code === 2 || code === 3 || / refused: /.test(err) ? said || 'refused' : unread ? want : '');
    });
  });
}

async function run(w: World): Promise<string> {
  const notes: string[] = [];
  const kept: string[] = [];
  const files = placed(w).files;
  for (const [i, f] of files.entries()) {
    const want = expectedRefusal(f);
    if (!want) { kept.push(f); continue; }
    // a world in sentences is offered as written: the reader's report says what it could not read
    let said = await alone(f, w.retract ?? [], want, w.ticks, w.strata);
    if (!said && w.files[i].endsWith('.rofl.md')) said = await alone(path.resolve(ROOT, w.files[i]), w.retract ?? [], want, w.ticks, w.strata);
    if (!said) { kept.push(f); notes.push(`${path.basename(f)} was to be refused and loaded`); }
    else if (!said.includes(want)) notes.push(`${path.basename(f)} refused, not for '${want}': ${said}`);
  }
  return new Promise((done) => {
    const t0 = Date.now();
    const files = [path.join(ROOT, 'boot.rofl'), ...kept];
    const p = spawn(BIN, ['mesh', '-w', '2', '--world', ...(w.strata ? ['--strata'] : []), ...(w.budget ? ['--budget', String(w.budget)] : []), ...(w.space ? ['--space', String(w.space)] : []), ...(w.explain ? ['--explain'] : []), ...(w.ticks ? ['--ticks', String(w.ticks)] : []), ...(w.retract ?? []).flatMap((f) => ['--retract', f]), ...belowFiles(kept).flatMap((f) => ['--below', f]), ...files], { cwd: ROOT });
    let out = '', err = '';
    p.stdout.on('data', (d) => (out += d));
    p.stderr.on('data', (d) => (err += d));
    const timer = setTimeout(() => p.kill('SIGKILL'), 60_000);
    p.on('close', (code, sig) => {
      clearTimeout(timer);
      const secs = ((Date.now() - t0) / 1000).toFixed(1);
      const opts = [w.ticks && `ticks=${w.ticks}`, w.budget && 'budget', w.space && 'space'].filter(Boolean).join(',');
      const tag = (v: string, why: string): void => done(`${w.name}\t${v}\t${secs}\t${opts}\t${why.replace(/\s+/g, ' ').slice(0, 300)}`);
      if (sig) return tag('timeout', '');
      if (code !== 0 && code !== 3) return tag(err.includes('panicked') ? 'crash' : 'refused', err.split('\n').filter((l) => /refused|panicked|broken|not built/.test(l)).slice(0, 3).join(' | ') || err.slice(-300));
      const mine = new Map<string, number>();
      for (const l of out.split('\n')) {
        const [rel, n] = l.split('\t');
        if (rel && n && ours(rel) && !rel.startsWith('$')) mine.set(rel, (mine.get(rel) ?? 0) + Number(n));
      }
      const g = golden.get(w.name)!.census;
      const moved: string[] = [];
      for (const rel of new Set([...g.keys(), ...mine.keys()])) {
        if (!ours(rel)) continue;
        const a = g.get(rel) ?? 0, b = mine.get(rel) ?? 0;
        if (a !== b) moved.push(`${rel} ${a}->${b}`);
      }
      moved.push(...notes);
      tag(code === 3 ? (moved.length ? 'walled-differs' : 'walled-same') : moved.length ? 'differs' : 'same', moved.join('; '));
    });
  });
}

const queue = [...all];
const rows: string[] = [];
await Promise.all(Array.from({ length: jobs }, async () => {
  for (let w = queue.shift(); w; w = queue.shift()) rows.push(await run(w));
}));
rows.sort();
console.log('world\tverdict\tseconds\toptions\twhat');
for (const r of rows) console.log(r);
const by = new Map<string, number>();
for (const r of rows) by.set(r.split('\t')[1], (by.get(r.split('\t')[1]) ?? 0) + 1);
console.error(`${rows.length} worlds: ${[...by].map(([k, n]) => `${k} ${n}`).join(', ')}`);
