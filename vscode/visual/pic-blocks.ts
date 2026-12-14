// Blocks in isometric view: each block three faces, the top lightest, drawn back to front; the buttons over it turn the whole a quarter.
import { colourOf, unquote, type View } from '../../notebook/draw.ts';
import { blocks, type Block } from '../../notebook/draw-blocks.ts';
import { esc, layouts, tagsOf, type Picture } from './picture.ts';

const HUES = ['#3E7BFA', '#19A979', '#E8743B', '#945ECF', '#13A4B4', '#D6BB2E', '#ED4A7B', '#6C8893'];
const C = Math.cos(Math.PI / 6), S = 0.5;

/** The blocks turned `turn` quarters about the middle of the floor, each still a box from its least corner. */
function turned(bs: Block[], turn: number): Block[] {
  const mx = Math.max(...bs.map((b) => b.x + b.w)), my = Math.max(...bs.map((b) => b.y + b.d));
  return bs.map((b) => {
    let { x, y, w, d } = b, [X, Y] = [mx, my];
    for (let i = 0; i < turn; i++) { [x, y, w, d] = [Y - y - d, x, d, w]; [X, Y] = [Y, X]; }
    return { ...b, x, y, w, d };
  });
}

export function blocksSvg(v: View, turn = 0): string {
  const bs = blocks(v);
  if (!bs.length) return '<div class="mute" style="padding:8px">no block stands</div>';
  const all = turned(bs, turn), U = 34;
  const P = (x: number, y: number, z: number) => [(x - y) * C * U, ((x + y) * S - z) * U];
  const pts = all.flatMap((b) => [P(b.x, b.y + b.d, b.z), P(b.x + b.w, b.y, b.z), P(b.x, b.y, b.z + b.h), P(b.x + b.w, b.y + b.d, b.z)]);
  const [x0, x1, y0, y1] = [Math.min(...pts.map((p) => p[0])), Math.max(...pts.map((p) => p[0])), Math.min(...pts.map((p) => p[1])), Math.max(...pts.map((p) => p[1]))];
  const pad = 24, poly = (ps: number[][]) => ps.map(([x, y]) => `${(x - x0 + pad).toFixed(1)},${(y - y0 + pad).toFixed(1)}`).join(' ');
  const order = [...all].sort((a, b) => (a.x + a.y + a.z) - (b.x + b.y + b.z) || a.z - b.z || a.m.localeCompare(b.m));
  const idx = new Map(bs.map((b, i) => [b.m, i]));
  const out = order.map((b) => {
    const tags = tagsOf(v, b.m), base = colourOf(v, tags) ?? HUES[idx.get(b.m)! % HUES.length], { x, y, z, w, d, h } = b;
    const top = poly([P(x, y, z + h), P(x + w, y, z + h), P(x + w, y + d, z + h), P(x, y + d, z + h)]);
    const right = poly([P(x + w, y, z), P(x + w, y + d, z), P(x + w, y + d, z + h), P(x + w, y, z + h)]);
    const front = poly([P(x, y + d, z), P(x + w, y + d, z), P(x + w, y + d, z + h), P(x, y + d, z + h)]);
    const [lx, ly] = P(x + w / 2, y + d, z + h / 2), label = v.marks[b.m]?.label ?? unquote(b.m);
    return `<g data-mark="${esc(b.m)}" class="block ${esc(tags.join(' '))}"><title>${esc(label)}: ${b.w} by ${b.d} by ${b.h} at ${bs[idx.get(b.m)!].x} ${bs[idx.get(b.m)!].y} ${b.z}</title>`
      + `<polygon points="${front}" style="fill:color-mix(in srgb, ${esc(base)} 70%, black)"/><polygon points="${right}" style="fill:color-mix(in srgb, ${esc(base)} 50%, black)"/>`
      + `<polygon points="${top}" style="fill:color-mix(in srgb, ${esc(base)} 80%, white)"/>`
      + `<text x="${(lx - x0 + pad).toFixed(1)}" y="${(ly - y0 + pad + 4).toFixed(1)}" text-anchor="middle">${esc(label)}</text></g>`;
  });
  const W = Math.ceil(x1 - x0 + 2 * pad), H = Math.ceil(y1 - y0 + 2 * pad);
  return `<svg class="blocks" viewBox="0 0 ${W} ${H}" width="100%" style="max-height:520px" role="img" aria-label="blocks">${out.join('')}</svg>`;
}

const CSS = `.rofl-pic .blocks polygon { stroke: var(--p-bg, #fff); stroke-width: 1; stroke-linejoin: round; }
.rofl-pic .blocks text { font: 600 11px ui-monospace, monospace; fill: #fff; paint-order: stroke; stroke: #0008; stroke-width: 3px; pointer-events: none; }
.rofl-pic .blocks .failing polygon { stroke: var(--p-fail, #d33); stroke-width: 2; } .rofl-pic .turn { display: flex; gap: 6px; padding: 4px 8px; }`;

export const pictures: Picture[] = [{ kind: 'blocks', mount: (el, v) => {
  const doc = el.ownerDocument;
  if (!doc.getElementById('rofl-blocks-css')) { const s = doc.createElement('style'); s.id = 'rofl-blocks-css'; s.textContent = CSS; doc.head.append(s); }
  let turn = 0;
  const paint = () => { el.innerHTML = `<div class="turn"><button type="button" data-turn="-1" title="turn left">⟲</button><button type="button" data-turn="1" title="turn right">⟳</button></div>${blocksSvg(v, turn)}`; };
  el.addEventListener('click', (e) => { const b = (e.target as HTMLElement).closest<HTMLElement>('[data-turn]'); if (b) { turn = (turn + Number(b.dataset.turn) + 4) % 4; paint(); } });
  paint();
  layouts.set(el, () => blocks(v).map((b) => `block_at(${b.m}, ${b.x}, ${b.y}).`));
} }];
