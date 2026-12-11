// A scene: nodes on layers in three dimensions, read from scene_layer and scene_node (domains/cs/hci/visual/scene/scene.rofl.md), and written as text, a layer a paragraph.
import { unquote, type Backend, type View } from './draw.ts';

export type Layer = { l: string; z: number; side: boolean };
export type Placed = { m: string; l: string; rank: number; slot: number };
/** `slot`: the place across the flow among the nodes of its layer and rank, by name. */
export type Scene = { layers: Layer[]; nodes: Placed[]; links: [string, string][] };

export function scene(v: View): Scene {
  const layers = v.facts.filter((f) => f.rel === 'scene_layer').map((f) => ({ l: f.args[0], z: Number(f.args[1]), side: f.args[2] === 'side' }))
    .sort((a, b) => a.z - b.z || a.l.localeCompare(b.l));
  const nodes = v.facts.filter((f) => f.rel === 'scene_node').map((f) => ({ m: f.args[0], l: f.args[1], rank: Number(f.args[2]), slot: 0 }))
    .sort((a, b) => a.l.localeCompare(b.l) || a.rank - b.rank || a.m.localeCompare(b.m));
  for (let i = 1; i < nodes.length; i++) if (nodes[i].l === nodes[i - 1].l && nodes[i].rank === nodes[i - 1].rank) nodes[i].slot = nodes[i - 1].slot + 1;
  const links = v.facts.filter((f) => f.rel === 'link').map((f) => [f.args[0], f.args[1]] as [string, string]);
  return { layers, nodes, links };
}

const name = (v: View, m: string) => v.marks[m]?.label ?? unquote(m);
export const backends: Backend[] = [{ kind: 'scene', format: 'text', fence: 'text', write: (v) => {
  const s = scene(v);
  return [...s.layers].reverse().map((l) => `${name(v, l.l)}${l.side ? ' (at the side)' : ` (height ${l.z})`}: ${s.nodes.filter((n) => n.l === l.l).map((n) => name(v, n.m)).join(', ')}`)
    .concat(s.links.length ? [`${s.links.length} links`] : []).join('\n');
} }];
