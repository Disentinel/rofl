// `npm run scale -- DIR [--ask L] [--points 100,200,450,all] [--limit 2m] [FILE...]`: how a question's cost grows with
// the size of the code it is asked of, as one curve. The JS/TS files of DIR are taken in path order, the first N of
// each point (with every package.json and tsconfig of DIR, so imports between packages resolve as in the whole),
// scanned (`npm run scan`) and asked `rofl ask L @js FILE... SLICE --budget LIMIT` afresh. Each point prints its files,
// facts, seconds, the most it was resident and the exponent k of its seconds against the point before (seconds grow
// as files^k: about 1 linear, 2 quadratic), so a curve that bends is seen on its first points. A point that meets
// the limit ends the curve. Each point says what came in since the one before (its tests and its directories): the
// files, not their count, decide the cost. Each run is also a line of ~/.cache/rofl/runs/runs.jsonl (the engine writes it).
import * as fs from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';

const ROOT = new URL('..', import.meta.url).pathname;
const argv = process.argv.slice(2);
const opt = (k: string, d: string) => { const i = argv.indexOf(k); if (i < 0) return d; const v = argv[i + 1]; argv.splice(i, 2); return v; };
const ask = opt('--ask', 'caller_file(Fi)');
const points = opt('--points', '100,200,450,all').split(',');
const limit = opt('--limit', '2m');
const [dir, ...extra] = argv;
if (!dir || !fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory()) {
  console.error('usage: npm run scale -- DIR [--ask L] [--points 100,200,450,all] [--limit 2m] [FILE...]');
  process.exit(64);
}
const rofl = path.join(ROOT, `rust/target/${process.env.ROFL_PROFILE ?? 'release'}/rofl`);

const code: string[] = [], manifests: string[] = [];
const walk = (d: string) => {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    if (e.name === 'node_modules' || e.name.startsWith('.')) continue;
    const p = path.join(d, e.name);
    if (e.isDirectory()) walk(p);
    else if (/\.(m|c)?[jt]sx?$/.test(e.name) && !e.name.endsWith('.d.ts')) code.push(p);
    else if (e.name === 'package.json' || /^tsconfig.*\.json$/.test(e.name)) manifests.push(p);
  }
};
walk(dir);
code.sort();

const work = fs.mkdtempSync(path.join(os.tmpdir(), 'rofl-scale-'));
type Point = { files: number; facts: number; seconds: number; peakMb: number; stopped: boolean };
const done: Point[] = [];

const run = (args: string[]) => new Promise<{ code: number; stderr: string; peakKb: number }>((resolve) => {
  const child = spawn(rofl, args, { env: { ...process.env, ROFL_CACHE_GB: '0' }, stdio: ['ignore', 'ignore', 'pipe'] });
  let stderr = '', peakKb = 0;
  child.stderr.on('data', (b) => { stderr += b; });
  const look = setInterval(() => {
    try { peakKb = Math.max(peakKb, Number(/^VmHWM:\s+(\d+)/m.exec(fs.readFileSync(`/proc/${child.pid}/status`, 'utf8'))?.[1] ?? 0)); } catch { /* ended */ }
  }, 100);
  child.on('close', (code) => { clearInterval(look); resolve({ code: code ?? 70, stderr, peakKb }); });
});

console.log(`${code.length} JS/TS files in ${dir}; asked ${ask}, ${limit} a point at most`);
console.log('files   facts       seconds  peak MB  k (seconds ~ files^k)');
for (const p of points) {
  const n = p === 'all' ? code.length : Math.min(Number(p), code.length);
  if (done.some((d) => d.files === n)) continue;
  const slice = path.join(work, String(n));
  for (const f of [...code.slice(0, n), ...manifests]) {
    const to = path.join(slice, path.relative(dir, f));
    fs.mkdirSync(path.dirname(to), { recursive: true });
    fs.copyFileSync(f, to);
  }
  const facts = path.join(work, `${n}.rofl`);
  const scan = spawnSync(process.execPath, ['--experimental-strip-types', path.join(ROOT, 'domains/cs/software/code/js/scanner/cli.ts'), slice, '--out', facts], { encoding: 'utf8' });
  if (scan.status !== 0) { console.error(scan.stderr); process.exit(1); }
  const lines = fs.readFileSync(facts, 'utf8').split('\n').length;
  const t0 = performance.now();
  const r = await run(['ask', ask, '@js', ...extra, facts, '--budget', limit]);
  const seconds = (performance.now() - t0) / 1000;
  const stopped = /the clock|stopped at/.test(r.stderr) || r.code === 3 || r.code === 5;
  if (r.code !== 0 && !stopped) { console.error(r.stderr.split('\n').slice(-6).join('\n')); process.exit(1); }
  const before = done.at(-1);
  const k = before ? Math.log(seconds / before.seconds) / Math.log(n / before.files) : NaN;
  done.push({ files: n, facts: lines, seconds, peakMb: r.peakKb >> 10, stopped });
  console.log(`${String(n).padEnd(8)}${String(lines).padEnd(12)}${seconds.toFixed(1).padStart(7)}  ${String(r.peakKb >> 10).padStart(7)}  ${Number.isNaN(k) ? '' : k.toFixed(2)}${stopped ? '  stopped at the limit' : ''}`);
  const came = code.slice(before?.files ?? 0, n).map((f) => path.relative(dir, f));
  const by = new Map<string, number>();
  for (const f of came) { const d = path.dirname(f).split('/').slice(0, 3).join('/'); by.set(d, (by.get(d) ?? 0) + 1); }
  const tests = came.filter((f) => /(^|\/)(tests?|__tests__)\/|\.(test|spec)\.[cm]?[jt]sx?$/.test(f)).length;
  console.log(`        came in: ${came.length} files, ${tests} of them tests; ${[...by].sort((a, b) => b[1] - a[1]).slice(0, 5).map(([d, c]) => `${d} ${c}`).join(', ')}`);
  for (const g of r.stderr.split('\n').filter((l) => l.startsWith('growing:'))) console.log(`        ${g.slice(0, 240)}`);
  fs.rmSync(slice, { recursive: true, force: true });
  if (stopped) break;
}
fs.rmSync(work, { recursive: true, force: true });
