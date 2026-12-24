// A terrain: a grid of heights, rivers, places and routes, read from the terrain_* facts (domains/cs/hci/visual/terrain/terrain.rofl.md), and written as text.
import { unquote, type Backend, type View, type Word } from './draw.ts';

export type Site = { m: string; x: number; y: number; h: number };
export type Terrain = { w: number; d: number; height: Float32Array; rivers: Map<string, [number, number][]>; lakes: [number, number][]; sites: Site[]; summits: Site[];
  legs: { r: string; n: number; a: string; b: string }[] };

export function terrain(v: View): Terrain | undefined {
  const land = v.facts.find((f) => f.rel === 'terrain_land');
  if (!land) return undefined;
  const [w, d] = land.args.map(Number), height = new Float32Array(w * d).fill(-100);
  for (const f of v.facts) if (f.rel === 'terrain_height') { const [x, y, h] = f.args.map(Number); if (x < w && y < d) height[y * w + x] = h; }
  const rivers = new Map<string, [number, number][]>();
  for (const f of v.facts) if (f.rel === 'terrain_river') (rivers.get(f.args[0]) ?? rivers.set(f.args[0], []).get(f.args[0])!).push([Number(f.args[1]), Number(f.args[2])]);
  const site = (rel: Word) => v.facts.filter((f) => f.rel === rel).map((f) => ({ m: f.args[0], x: Number(f.args[1]), y: Number(f.args[2]), h: Number(f.args[3]) }));
  return { w, d, height, rivers, lakes: v.facts.filter((f) => f.rel === 'terrain_lake').map((f) => [Number(f.args[1]), Number(f.args[2])]),
    sites: site('terrain_site'), summits: site('terrain_summit'),
    legs: v.facts.filter((f) => f.rel === 'terrain_leg').map((f) => ({ r: f.args[0], n: Number(f.args[1]), a: f.args[2], b: f.args[3] })).sort((a, b) => a.r.localeCompare(b.r) || a.n - b.n) };
}

const name = (v: View, m: string) => v.marks[m]?.label ?? unquote(m);
export const backends: Backend[] = [{ kind: 'terrain', format: 'text', fence: 'text', write: (v) => {
  const t = terrain(v);
  if (!t) return 'no land: nothing says `land(W, D)`';
  const land = [...t.height].filter((h) => h > 0).length, top = Math.max(...t.height);
  const routes = [...new Set(t.legs.map((l) => l.r))].map((r) => `${name(v, r)}: ${t.legs.filter((l) => l.r === r).map((l, i) => (i ? '' : name(v, l.a) + ' -> ') + name(v, l.b)).join(' -> ')}`);
  return [`${t.w} by ${t.d} cells, ${land} above the sea, the highest ${top} m`,
    ...t.summits.map((s) => `${name(v, s.m)} ${s.h} m at ${s.x} ${s.y}`),
    ...t.sites.map((s) => `${name(v, s.m)} at ${s.x} ${s.y}, ${s.h} m`),
    ...[...t.rivers].map(([s, cells]) => `the river from ${name(v, s)}: ${cells.length} cells`), ...routes].join('\n');
} }];
