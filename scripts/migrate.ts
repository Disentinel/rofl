// npm run migrate -- PLAN.rofl MODEL.files [--write]: the moves a plan of models/engine/migrate.rofl still asks for, and
// with --write the text moved. The model decides (`mg_move`, `mg_gap`, `mg_torn`), this only cuts and pastes: a rule goes
// with the comment above it when every rule under that comment goes.
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';

const [plan, list] = process.argv.slice(2).filter((a) => !a.startsWith('--'));
if (!plan || !list) { console.error('usage: npm run migrate -- PLAN.rofl MODEL.files [--write]'); process.exit(2); }
const write = process.argv.includes('--write');
const bin = `rust/target/${process.env.ROFL_PROFILE ?? 'release'}/rofl`;
const files = fs.readFileSync(list, 'utf8').split('\n').map((f) => f.trim())
  .filter((f) => f && !f.startsWith('--') && !f.endsWith('boot.rofl')).map((f) => path.relative('.', path.join(path.dirname(list), f)));
fs.mkdirSync('.rofl', { recursive: true });
const places = execFileSync('node', ['--experimental-strip-types', 'scanners/rules_at.ts', ...files], { encoding: 'utf8', maxBuffer: 1 << 28 });
fs.writeFileSync('.rofl/rules_at.rofl', places);
const at = new Map([...places.matchAll(/^rule_at\((\w+), "([^"]+)", (\d+), (\d+)\)\.$/gm)].map((m) => [`${m[1]} ${m[2]}`, [+m[3], +m[4]]]));
const ask = (q: string): Record<string, string>[] => execFileSync(bin, ['ask', q, 'models/engine/migrate.rofl', plan, '.rofl/rules_at.rofl', ...files],
  { encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'ignore'] }).split('\n').filter((l) => / = /.test(l) && !l.startsWith(' '))
  .map((l) => Object.fromEntries(l.split(', ').map((x) => x.split(' = ')).map(([k, v]) => [k, v.replace(/^"|"$/g, '')])));

const moves = ask('mg_move(R, From, To)');
for (const m of ask('mg_torn(H, B, F, G)')) console.log(`torn: ${m.H}[${m.B}] is concluded in ${m.F} and in ${m.G}`);
const gaps = new Map<string, Set<string>>();
for (const g of ask('mg_gap(W, R, H, B)')) (gaps.get(g.W) ?? gaps.set(g.W, new Set()).get(g.W)!).add(`${g.H}[${g.B}]`);
for (const [w, hs] of gaps) console.log(`world ${w}: ${hs.size} relations are read and no longer concluded: ${[...hs].sort().join(' ')}`);
const pairs = new Map<string, Map<number, number>>();
for (const m of moves) {
  const key = `${m.From}\t${m.To}`, [a, b] = at.get(`${m.R} ${m.From}`)!;
  (pairs.get(key) ?? pairs.set(key, new Map()).get(key)!).set(a, b);
}
for (const [key, spans] of pairs) {
  const [from, to] = key.split('\t'), lines = fs.readFileSync(from, 'utf8').split('\n'), going = new Set<number>();
  for (const [a, b] of spans) for (let i = a; i <= b; i++) going.add(i);
  const comment = (i: number): boolean => /^\s*--/.test(lines[i - 1] ?? ''), blank = (i: number): boolean => !(lines[i - 1] ?? '').trim();
  for (let i = 1; i <= lines.length; i++) {
    if (!comment(i) || comment(i - 1)) continue;
    let end = i; while (comment(end)) end++;
    let last = end; while (last <= lines.length && !comment(last) && !blank(last)) last++;
    if (last > end && Array.from({ length: last - end }, (_, k) => end + k).every((k) => going.has(k))) for (let k = i; k < end; k++) going.add(k);
  }
  console.log(`${spans.size} rules, ${going.size} lines: ${from} -> ${to}`);
  if (!write) continue;
  const out: string[] = []; let was = 0;
  for (const i of [...going].sort((x, y) => x - y)) { if (was && i > was + 1 && comment(i)) out.push(''); out.push(lines[i - 1]); was = i; }
  fs.writeFileSync(to, `${fs.existsSync(to) ? fs.readFileSync(to, 'utf8').trimEnd() + '\n\n' : ''}${out.join('\n')}\n`);
  fs.writeFileSync(from, lines.filter((_, i) => !going.has(i + 1)).join('\n').replace(/\n{3,}/g, '\n\n'));
}
if (moves.length === 0) console.log('nothing left to move');
