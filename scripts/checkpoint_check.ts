/** A RUN TAKEN UP FROM A LAYER ANSWERS AS ONE RUN WHOLE (rust/rofl/src/mesh/checkpoint.rs). Over every world of
 *  `npm test` that the checkpoint may take (no ticks, walls, change or world below): the world evaluated whole, then
 *  for a layer k the same run stopped once layer k is written (MESH_CHECKPOINT_AT, MESH_CHECKPOINT_STOP, oracles
 *  of this check) and run again with the same file, which takes it up at k; the state printed must be byte for byte
 *  the whole one's. `-- [--world W]... [-w N] [--every]` (`--every`: each layer written, not the middle one); the worlds go over a pool of ROFL_JOBS processes. */
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { worlds, placed, PROFILE, type World } from './goldens.ts';

const ROOT = path.resolve(import.meta.dirname, '..');
const RUST = path.join(ROOT, 'rust/target', PROFILE, 'rofl');
const BOOT = path.join(ROOT, 'boot.rofl');
const argv = process.argv.slice(2);
const only = argv.flatMap((a, i) => (a === '--world' ? [argv[i + 1]] : []));
const W = argv.includes('-w') ? argv[argv.indexOf('-w') + 1] : '2';
const JOBS = Number(process.env.ROFL_JOBS) || Math.max(1, os.cpus().length - 2);
const CAP = 60_000;

interface Run { code: number | null; out: string; err: string }
function run(args: string[], env: Record<string, string> = {}): Promise<Run> {
  return new Promise((done) => {
    const p = spawn(RUST, ['mesh', '-w', W, '--world', '--state', ...args], { env: { ...process.env, ...env } });
    let out = '';
    let err = '';
    p.stdout.setEncoding('utf8');   // a letter of two bytes may come in two pieces
    p.stdout.on('data', (d) => (out += d));
    p.stderr.on('data', (d) => (err += d));
    const t = setTimeout(() => p.kill('SIGKILL'), CAP);
    p.on('close', (code) => { clearTimeout(t); done({ code, out, err }); });
  });
}

const takes = (w: World): boolean => !w.ticks && !w.budget && !w.space && !w.cap && !w.explain && !w.strata && !w.retract?.length && !w.together && w.oneEngine !== 'ts';

async function check(w: World, dir: string): Promise<{ world: string; verdict: string }> {
  const files = placed(w).files;
  const f = path.join(dir, 'state');
  const whole = await run([BOOT, ...files]);
  if (whole.code !== 0) return { world: w.name, verdict: `skipped: whole run exits ${whole.code}` };
  const first = await run(['--checkpoint', f, BOOT, ...files]);
  const none = first.err.match(/checkpoint: none written: (.*)/);
  if (none) return { world: w.name, verdict: `skipped: ${none[1]}` };
  if (first.out !== whole.out) return { world: w.name, verdict: 'RED: a run that writes its layers answers otherwise' };
  const written = [...first.err.matchAll(/checkpoint: layer (\d+) of \d+ written/g)].map((m) => Number(m[1]));
  if (written.length === 0) return { world: w.name, verdict: 'none written (a layer holds what a state does not keep)' };
  const ks = argv.includes('--every') ? written : [written[Math.floor(written.length / 2)]];
  for (const k of ks) {
    for (const x of fs.readdirSync(dir)) fs.rmSync(path.join(dir, x));
    const stop = await run(['--checkpoint', f, BOOT, ...files], { MESH_CHECKPOINT_AT: String(k), MESH_CHECKPOINT_STOP: '1' });
    if (stop.code !== 0 || !/stopped as MESH_CHECKPOINT_STOP/.test(stop.err)) return { world: w.name, verdict: `RED: the run to stop at ${k} exits ${stop.code}: ${stop.err.slice(-300)}` };
    const up = await run(['--checkpoint', f, BOOT, ...files]);
    if (!up.err.includes(`checkpoint: taken up at layer ${k} `)) return { world: w.name, verdict: `RED: not taken up at ${k}: ${up.err.slice(-300)}` };
    if (up.code !== 0 || up.out !== whole.out) return { world: w.name, verdict: `RED: taken up at ${k} it answers otherwise (exit ${up.code})` };
  }
  return { world: w.name, verdict: `ok at ${ks.join(', ')} of ${written.length} written` };
}

const all = worlds().filter((w) => (only.length ? only.includes(w.name) : takes(w)));
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'ckpt-'));
const results: { world: string; verdict: string }[] = [];
let next = 0;
await Promise.all(Array.from({ length: JOBS }, async (_, j) => {
  const dir = path.join(tmp, String(j));
  fs.mkdirSync(dir);
  while (next < all.length) {
    const w = all[next++];
    results.push(await check(w, dir));
  }
}));
fs.rmSync(tmp, { recursive: true, force: true });
results.sort((a, b) => a.world.localeCompare(b.world));
const count = (p: RegExp) => results.filter((r) => p.test(r.verdict)).length;
for (const r of results.filter((r) => !/^ok/.test(r.verdict))) console.log(`${r.world}: ${r.verdict}`);
console.log(`${all.length} worlds: ${count(/^ok/)} taken up as whole, ${count(/^RED/)} red, ${count(/^none/)} with no layer written, ${count(/^skipped/)} skipped`);
process.exit(count(/^RED/) ? 1 : 0);
