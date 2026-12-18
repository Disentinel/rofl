// A flowchart (domains/cs/hci/visual/flowchart/flowchart.rofl.md): each lane a band with its name, each step a card coloured by its kind at
// the column the rules gave it, the ways between them square with what they say on them, a way back run under the lanes, the main path
// thick with a run along it. Each step is a g[data-mark] and each way a g[data-s][data-t], so a tour lights them (workbench/kit.ts).
import { unquote, type View } from '../../notebook/draw.ts';
import { flowchart, type Step, type Way } from '../../notebook/draw-flowchart.ts';
import { esc, tagsOf, type Picture } from './picture.ts';

const COL = 220, W = 172, H = 58, ROW = 92, GUT = 132, PAD = 18, CHAN = 22;
/** A kind's colour and sign; another kind is an action's. */
const KIND: Record<string, [string, string]> = {
  start: ['#2f9e6f', '▶'], end: ['#5b6b7f', '■'], action: ['#3b6fd8', '●'], decision: ['#d9822b', '◆'],
  data: ['#8a5cd6', '▤'], wait: ['#b8901c', '◷'], external: ['#0f8fa8', '☁'], error: ['#d6453d', '!'],
};
const kindOf = (k: string) => KIND[k] ?? KIND.action;

type Box = Step & { x: number; y: number };
type Seg = { d: string; lx: number; ly: number };

/** Where every step stands: lanes top to bottom, a column across, steps of one lane and column one under another. */
function laid(steps: Step[], lanes: { l: string }[]) {
  const boxes = new Map<string, Box>(), bands: { l: string; top: number; bottom: number }[] = [];
  let top = 0;
  for (const { l } of lanes) {
    const mine = steps.filter((s) => s.lane === l).sort((a, b) => a.col - b.col || a.m.localeCompare(b.m)), seen = new Map<number, number>();
    let rows = 1;
    for (const s of mine) {
      const r = seen.get(s.col) ?? 0; seen.set(s.col, r + 1); rows = Math.max(rows, r + 1);
      boxes.set(s.m, { ...s, x: GUT + s.col * COL + COL / 2, y: top + PAD + r * ROW + ROW / 2 });
    }
    const bottom = top + PAD * 2 + rows * ROW + CHAN;
    bands.push({ l, top, bottom }); top = bottom;
  }
  return { boxes, bands, height: top, width: GUT + (Math.max(0, ...steps.map((s) => s.col)) + 1) * COL + 12 };
}

const half = (b: Box) => (b.kind === 'decision' ? W / 2 + 8 : W / 2);
/** A card in the way of a level line from x1 to x2 at y, other than the two it joins. */
const blocked = (boxes: Box[], y: number, x1: number, x2: number, skip: string[]) =>
  boxes.some((b) => !skip.includes(b.m) && Math.abs(b.y - y) < H / 2 + 4 && b.x + half(b) > Math.min(x1, x2) && b.x - half(b) < Math.max(x1, x2));

/** A way as square lines: forward out of the right side into the left, down or up within a column, back under the lanes. */
function route(w: Way, a: Box, b: Box, all: Box[], band: (m: string) => { bottom: number }): Seg {
  const p = (pts: [number, number][]) => pts.map(([x, y], i) => `${i ? 'L' : 'M'}${x.toFixed(1)},${y.toFixed(1)}`).join(' ');
  if (w.back || b.col < a.col) {
    const y = Math.max(band(a.m).bottom, band(b.m).bottom) - CHAN / 2 - 2;
    return { d: p([[a.x, a.y + H / 2], [a.x, y], [b.x, y], [b.x, b.y + H / 2]]), lx: (a.x + b.x) / 2, ly: y };
  }
  if (b.col === a.col) {
    const [s, e] = b.y > a.y ? [a.y + H / 2, b.y - H / 2] : [a.y - H / 2, b.y + H / 2];
    return { d: p([[a.x, s], [b.x, e]]), lx: a.x + 4, ly: (s + e) / 2 };
  }
  const sx = a.x + half(a), ex = b.x - half(b);
  if (Math.abs(a.y - b.y) < 1 && !blocked(all, a.y, sx, ex, [a.m, b.m])) return { d: p([[sx, a.y], [ex, b.y]]), lx: (sx + ex) / 2, ly: a.y };
  // turn in the gap just before the column of the target, where no card stands
  const mx = ex - (COL - W) / 2;
  if (!blocked(all, a.y, sx, mx, [a.m, b.m])) return { d: p([[sx, a.y], [mx, a.y], [mx, b.y], [ex, b.y]]), lx: mx, ly: b.y + (b.y > a.y ? -30 : 30) };
  const y = band(a.m).bottom - CHAN / 2 - 2;
  return { d: p([[a.x, a.y + H / 2], [a.x, y], [mx, y], [mx, b.y], [ex, b.y]]), lx: (a.x + mx) / 2, ly: y };
}

function card(b: Box, label: string, tags: string[], colour?: string): string {
  const [c, sign] = kindOf(b.kind), edge = colour ?? c, x = b.x - W / 2, y = b.y - H / 2;
  const shape = b.kind === 'decision'
    ? `<polygon class="face" points="${b.x},${y - 8} ${b.x + W / 2 + 8},${b.y} ${b.x},${y + H + 8} ${b.x - W / 2 - 8},${b.y}" style="stroke:${edge}"/>`
    : b.kind === 'data'
      ? `<polygon class="face" points="${x + 10},${y} ${x + W},${y} ${x + W - 10},${y + H} ${x},${y + H}" style="stroke:${edge}"/>`
      : `<rect class="face" x="${x}" y="${y}" width="${W}" height="${H}" rx="${b.kind === 'start' || b.kind === 'end' ? H / 2 : 9}" style="stroke:${edge}"/>`
        + (b.kind === 'start' || b.kind === 'end' ? '' : `<rect x="${x}" y="${y + 9}" width="4" height="${H - 18}" rx="2" style="fill:${edge}" stroke="none"/>`);
  const ty = b.sub ? b.y - 3 : b.y + 4, w = b.kind === 'decision' ? 18 : 23, ws = b.kind === 'decision' ? 22 : 28;
  const fit = (s: string, n = w) => (s.length > n ? `${s.slice(0, n - 1)}…` : s);
  return `<g class="step k-${esc(b.kind)} ${esc(tags.join(' '))}" data-mark="${esc(b.m)}"><title>${esc(label)}${b.sub ? ` — ${esc(b.sub)}` : ''}</title>${shape}`
    + (b.kind === 'start' || b.kind === 'end' ? '' : `<text class="sign" x="${b.kind === 'decision' ? b.x - 4 : x + 10}" y="${b.kind === 'decision' ? y + 6 : y + 14}" style="fill:${edge}">${sign}</text>`)
    + `<text class="label" x="${b.x}" y="${ty}" text-anchor="middle">${esc(fit(label))}</text>`
    + (b.sub ? `<text class="sub" x="${b.x}" y="${b.y + 14}" text-anchor="middle">${esc(fit(b.sub, ws))}</text>` : '') + '</g>';
}

const pill = (x: number, y: number, s: string) => {
  const w = s.length * 6.4 + 14;
  return `<g class="says"><rect x="${(x - w / 2).toFixed(1)}" y="${(y - 9).toFixed(1)}" width="${w.toFixed(1)}" height="18" rx="9"/><text x="${x.toFixed(1)}" y="${(y + 4).toFixed(1)}" text-anchor="middle">${esc(s)}</text></g>`;
};

export function flowchartSvg(v: View): { svg: string; kinds: string[] } {
  const f = flowchart(v), name = (m: string) => v.marks[m]?.label ?? unquote(m);
  const colours = new Map((v.colours ? Object.entries(v.colours) : []));
  const { boxes, bands, height, width } = laid(f.steps, f.lanes), all = [...boxes.values()];
  const band = (m: string) => bands.find((x) => x.l === boxes.get(m)!.lane)!;
  const out: string[] = [];
  bands.forEach((b, i) => {
    const lane = f.lanes[i], title = lane.name || unquote(lane.l);
    out.push(`<g class="lane${i % 2 ? ' odd' : ''}"><rect x="0" y="${b.top}" width="${width}" height="${b.bottom - b.top}"/>`
      + `<text class="lane-no" x="14" y="${b.top + 24}">${String(i + 1).padStart(2, '0')}</text><text class="lane-name" x="14" y="${b.top + 42}">${esc(title)}</text></g>`);
  });
  const says: string[] = [];
  for (const w of [...f.ways].sort((a, b) => Number(a.main) - Number(b.main))) {
    const a = boxes.get(w.from), b = boxes.get(w.to);
    if (!a || !b) continue;
    const r = route(w, a, b, all, band), cls = `way${w.main ? ' main' : ''}${w.back ? ' back' : ''}`;
    out.push(`<g class="${cls}" data-s="${esc(w.from)}" data-t="${esc(w.to)}"><path d="${r.d}" marker-end="url(#fc-arrow${w.main ? '-main' : ''})"/>${w.main ? `<path class="run" d="${r.d}"/>` : ''}</g>`);
    if (w.says) says.push(pill(r.lx, r.ly, w.says));
  }
  for (const b of all) out.push(card(b, name(b.m), tagsOf(v, b.m), tagsOf(v, b.m).map((t) => colours.get(t)).find(Boolean)));
  out.push(...says);
  const defs = `<defs>${['', '-main'].map((s) => `<marker id="fc-arrow${s}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="${s ? 6 : 7}" markerHeight="${s ? 6 : 7}" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" class="tip${s}"/></marker>`).join('')}</defs>`;
  const kinds = [...new Set(f.steps.map((s) => (KIND[s.kind] ? s.kind : 'action')))];
  return { svg: `<svg class="flowchart-pic" viewBox="-6 -6 ${width + 12} ${height + 12}" width="100%" style="max-width:${width + 12}px" role="img" aria-label="flowchart">${defs}${out.join('')}</svg>`, kinds };
}

const CSS = `.rofl-pic .flowchart { padding: 10px; font-family: var(--p-mono, ui-monospace, monospace); }
.rofl-pic .flowchart-pic .lane rect { fill: var(--rofl-face, color-mix(in srgb, var(--p-soft, #eef0eb) 45%, transparent)); stroke: var(--p-line, #d9ddd6); }
.rofl-pic .flowchart-pic .lane.odd rect { fill: color-mix(in srgb, var(--p-soft, #eef0eb) 80%, transparent); }
.rofl-pic .flowchart-pic .lane-no { font-size: 10.5px; fill: var(--p-mute, #66706b); letter-spacing: .08em; }
.rofl-pic .flowchart-pic .lane-name { font-size: 12.5px; font-weight: 700; fill: var(--p-fg, #1c2120); }
.rofl-pic .flowchart-pic g.step, .rofl-pic .flowchart-pic g.way { fill: none; stroke: none; }
.rofl-pic .flowchart-pic text { stroke: none; }
.rofl-pic .flowchart-pic .step { cursor: pointer; transition: opacity .25s; }
.rofl-pic .flowchart-pic .step .face { fill: var(--p-panel, #fff); stroke-width: 1.6; filter: drop-shadow(0 1px 1.5px rgb(0 0 0 / .12)); }
.rofl-pic .flowchart-pic .step:hover .face { stroke-width: 2.6; }
.rofl-pic .flowchart-pic .step .label { font-size: 12px; font-weight: 700; fill: var(--p-fg, #1c2120); }
.rofl-pic .flowchart-pic .step .sub { font-size: 10.5px; fill: var(--p-mute, #66706b); }
.rofl-pic .flowchart-pic .step .sign { font-size: 11px; }
.rofl-pic .flowchart-pic .way path { fill: none; stroke: var(--p-mute, #66706b); stroke-width: 1.5; }
.rofl-pic .flowchart-pic .way.back path { stroke-dasharray: 5 4; }
.rofl-pic .flowchart-pic .way.main path { stroke: var(--p-accent, #1d4ed8); stroke-width: 2.6; }
.rofl-pic .flowchart-pic .way.main .run { stroke: var(--p-panel, #fff); stroke-width: 1.4; stroke-opacity: .85; stroke-dasharray: 2 18; animation: fc-run 1.4s linear infinite; }
.rofl-pic .flowchart-pic .tip { fill: var(--p-mute, #66706b); } .rofl-pic .flowchart-pic .tip-main { fill: var(--p-accent, #1d4ed8); }
.rofl-pic .flowchart-pic .says rect { fill: var(--p-panel, #fff); stroke: var(--p-line, #d9ddd6); }
.rofl-pic .flowchart-pic .says text { font-size: 10.5px; fill: var(--p-fg, #1c2120); }
.rofl-pic .flowchart-pic .failing .face { stroke: var(--p-fail, #b91c1c) !important; fill: var(--p-fail-bg, #fde8e6); }
.rofl-pic .flowchart-pic .kit-dim { opacity: .3; }
@keyframes fc-run { to { stroke-dashoffset: -20; } }
@media (prefers-reduced-motion: reduce) { .rofl-pic .flowchart-pic .way.main .run { animation: none; } }
.rofl-pic .flowchart .legend { display: flex; flex-wrap: wrap; gap: 14px; margin: 8px 4px 0; font-size: 11.5px; color: var(--p-mute, #66706b); }
.rofl-pic .flowchart .legend i { font-style: normal; font-weight: 700; margin-right: 5px; }`;

export const pictures: Picture[] = [{ kind: 'flowchart', mount: (el, v, _h, detail) => {
  const doc = el.ownerDocument;
  if (!doc.getElementById('rofl-flowchart-css')) { const s = doc.createElement('style'); s.id = 'rofl-flowchart-css'; s.textContent = CSS; doc.head.append(s); }
  if (!flowchart(v).steps.length) { el.innerHTML = '<div class="mute" style="padding:8px">no step has a column: nothing to draw</div>'; return; }
  const { svg, kinds } = flowchartSvg(v);
  const legend = kinds.map((k) => `<span><i style="color:${kindOf(k)[0]}">${kindOf(k)[1]}</i>${esc(k)}</span>`).join('');
  el.innerHTML = `<div class="flowchart">${svg}<div class="legend">${legend}</div></div>`;
  el.addEventListener('click', (e) => { const g = (e.target as Element).closest<SVGElement>('g.step[data-mark]'); if (g) detail(g.dataset.mark!); });
} }];
