// Blocks: boxes in three dimensions, read from block_xyz and block_whd (domains/cs/hci/visual/blocks/blocks.rofl.md), and written as text, one block a line.
import { unquote, type Backend, type View } from './draw.ts';

export type Block = { m: string; x: number; y: number; z: number; w: number; d: number; h: number };

/** Every block of a view, in the order of its mark. */
export function blocks(v: View): Block[] {
  const size = new Map(v.facts.filter((f) => f.rel === 'block_whd').map((f) => [f.args[0], f.args.slice(1).map(Number)]));
  return v.facts.filter((f) => f.rel === 'block_xyz').map((f) => {
    const [x, y, z] = f.args.slice(1).map(Number), [w, d, h] = size.get(f.args[0]) ?? [1, 1, 1];
    return { m: f.args[0], x, y, z, w, d, h };
  }).sort((a, b) => a.m.localeCompare(b.m));
}

const line = (v: View, b: Block) => `${v.marks[b.m]?.label ?? unquote(b.m)} at ${b.x} ${b.y} ${b.z}, ${b.w} by ${b.d} by ${b.h}${v.marks[b.m]?.tags.length ? ` [${v.marks[b.m].tags.join(', ')}]` : ''}`;
export const backends: Backend[] = [{ kind: 'blocks', format: 'text', fence: 'text', write: (v) => blocks(v).map((b) => line(v, b)).join('\n') }];
