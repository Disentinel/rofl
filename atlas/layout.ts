// The atlas's ground, computed when the page is built: atlas/layout.rofl says which axes pull each region and which cells are each region's
// plate; this file does the geometry it is asked for (the grid, the axes around it, each seed placed by its pulls) and fills each plate with
// its files, nearest the seed first, a district a wedge of it. The result is the same for the same tree: no randomness, every order sorted.
import { readFileSync } from 'node:fs';
import { Rofl } from '../src/api.ts';

export type Ground = { cols: number; rows: number; regions: string[]; axes: { a: string; x: number; y: number }[]; land: [number, number, number][]; at: Record<string, [number, number]> };

const ROOT = new URL('..', import.meta.url).pathname;
const BOOT = readFileSync(`${ROOT}boot.rofl`, 'utf8'), MODEL = readFileSync(`${ROOT}atlas/layout.rofl`, 'utf8');
const unq = (v: string) => v.startsWith('"') ? JSON.parse(v) as string : v;

function ask(facts: string, ...qs: string[]): Record<string, string>[][] {
  const r = new Rofl();
  r.load(BOOT);
  const l = r.load(`${MODEL}\n${facts}`, { defer: true });
  if (!l.ok) throw new Error(`atlas/layout.rofl: ${l.diagnostics.join('; ')}`);
  if (r.evaluate(1e9).partial) throw new Error('atlas/layout.rofl: the evaluation stopped before its end');
  return qs.map((q) => r.query(q, { budget: 1e9 }).rows.map((x) => x.bindings));
}

/** odd rows shifted half a cell right; a cell's neighbours on the grid */
const near = (x: number, y: number) => [[1, 0], [-1, 0], ...(y % 2 ? [[0, -1], [1, -1], [0, 1], [1, 1]] : [[-1, -1], [0, -1], [-1, 1], [0, 1]])].map(([dx, dy]) => [x + dx, y + dy]);
const centre = (x: number, y: number) => [x + (y % 2) * 0.5, y * 0.866];

export function ground(facts: string[]): Ground {
  const files = facts.flatMap((f) => { const m = /^file\((".*?"), (".*?"), (".*?"),/.exec(f); return m ? [{ p: unq(m[1]), r: unq(m[2]), d: unq(m[3]) }] : []; });
  const [pulls, axes] = ask(facts.filter((f) => f.startsWith('file(')).join('\n'), 'pull(R, A, N)', 'axis(A, I)');
  const by = new Map<string, typeof files>();
  for (const f of files) (by.get(f.r) ?? by.set(f.r, []).get(f.r)!).push(f);
  const regions = [...by.keys()].sort((a, b) => by.get(b)!.length - by.get(a)!.length || a.localeCompare(b)), n = (r: string) => by.get(r)!.length;
  const rows = Math.ceil(Math.sqrt(files.length * 1.6 / 1.39)), cols = Math.ceil(rows * 1.39);
  const [w, h] = [cols, rows * 0.866];
  const ax = axes.sort((a, b) => Number(a.I) - Number(b.I)).map((a, i, all) => { const t = -Math.PI / 2 + 2 * Math.PI * i / all.length; return { a: a.A, dx: Math.cos(t), dy: Math.sin(t) }; });
  // each seed at the mix of its pulls, then pushed off the others by their sizes and drawn back toward its mix
  const pos = new Map(regions.map((r) => {
    const ps = pulls.filter((p) => unq(p.R) === r), t = ps.reduce((s, p) => s + Number(p.N), 0) || 1;
    const mix = ps.reduce(([x, y], p) => { const a = ax.find((v) => v.a === p.A)!; return [x + a.dx * Number(p.N) / t, y + a.dy * Number(p.N) / t]; }, [0, 0]);
    return [r, { hx: w / 2 + mix[0] * w * 0.4, hy: h / 2 + mix[1] * h * 0.4, x: 0, y: 0 }];
  }));
  for (const p of pos.values()) { p.x = p.hx; p.y = p.hy; }
  const rad = (r: string) => 0.62 * Math.sqrt(n(r) * 1.6);
  for (let it = 0; it < 300; it++) {
    for (const [i, a] of regions.entries()) for (const b of regions.slice(i + 1)) {
      const pa = pos.get(a)!, pb = pos.get(b)!, dx = pb.x - pa.x, dy = pb.y - pa.y, d = Math.hypot(dx, dy) || 1e-3, want = rad(a) + rad(b);
      if (d < want) { const k = 0.1 * (want - d) / d; pa.x -= k * dx; pa.y -= k * dy; pb.x += k * dx; pb.y += k * dy; }
    }
    for (const p of pos.values()) { p.x = Math.min(w - 1, Math.max(1, p.x + 0.05 * (p.hx - p.x))); p.y = Math.min(h - 1, Math.max(1, p.y + 0.05 * (p.hy - p.y))); }
  }
  const taken = new Set<string>(), seed = new Map<string, [number, number]>();
  for (const r of regions) {
    const p = pos.get(r)!, y0 = Math.round(p.y / 0.866), x0 = Math.round(p.x - (y0 % 2) * 0.5);
    let best: [number, number] = [x0, y0];
    for (let k = 0; taken.has(best.join()) || best[0] < 0 || best[1] < 0 || best[0] >= cols || best[1] >= rows; k++) best = [x0 + ((k % 7) - 3), y0 + Math.floor(k / 7) - 3];
    taken.add(best.join()); seed.set(r, best);
  }
  const grid: string[] = [];
  for (let y = 0; y < rows; y++) for (let x = 0; x < cols; x++) for (const [a, b] of near(x, y)) if (a >= 0 && b >= 0 && a < cols && b < rows) grid.push(`adj(c${x}_${y}, c${a}_${b}).`);
  const weight = new Map(regions.map((r) => [r, n(r)])), reach = new Map(regions.map((r) => [r, Math.ceil(Math.sqrt(n(r) * 1.6 / 3) * 1.5) + 1]));
  let owned: Record<string, string>[] = [];
  for (let round = 0; round < 16; round++) {
    const seeds = regions.map((r, i) => `seed(${JSON.stringify(r)}, c${seed.get(r)!.join('_')}, ${weight.get(r)}, ${i}, ${reach.get(r)}).`);
    [owned] = ask(`${grid.join('\n')}\n${seeds.join('\n')}`, 'owned(C, R, D)');
    const room = new Map<string, number>();
    for (const o of owned) room.set(unq(o.R), (room.get(unq(o.R)) ?? 0) + 1);
    const short = regions.filter((r) => (room.get(r) ?? 0) < n(r));
    if (!short.length) break;
    if (round === 15) throw new Error(`atlas/layout.ts: a plate stays smaller than its files: ${short.join(', ')}`);
    for (const r of short) { const k = Math.max(1.3, n(r) / Math.max(1, room.get(r) ?? 0)); weight.set(r, Math.ceil(weight.get(r)! * k * k)); reach.set(r, Math.ceil(reach.get(r)! * 1.3) + 1); }
  }
  // each plate filled from its seed outward; the files nearest the seed, taken by angle, so that each district is a wedge
  const land: [number, number, number][] = [], at: Record<string, [number, number]> = {};
  for (const [i, r] of regions.entries()) {
    const [sx, sy] = centre(...seed.get(r)!);
    const mine = owned.filter((o) => unq(o.R) === r).map((o) => { const [x, y] = o.C.slice(1).split('_').map(Number); return { x, y, d: Number(o.D) }; })
      .sort((a, b) => a.d - b.d || a.y - b.y || a.x - b.x);
    const angle = (c: { x: number; y: number }) => { const [cx, cy] = centre(c.x, c.y); return Math.atan2(cy - sy, cx - sx); };
    const core = mine.slice(0, n(r)).sort((a, b) => angle(a) - angle(b) || a.d - b.d);
    const fs = by.get(r)!.sort((a, b) => a.d.localeCompare(b.d) || a.p.localeCompare(b.p));
    fs.forEach((f, k) => { if (core[k]) at[f.p] = [core[k].x, core[k].y]; });
    for (const c of mine) land.push([c.x, c.y, i]);
  }
  return { cols, rows, regions, axes: ax.map((a) => ({ a: a.a, x: w / 2 + a.dx * w * 0.47, y: h / 2 + a.dy * h * 0.47 })), land, at };
}
