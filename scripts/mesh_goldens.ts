// The new engine (rust/mesh, `rofl-mesh --world`) over every world `npm test` checks, against the golden census:
// rows per relation as facts/goldens.rofl pins them. The engine's own bookkeeping ([$kernel], witnesses, cells) is
// not the new engine's and is left out. Writes a table to stdout: world, verdict, seconds, what moved.
//   node --experimental-strip-types scripts/mesh_goldens.ts [--jobs N] [--bin PATH] [--only W...]
import { spawn } from 'node:child_process';
import * as path from 'node:path';
import { worlds, declared, placed, parse, type World } from './goldens.ts';

const ROOT = path.resolve(import.meta.dirname, '..');
const args = process.argv.slice(2);
const BIN = args.includes('--bin') ? path.resolve(args[args.indexOf('--bin') + 1]) : path.join(ROOT, 'rust/target', process.env.ROFL_PROFILE || 'fast', 'rofl-mesh');
const jobs = Number(args.includes('--jobs') ? args[args.indexOf('--jobs') + 1] : 3);
const only = args.includes('--only') ? new Set(args.slice(args.indexOf('--only') + 1)) : null;
const golden = parse();
const seen = new Set<string>();
const all: World[] = [...worlds(), ...declared()].filter((w) => !seen.has(w.name) && seen.add(w.name) && golden.has(w.name) && (!only || only.has(w.name)));

// the engine's own books ($kernel, $explain) and the raw trees of the scanners, which its lower stage cuts, are not compared
// and a name the golden census cannot spell (a digit in the name or book) is counted there under @other, not compared
const ours = (rel: string): boolean => /^[a-z_]+\[[a-z$]+\]$/.test(rel) && !/\[(\$|ast_)/.test(rel);

function run(w: World): Promise<string> {
  return new Promise((done) => {
    const t0 = Date.now();
    const files = [path.join(ROOT, 'boot.rofl'), ...placed(w).files];
    const p = spawn(BIN, ['-w', '2', '--world', ...(w.budget ? ['--budget', String(w.budget)] : []), ...(w.explain ? ['--explain'] : []), ...(w.ticks ? ['--ticks', String(w.ticks), ...(w.together ? [] : ['--last-evaluated'])] : []), ...(w.retract ?? []).flatMap((f) => ['--retract', f]), ...files], { cwd: ROOT });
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
