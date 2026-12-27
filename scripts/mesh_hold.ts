// Facts given after the fixpoint, checked: every world `npm test` checks (no wall, tick, retract or explain), evaluated
// by mesh whole and again with every base fact whose hash N divides held back and given after its fixpoint
// (`rofl mesh --hold N`, fired by delta). The state printed must be the same; a world mesh cannot yet change by delta
// says so (exit 3, `then: not by delta`) and is counted declined.
// With `--drop`, every base fact whose hash N divides is taken out after the fixpoint instead (`rofl mesh --drop N`),
// against the world evaluated without them (`--drop-fresh N`). With `--churn`, four changes one after another: those
// facts taken out and given back, then so by another hash (`rofl mesh --churn N`), against the world as it began.
//   node --experimental-strip-types scripts/mesh_hold.ts [--bin PATH] [--hold N] [--drop | --churn] [--workers N] [--sealed] [--shard I/N] [--jobs N] [--facts F] [--only W...]
// With `--workers N` nothing changes: the world is evaluated N times on two workers and N on four, against one worker.
// With `--sealed` every world keeps no derivation: what still stands of what a change may take is then found by its rules
// read backwards, not by the derivations kept.
// `--facts F` writes what each world did as facts for models/engine/delta-declines.rofl, which says of each decline
// whether it is right or what it waits for.
import { spawn } from 'node:child_process';
import * as fs from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import { worlds, declared, placed, parse, expectedRefusal, type World } from './goldens.ts';

const ROOT = path.resolve(import.meta.dirname, '..');
const args = process.argv.slice(2);
const opt = (k: string, d: string) => (args.includes(k) ? args[args.indexOf(k) + 1] : d);
const BIN = path.resolve(opt('--bin', path.join(ROOT, 'rust/target', process.env.ROFL_PROFILE || 'fast', 'rofl')));
const N = opt('--hold', '3');
const jobs = Number(opt('--jobs', '3'));
const drop = args.includes('--drop');
const churn = args.includes('--churn');
const again = Number(opt('--workers', '0'));
const seal = path.join(os.tmpdir(), `mesh-hold-${process.pid}.rofl`);
const sealed = args.includes('--sealed') ? [seal] : [];
if (sealed.length) fs.writeFileSync(seal, 'sealed(provenance).\n');
const only = args.includes('--only') ? new Set(args.slice(args.indexOf('--only') + 1)) : null;
const golden = parse();
const seen = new Set<string>();
const [part, parts] = opt('--shard', '1/1').split('/').map(Number);
const all: World[] = [...worlds(), ...declared()].filter((w) => !seen.has(w.name) && seen.add(w.name) && golden.has(w.name) && (!only || only.has(w.name))).filter((_, i) => i % parts === part - 1);

function run(a: string[]): Promise<[number, string, string]> {
  return new Promise((done) => {
    const p = spawn(BIN, a, { cwd: ROOT });
    let out = '', err = '';
    p.stdout.setEncoding('utf8');
    p.stdout.on('data', (d) => (out += d));
    p.stderr.on('data', (d) => (err += d));
    const t = setTimeout(() => p.kill('SIGKILL'), 20_000);
    p.on('close', (c) => { clearTimeout(t); done([c ?? -1, out, err]); });
  });
}

const counts: Record<string, number> = {};
const reasons: Record<string, number> = {};
// the worlds where facts a delta cannot take were left in the world, by what bars them
const leftBy: Record<string, number> = {};
const mode = again ? 'workers' : drop ? 'drop' : churn ? 'churn' : 'hold';
const facts: string[] = [];
let bad = 0;
async function one(w: World) {
  if (w.budget || w.space || w.ticks || w.explain || w.retract?.length || w.strata) { counts.skipped = (counts.skipped || 0) + 1; return; }
  const files = [path.join(ROOT, 'boot.rofl'), ...placed(w).files.filter((f) => !expectedRefusal(f)), ...sealed];
  const [c0, o0, e0] = await run(['mesh', '-w', again ? '1' : '2', '--world', '--state', ...(drop ? ['--drop-fresh', N] : []), ...files]);
  if (c0 !== 0) { if (process.env.DBG) console.log(w.name, c0, e0.slice(-300)); counts.refused = (counts.refused || 0) + 1; return; }
  let [c1, o1, e1] = [c0, o0, e0];
  for (let k = 0; k < 2 * again && c1 === 0 && o1 === o0; k++) [c1, o1, e1] = await run(['mesh', '-w', k % 2 ? '4' : '2', '--world', '--state', ...files]);
  if (!again) [c1, o1, e1] = await run(['mesh', '-w', '2', '--world', '--state', drop ? '--drop' : churn ? '--churn' : '--hold', N, ...files]);
  let v: string;
  if (c1 !== 0 && /then: not by delta/.test(e1)) {
    v = 'declined';
    const why = (e1.match(/then: not by delta: ([^\n]*)/)?.[1] ?? '').replace(/\(.*$/, '').trim();
    reasons[why] = (reasons[why] || 0) + 1;
    facts.push(`declined_by(${mode}, "${w.name}", "${why}").`);
  }
  else if (c1 === 0 && o0 === o1) {
    v = 'same';
    const left = [...e1.matchAll(/then: (\d+) facts left as they are, not by delta: ([^\n]*)/g)];
    if (left.length) counts['same, some left'] = (counts['same, some left'] || 0) + 1;
    for (const m of left) leftBy[m[2]] = (leftBy[m[2]] || 0) + 1;
    for (const m of left) facts.push(`left_by(${mode}, "${w.name}", "${m[2]}", ${m[1]}).`);
  }
  else {
    v = 'DIFFERENT';
    bad++;
    const a = new Set(o0.split('\n')), b = new Set(o1.split('\n'));
    console.log(`${w.name}: exit ${c1}, missing ${JSON.stringify([...a].filter((x) => !b.has(x)).slice(0, 3))}, extra ${JSON.stringify([...b].filter((x) => !a.has(x)).slice(0, 3))}`);
  }
  counts[v] = (counts[v] || 0) + 1;
  facts.push(`swept(${mode}, "${w.name}", ${v === 'DIFFERENT' ? 'different' : v}).`);
}
let i = 0;
await Promise.all(Array.from({ length: jobs }, async () => { while (i < all.length) await one(all[i++]); }));
if (Object.keys(reasons).length) console.error('declined because:', JSON.stringify(reasons));
if (Object.keys(leftBy).length) console.error('facts left as they are because:', JSON.stringify(leftBy));
console.log(JSON.stringify(counts));
if (args.includes('--facts')) fs.writeFileSync(opt('--facts', ''), facts.sort().join('\n') + '\n');
fs.rmSync(seal, { force: true });
process.exit(bad ? 1 : 0);
