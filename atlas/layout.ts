// The atlas's ground, computed when the page is built: atlas/layout.rofl says which axes pull each region and which cells are each region's
// plate; this file does the geometry it is asked for (the grid, the axes around it, each seed placed by its pulls) and fills each plate with
// its files, nearest the seed first, a district a wedge of it. The result is the same for the same tree: no randomness, every order sorted.
// Regions pinned in atlas/pinned.rofl keep their seeds; `pin` writes the pins of a ground.
import { existsSync, readFileSync } from 'node:fs';
import { Rofl } from '../src/api.ts';

export type Ground = { cols: number; rows: number; regions: string[]; seeds: Record<string, [number, number]>; axes: { a: string; x: number; y: number }[]; land: [number, number, number][]; at: Record<string, [number, number]> };

const ROOT = new URL('..', import.meta.url).pathname;
const BOOT = readFileSync(`${ROOT}boot.rofl`, 'utf8'), MODEL = readFileSync(`${ROOT}atlas/layout.rofl`, 'utf8'), PINS = `${ROOT}atlas/pinned.rofl`;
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

export function ground(facts: string[], pinned = true, loose: string[] = []): Ground {
  const files = facts.flatMap((f) => { const m = /^file\((".*?"), (".*?"), (".*?"),/.exec(f); return m ? [{ p: unq(m[1]), r: unq(m[2]), d: unq(m[3]) }] : []; });
  const pinText = pinned && existsSync(PINS) ? readFileSync(PINS, 'utf8') : '';
  const [pulls, axes, opposite, above, leftOf, pins] = ask(`${facts.filter((f) => f.startsWith('file(')).join('\n')}\n${pinText}`,
    'pull(R, A, N)', 'axis(A, I)', 'axis_opposite(A, B)', 'above(R, S)', 'left_of(R, S)', 'pinned_at(R, X, Y)');
  const by = new Map<string, typeof files>();
  for (const f of files) (by.get(f.r) ?? by.set(f.r, []).get(f.r)!).push(f);
  const regions = [...by.keys()].sort((a, b) => by.get(b)!.length - by.get(a)!.length || a.localeCompare(b)), n = (r: string) => by.get(r)!.length;
  const rows = Math.ceil(Math.sqrt(files.length * 1.6 / 1.39)), cols = Math.ceil(rows * 1.39);
  const [w, h] = [cols, rows * 0.866];
  // the axes around the map in the order of their numbers, each axis said opposite another moved to the slot across from it
  const order = axes.sort((a, b) => Number(a.I) - Number(b.I)).map((a) => a.A);
  for (const o of opposite) {
    const i = order.indexOf(o.A), j = order.indexOf(o.B), k = (i + Math.round(order.length / 2)) % order.length;
    if (i >= 0 && j >= 0 && j !== k) [order[j], order[k]] = [order[k], order[j]];
  }
  const ax = order.map((a, i) => { const t = -Math.PI / 2 + 2 * Math.PI * i / order.length; return { a, dx: Math.cos(t), dy: Math.sin(t) }; });
  const pin = new Map(pins.filter((p) => !loose.includes(unq(p.R))).map((p) => [unq(p.R), [Number(p.X) / 1000 * w, Number(p.Y) / 1000 * h]]));
  // each seed at the mix of its pulls, or at its pin, then pushed off the others by their sizes and drawn back toward its mix; a pinned
  // seed does not move, and the hard words are made to hold at each turn
  const pos = new Map(regions.map((r) => {
    const ps = pulls.filter((p) => unq(p.R) === r), t = ps.reduce((s, p) => s + Number(p.N), 0) || 1;
    const mix = ps.reduce(([x, y], p) => { const a = ax.find((v) => v.a === p.A)!; return [x + a.dx * Number(p.N) / t, y + a.dy * Number(p.N) / t]; }, [0, 0]);
    const [hx, hy] = pin.get(r) ?? [w / 2 + mix[0] * w * 0.4, h / 2 + mix[1] * h * 0.4];
    return [r, { hx, hy, x: hx, y: hy, fixed: pin.has(r) }];
  }));
  const rad = (r: string) => 0.62 * Math.sqrt(n(r) * 1.6);
  const words = [...above.map((c) => ({ a: unq(c.R), b: unq(c.S), k: 'y' as const })), ...leftOf.map((c) => ({ a: unq(c.R), b: unq(c.S), k: 'x' as const }))]
    .filter((c) => pos.has(c.a) && pos.has(c.b));
  const shift = (p: { x: number; y: number; fixed: boolean }, k: 'x' | 'y', d: number) => { if (!p.fixed) p[k] += d; };
  for (let it = 0; it < 300; it++) {
    for (const [i, a] of regions.entries()) for (const b of regions.slice(i + 1)) {
      const pa = pos.get(a)!, pb = pos.get(b)!, dx = pb.x - pa.x, dy = pb.y - pa.y, d = Math.hypot(dx, dy) || 1e-3, want = rad(a) + rad(b);
      if (d < want) { const k = 0.1 * (want - d) / d; shift(pa, 'x', -k * dx); shift(pa, 'y', -k * dy); shift(pb, 'x', k * dx); shift(pb, 'y', k * dy); }
    }
    for (const p of pos.values()) if (!p.fixed) { p.x = Math.min(w - 1, Math.max(1, p.x + 0.05 * (p.hx - p.x))); p.y = Math.min(h - 1, Math.max(1, p.y + 0.05 * (p.hy - p.y))); }
    for (const c of words) {
      const pa = pos.get(c.a)!, pb = pos.get(c.b)!, gap = Math.max(2, (rad(c.a) + rad(c.b)) * 0.6) - (pb[c.k] - pa[c.k]);
      if (gap > 0) { const both = !pa.fixed && !pb.fixed ? 0.5 : 1; shift(pa, c.k, -gap * both); shift(pb, c.k, gap * both); }
    }
  }
  const taken = new Set<string>(), seed = new Map<string, [number, number]>();
  for (const r of regions) {
    const p = pos.get(r)!, y0 = Math.round(p.y / 0.866), x0 = Math.round(p.x - (y0 % 2) * 0.5);
    let best: [number, number] = [x0, y0];
    for (let k = 0; taken.has(best.join()) || best[0] < 0 || best[1] < 0 || best[0] >= cols || best[1] >= rows; k++) best = [x0 + ((k % 7) - 3), y0 + Math.floor(k / 7) - 3];
    taken.add(best.join()); seed.set(r, best);
  }
  const [misplaced] = ask(regions.map((r) => `seed_at(${JSON.stringify(r)}, ${Math.round(centre(...seed.get(r)!)[0] * 100)}, ${Math.round(centre(...seed.get(r)!)[1] * 100)}).`).join('\n'), 'misplaced(R, S, K)');
  // a hard word the pins break: the regions it names are laid out again around the pins of the others, once; refused if it still breaks
  if (misplaced.length) {
    const named = [...new Set(misplaced.flatMap((m) => [unq(m.R), unq(m.S)]))];
    if (pin.size && !loose.length) { console.error(`atlas: ${misplaced.map((m) => `${unq(m.R)} is not ${m.K} ${unq(m.S)}`).join('; ')}: ${named.join(', ')} laid out again`); return ground(facts, pinned, named); }
    throw new Error(`atlas/layout.rofl: ${misplaced.map((m) => `${unq(m.R)} is not ${m.K} ${unq(m.S)}`).join('; ')}`);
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
  const seeds = Object.fromEntries(regions.map((r) => [r, centre(...seed.get(r)!).map((v, i) => Math.round(v / (i ? h : w) * 1000)) as [number, number]]));
  return { cols, rows, regions, seeds, axes: ax.map((a) => ({ a: a.a, x: w / 2 + a.dx * w * 0.47, y: h / 2 + a.dy * h * 0.47 })), land, at };
}

/** The pins of a ground, as atlas/pinned.rofl holds them: each region's seed in thousandths of the map. */
export const pins = (g: Ground) => `-- atlas/pinned.rofl — where each region of the atlas was laid out, written by \`npm run atlas -- --pin\`; atlas/layout.rofl keeps them.\n`
  + Object.entries(g.seeds).sort(([a], [b]) => a.localeCompare(b)).map(([r, [x, y]]) => `pinned_at(${JSON.stringify(r)}, ${x}, ${y}).`).join('\n') + '\n';
