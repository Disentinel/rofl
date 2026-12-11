// What an edit of one file costs a kept world against that file's share of a fresh evaluation (w_edit_cost_left).
//   node --experimental-strip-types scripts/edit_cost.ts ROOT SET OUT [--q QUESTION] [--only add_small,add_large,remove]
// ROOT a checkout of vscode; SET `N` (the first N files of the bench's subset S, scripts/vscode_corpus.ts) or a
// directory under ROOT (all its files). Each file is scanned alone into OUT/f/ (oxc and the host's path facts), so a
// file is its own facts file. The world of SET is asked once and kept; then, each from that kept world: a file of
// about 400 facts added, one of about 11 000 added, one of about 8 000 of SET taken out. Each is asked again of a
// fresh cache too: the answer must be the same, and the fresh run's time times the file's share of the facts is
// what the edit would cost in proportion. Rust engine, ROFL_PROFILE's build (release). Prints a table; OUT/edit.json.
import * as fs from 'node:fs';
import * as path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { hostFacts } from '../domains/cs/software/code/lang/js/scanner/host_facts.ts';

const TREE = new URL('..', import.meta.url).pathname;
const ROFL = path.join(TREE, `rust/target/${process.env.ROFL_PROFILE ?? 'release'}/rofl`);
const OXC = path.join(TREE, 'domains/cs/software/code/lang/js/scanner/oxc_scan/target/release/oxc_scan');
const CODE = /\.(js|ts|tsx|mjs|cjs|jsx|mts|cts)$/;
const SKIP = new Set(['node_modules', '.git', 'dist', 'build', 'out', 'test', 'tests', 'fixtures', 'typings', 'examples']);
const NOT_SOURCE = /\.(test|spec|stories|bench)\.[a-z]+$|\.d\.[mc]?ts$|\.min\.js$/;
const SUBSET = ['src/vs/base', 'src/vs/platform', 'src/vs/code', 'src/vs/server', 'extensions'];

const argv = process.argv.slice(2);
const opt = (k: string) => { const i = argv.indexOf(k); return i < 0 ? undefined : argv.splice(i, 2)[1]; };
const Q = opt('--q') ?? 'calls[code](A, B)';
const only = opt('--only')?.split(',');
const [root, set, out] = argv;

function walk(dir: string, acc: string[]): string[] {
  if (!fs.existsSync(path.join(root, dir))) return acc;
  for (const e of fs.readdirSync(path.join(root, dir), { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
    const rel = `${dir}/${e.name}`;
    if (e.isDirectory()) { if (!SKIP.has(e.name)) walk(rel, acc); } else if (CODE.test(e.name) && !NOT_SOURCE.test(e.name)) acc.push(rel);
  }
  return acc;
}
const all = /^\d+$/.test(set) ? SUBSET.flatMap((d) => walk(d, [])) : walk(set, []);
const n = /^\d+$/.test(set) ? Number(set) : all.length;
// the files beside SET a file to add is picked from: the next ones of the subset, or src/vs/base's
const spare = /^\d+$/.test(set) ? all.slice(n, n + 600) : walk('src/vs/base', []).slice(0, 600);

fs.mkdirSync(path.join(out, 'f'), { recursive: true });
const factsFile = (rel: string) => {
  const f = path.join(out, 'f', rel.replace(/[/.]/g, '_') + '.rofl');
  if (!fs.existsSync(f)) {
    let raw = '';
    try { raw = execFileSync(OXC, ['--no-start', root, rel], { encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'ignore'] }); }
    catch (e) { raw = (e as { stdout?: string }).stdout ?? ''; }
    const body = raw.split('\n').filter((l) => l && !l.startsWith('-- reads:')).join('\n');
    fs.writeFileSync(f, body + '\n' + hostFacts([rel]).join('\n') + '\n');
  }
  return f;
};
const count = (f: string) => fs.readFileSync(f, 'utf8').split('\n').filter((l) => l.endsWith('.')).length;
const base = all.slice(0, n).map(factsFile);
const near = (files: string[], k: number) => files.map((f) => [f, count(f)] as const).sort((a, b) => Math.abs(a[1] - k) - Math.abs(b[1] - k))[0];
const spareF = spare.map(factsFile);
fs.writeFileSync(path.join(out, 'base.lst'), base.join('\n') + '\n');
const total = base.reduce((s, f) => s + count(f), 0);

function ask(files: string[], cache: string) {
  fs.mkdirSync(cache, { recursive: true });
  const t = performance.now();
  const r = spawnSync('python3', ['-c', `
import sys, subprocess, resource
p = subprocess.run(sys.argv[1:], capture_output=True)
sys.stdout.buffer.write(p.stdout); sys.stderr.buffer.write(p.stderr)
print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss, p.returncode, file=sys.stderr)
`, ROFL, 'ask', Q, '@js', ...files], { cwd: TREE, env: { ...process.env, XDG_CACHE_HOME: cache }, encoding: 'utf8', maxBuffer: 1 << 30 });
  const s = (performance.now() - t) / 1000;
  const lines = r.stderr.trim().split('\n');
  const [kb, code] = lines.pop()!.split(' ').map(Number);
  const md5 = createHash('md5').update(r.stdout.split('\n').sort().join('\n')).digest('hex').slice(0, 8);
  return { s: +s.toFixed(2), mb: Math.round(kb / 1024), code, md5, said: lines.filter((l) => /kept world|by delta|anew|live|took/.test(l)).join(' | ') };
}

const keptAt = path.join(out, 'kept-base');
fs.rmSync(keptAt, { recursive: true, force: true });
const first = ask(base, keptAt);
console.log(`${set}: ${base.length} files, ${total} base facts, fresh ${first.s} s ${first.mb} MB [${first.code}] ${first.md5}`);
const cases: [string, string[], string, number][] = [];
const [small, smallN] = near(spareF, 400), [large, largeN] = near(spareF, 11000), [gone, goneN] = near(base, 8000);
fs.writeFileSync(path.join(out, 'picked.lst'), [small, large, gone].join('\n') + '\n');
cases.push(['add_small', [...base, small], small, smallN], ['add_large', [...base, large], large, largeN], ['remove', base.filter((f) => f !== gone), gone, goneN]);
const rows = [];
for (const [name, files, file, k] of cases) {
  if (only && !only.includes(name)) continue;
  const at = path.join(out, `kept-${name}`), fresh = path.join(out, `fresh-${name}`);
  for (const d of [at, fresh]) fs.rmSync(d, { recursive: true, force: true });
  fs.cpSync(keptAt, at, { recursive: true });
  const d = ask(files, at), f = ask(files, fresh);
  for (const x of [at, fresh]) fs.rmSync(x, { recursive: true, force: true });
  const share = +(f.s * k / total).toFixed(2);
  const row = { name, file: path.basename(file), facts: k, delta_s: d.s, delta_mb: d.mb, fresh_s: f.s, fresh_mb: f.mb, share_s: share, x_share: +(d.s / share).toFixed(1), same: d.md5 === f.md5 && d.code === f.code, said: d.said };
  rows.push(row);
  console.log(JSON.stringify(row));
}
// an edit in place, three in a row: a file of SET gains the small file's facts, loses them, gains them again
if (!only || only.includes('edit')) {
  const at = path.join(out, 'kept-edit');
  fs.rmSync(at, { recursive: true, force: true });
  fs.cpSync(keptAt, at, { recursive: true });
  const target = base[base.length >> 1], was = fs.readFileSync(target, 'utf8'), more = was + fs.readFileSync(small, 'utf8');
  try {
    for (const [i, text] of [more, was, more].entries()) {
      fs.writeFileSync(target, text);
      const fresh = path.join(out, 'fresh-edit');
      fs.rmSync(fresh, { recursive: true, force: true });
      const d = ask(base, at);
      // (a live world the edit left is no child of the run: its peak is read where it runs)
      const pid = spawnSync('pgrep', ['-f', `mesh --live --socket ${at}`], { encoding: 'utf8' }).stdout.trim().split('\n')[0];
      const hwm = pid ? Number(/VmHWM:\s+(\d+)/.exec(fs.readFileSync(`/proc/${pid}/status`, 'utf8'))?.[1] ?? 0) : 0;
      const f = ask(base, fresh);
      fs.rmSync(fresh, { recursive: true, force: true });
      const share = +(f.s * smallN / total).toFixed(2);
      const row = { name: `edit_${i + 1}`, file: path.basename(target), facts: smallN, delta_s: d.s, delta_mb: d.mb, live_mb: Math.round(hwm / 1024), fresh_s: f.s, fresh_mb: f.mb, share_s: share, x_share: +(d.s / share).toFixed(1), same: d.md5 === f.md5 && d.code === f.code, said: d.said };
      rows.push(row);
      console.log(JSON.stringify(row));
    }
  } finally {
    fs.writeFileSync(target, was);
    spawnSync('pkill', ['-f', `mesh --live --socket ${at}`]);
  }
}
// a walk an agent makes: a file edited (the world left live), then a file added, a large one added, one taken out
if (!only || only.includes('walk')) {
  const at = path.join(out, 'kept-walk');
  fs.rmSync(at, { recursive: true, force: true });
  fs.cpSync(keptAt, at, { recursive: true });
  const target = base[base.length >> 1], was = fs.readFileSync(target, 'utf8');
  const steps: [string, string[], number][] = [
    ['walk_edit', base, smallN], ['walk_add_small', [...base, small], smallN], ['walk_add_large', [...base, small, large], largeN],
    ['walk_remove', [...base, small, large].filter((f) => f !== gone), goneN],
  ];
  try {
    // (the edit gives the facts of another file of about 400, so that the small file added after it adds its own)
    const [other] = near(spareF.filter((f) => f !== small && f !== large), 400);
    fs.writeFileSync(target, was + fs.readFileSync(other, 'utf8'));
    for (const [name, files, k] of steps) {
      const fresh = path.join(out, 'fresh-walk');
      fs.rmSync(fresh, { recursive: true, force: true });
      const d = ask(files, at);
      const pid = spawnSync('pgrep', ['-f', `mesh --live --socket ${at}`], { encoding: 'utf8' }).stdout.trim().split('\n')[0];
      const hwm = pid ? Number(/VmHWM:\s+(\d+)/.exec(fs.readFileSync(`/proc/${pid}/status`, 'utf8'))?.[1] ?? 0) : 0;
      const f = ask(files, fresh);
      fs.rmSync(fresh, { recursive: true, force: true });
      const share = +(f.s * k / total).toFixed(2);
      const row = { name, facts: k, delta_s: d.s, delta_mb: d.mb, live_mb: Math.round(hwm / 1024), fresh_s: f.s, fresh_mb: f.mb, share_s: share, x_share: +(d.s / share).toFixed(1), same: d.md5 === f.md5 && d.code === f.code, said: d.said };
      rows.push(row);
      console.log(JSON.stringify(row));
    }
  } finally {
    fs.writeFileSync(target, was);
    spawnSync('pkill', ['-f', `mesh --live --socket ${at}`]);
  }
}
fs.writeFileSync(path.join(out, 'edit.json'), JSON.stringify({ set, files: base.length, total, first, rows }, null, 1));
