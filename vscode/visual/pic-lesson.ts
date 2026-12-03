// A lesson (domains/visual/lesson/lesson.rofl.md): the parts of a small system as bodies on an isometric floor, requests running along the links, the meters
// over the picture and what changed since the step before under it. Everything comes from the rules as of the step shown; this only draws.
// Each part is a g[data-mark], so a page lights, picks and points panes at it as at any mark.
import { unquote, type View } from '../../notebook/draw.ts';
import { lesson, type Part, type Wire } from '../../notebook/draw-lesson.ts';
import { esc, tagsOf, type Picture } from './picture.ts';

const U = 30, C = Math.cos(Math.PI / 6), INK = 'var(--rofl-ink, #2b2b2b)';
// a theme said of `all` (@style) recolours the lesson: its ground, ink, mute, edge and face, and a body keeps a part of its own colour over the face
const FILL: Record<string, string> = { server: '#b9cff5', dns: '#f6d48c', balancer: '#f4b27e', database: '#d8cdf6', cache: '#f5b8b8', queue: '#c9e6c4', laptop: '#efe8dc', phone: '#efe8dc', crowd: '#efe8dc', file: '#fffdf8', rules: '#b9cff5', fact: '#f6d48c', derived: '#a9dcb8' };
const DOT: Record<string, [string, string]> = { request: ['#e9a25f', INK], response: ['#79b86f', INK], handshake: ['#fff', '#4f9a55'] };
const iso = (x: number, y: number, z = 0): [number, number] => [(x - y) * C * U, (x + y) * 0.5 * U - z * U];
const pts = (ps: [number, number][]) => ps.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(' ');
const tint = (c: string) => `color-mix(in srgb, ${c} var(--l-body, 100%), var(--rofl-face, ${c}))`;
const shade = (c: string, p: number) => `color-mix(in srgb, ${tint(c)} ${p}%, var(--l-shade, #5b4e3a))`;

/** An upright box of w by d by h grid units centred on (x, y), its three faces. */
function prism(x: number, y: number, w: number, d: number, h: number, fill: string): string {
  const [a, b] = [x - w / 2, y - d / 2], [e, f] = [x + w / 2, y + d / 2];
  const top = pts([iso(a, b, h), iso(e, b, h), iso(e, f, h), iso(a, f, h)]);
  const left = pts([iso(a, f, 0), iso(e, f, 0), iso(e, f, h), iso(a, f, h)]);
  const right = pts([iso(e, b, 0), iso(e, f, 0), iso(e, f, h), iso(e, b, h)]);
  return `<polygon points="${left}" style="fill:${shade(fill, 80)}"/><polygon points="${right}" style="fill:${shade(fill, 65)}"/><polygon points="${top}" style="fill:${tint(fill)}"/>`;
}
function cylinder(x: number, y: number, r: number, h: number, fill: string): string {
  const [cx, cy] = iso(x, y), rx = r * U * 1.05, ry = rx * 0.55, top = cy - h * U;
  return `<path d="M${cx - rx},${cy} L${cx - rx},${top} A${rx},${ry} 0 0 1 ${cx + rx},${top} L${cx + rx},${cy} A${rx},${ry} 0 0 1 ${cx - rx},${cy} Z" style="fill:${shade(fill, 82)}"/>`
    + `<ellipse cx="${cx}" cy="${top}" rx="${rx}" ry="${ry}" style="fill:${tint(fill)}"/>`
    + `<path d="M${cx - rx},${top + h * U * 0.45} A${rx},${ry} 0 0 0 ${cx + rx},${top + h * U * 0.45}" fill="none" stroke-opacity=".35"/>`;
}
/** How tall a body stands, in grid units: where its label and badge go and where its links leave. */
const HEIGHT: Record<string, number> = { laptop: 1.6, phone: 1.2, crowd: 1.4, database: 1.9, cache: 1.1, queue: 0.9, file: 0.3, rules: 1.0, fact: 0.4, derived: 0.4 };
const tall = (b: string) => HEIGHT[b] ?? 1.5;
function body(p: Part): string {
  const f = FILL[p.body] ?? '#e4dccd', { x, y } = p;
  switch (p.body) {
    case 'database': return cylinder(x, y, 1.15, 1.6, f);
    case 'laptop': {
      const base = prism(x, y, 2.6, 2.0, 0.3, f);
      const [a, b] = [x - 1.0, y - 0.8], [e] = [x + 1.0];
      const screen = pts([iso(a, b, 0.3), iso(e, b, 0.3), iso(e, b - 0.25, 1.65), iso(a, b - 0.25, 1.65)]);
      const glass = pts([iso(a + 0.15, b - 0.02, 0.45), iso(e - 0.15, b - 0.02, 0.45), iso(e - 0.15, b - 0.22, 1.5), iso(a + 0.15, b - 0.22, 1.5)]);
      return `${base}<polygon points="${screen}" fill="#55524c"/><polygon points="${glass}" fill="#cbbff2" stroke-width=".8"/>`;
    }
    case 'phone': return prism(x, y, 0.9, 0.5, 1.2, f);
    case 'crowd': {
      let out = prism(x, y, 3, 2.4, 0.25, f);
      const hues = ['#c8b6f0', '#9cc2f2', '#f2b48a', '#a9d6a0', '#f2d58a'];
      for (let i = 0; i < 3; i++) for (let j = 0; j < 4; j++) {
        const [px, py] = iso(x - 1 + i, y - 0.9 + j * 0.6, 0.25);
        out += `<rect x="${px - 4}" y="${py - 14}" width="8" height="12" rx="3" fill="${hues[(i + j) % hues.length]}"/><circle cx="${px}" cy="${py - 18}" r="3.6" fill="#fff"/>`;
      }
      return out;
    }
    case 'queue': return prism(x, y, 3, 1.2, 0.9, f);
    case 'cache': return prism(x, y, 1.6, 1.6, 1.1, f);
    case 'file': {
      let out = prism(x, y, 2.2, 2.8, 0.3, f);
      for (let i = 0; i < 5; i++) { const [p, q] = [iso(x - 0.7, y - 1.0 + i * 0.5, 0.3), iso(x + 0.1 + (i % 3) * 0.25, y - 1.0 + i * 0.5, 0.3)]; out += `<line x1="${p[0]}" y1="${p[1]}" x2="${q[0]}" y2="${q[1]}" stroke="#8a8070" stroke-width="2"/>`; }
      return out;
    }
    case 'rules': return prism(x, y, 2.4, 1.8, 1.0, f);
    case 'fact': case 'derived': return prism(x, y, 1.8, 1.2, 0.4, f);
    default: return prism(x, y, 2.2, 2.2, 1.5, f);
  }
}
const pill = (cx: number, cy: number, text: string, cls = '') => {
  const w = text.length * 6.9 + 18;
  return `<g class="pill ${cls}"><rect x="${(cx - w / 2).toFixed(1)}" y="${(cy - 11).toFixed(1)}" width="${w.toFixed(1)}" height="22" rx="11"/><text x="${cx.toFixed(1)}" y="${(cy + 4).toFixed(1)}" text-anchor="middle">${esc(text)}</text></g>`;
};
/** On the top face for a box, under the body otherwise. */
const ON_TOP = new Set(['server', 'dns', 'balancer', 'cache', 'queue', 'rules']);

export function lessonSvg(v: View): { svg: string; legend: string[] } {
  const l = lesson(v), name = (m: string) => v.marks[m]?.label ?? unquote(m), at = new Map(l.parts.map((p) => [p.m, p]));
  const xs = l.parts.flatMap((p) => [iso(p.x - 2, p.y + 2)[0], iso(p.x + 2, p.y - 2)[0]]), ys = l.parts.flatMap((p) => [iso(p.x - 2, p.y - 2, tall(p.body) + 1.6)[1], iso(p.x + 2, p.y + 2)[1] + 30]);
  const [x0, x1, y0, y1] = [Math.min(...xs) - 40, Math.max(...xs) + 40, Math.min(...ys) - 10, Math.max(...ys) + 10];
  const out: string[] = [];
  // the floor: a lattice over the parts and a little past them
  const gx = l.parts.map((p) => p.x), gy = l.parts.map((p) => p.y), [a, b, c, d] = [Math.min(...gx) - 3, Math.max(...gx) + 3, Math.min(...gy) - 3, Math.max(...gy) + 3];
  for (let i = Math.floor(a); i <= b; i++) out.push(`<line class="floor" x1="${iso(i, c)[0]}" y1="${iso(i, c)[1]}" x2="${iso(i, d)[0]}" y2="${iso(i, d)[1]}"/>`);
  for (let j = Math.floor(c); j <= d; j++) out.push(`<line class="floor" x1="${iso(a, j)[0]}" y1="${iso(a, j)[1]}" x2="${iso(b, j)[0]}" y2="${iso(b, j)[1]}"/>`);
  // the links under the bodies, each pair's several links side by side
  const pairs = new Map<string, Wire[]>();
  for (const w of l.wires) { const k = [w.from, w.to].sort().join(' '); pairs.set(k, [...(pairs.get(k) ?? []), w]); }
  const kinds = new Set<string>(), says: string[] = [];
  // hot is what the notebook tags as of this step; a failing check's own tag is of every step and would give the story away
  const hot = (m: string) => v.facts.some((f) => f.rel === 'tagged' && f.args[0] === m);
  let n = 0;
  for (const ws of pairs.values()) ws.forEach((w, i) => {
    const p = at.get(w.from), q = at.get(w.to);
    if (!p || !q) return;
    const [ax, ay] = iso(p.x, p.y, tall(p.body) * 0.45), [bx, by] = iso(q.x, q.y, tall(q.body) * 0.45);
    const len = Math.hypot(bx - ax, by - ay), [ux, uy] = [(bx - ax) / len, (by - ay) / len], off = (i - (ws.length - 1) / 2) * 9, r = 1.55 * U;
    const [sx, sy, ex, ey] = [ax + ux * r - uy * off, ay + uy * r + ux * off, bx - ux * r - uy * off, by - uy * r + ux * off];
    const id = `lw${n++}`, dash = w.kind === 'handshake' ? ' stroke-dasharray="5 4"' : '';
    out.push(`<g class="wire${hot(w.from) ? ' hot' : ''}" data-s="${esc(w.from)}" data-t="${esc(w.to)}"><path id="${id}" d="M${sx.toFixed(1)},${sy.toFixed(1)} L${ex.toFixed(1)},${ey.toFixed(1)}" marker-end="url(#lesson-arrow)"${dash}/>`);
    const dot = DOT[w.kind] ?? (w.kind === 'still' ? undefined : ['#8fa3c7', INK]);
    if (dot) {
      kinds.add(w.kind);
      for (const k of [0, 1]) out.push(`<circle r="5.5" style="fill:${dot[0]};stroke:${dot[1]}" stroke-width="1.5"><animateMotion dur="2.2s" begin="${k * 1.1}s" repeatCount="indefinite"><mpath href="#${id}"/></animateMotion></circle>`);
    }
    if (w.says) says.push(`<g class="wire-says" data-s="${esc(w.from)}" data-t="${esc(w.to)}">${pill((sx + ex) / 2 - uy * 16, (sy + ey) / 2 + ux * 16 + 4, w.says, hot(w.to) || hot(w.from) ? 'hot' : '')}</g>`);
    out.push('</g>');
  });
  // the bodies back to front, then the words over them
  for (const p of [...l.parts].sort((s, t) => (s.x + s.y) - (t.x + t.y))) {
    const tags = tagsOf(v, p.m), [cx, cy] = iso(p.x, p.y), top = iso(p.x, p.y, tall(p.body))[1];
    const label = ON_TOP.has(p.body)
      ? `<text class="on-top" x="${cx}" y="${top + 4}" text-anchor="middle">${esc(name(p.m))}</text>`
      : pill(cx, cy + 34, name(p.m));
    const badge = p.badge ? pill(cx, top - 22, p.badge, hot(p.m) ? 'hot' : '') : '';
    out.push(`<g class="part ${esc(tags.join(' '))}${hot(p.m) ? ' hot' : ''}${l.appeared.includes(p.m) ? ' new' : ''}" data-mark="${esc(p.m)}"><title>${esc(name(p.m))}</title>${body(p)}${label}${badge}</g>`);
  }
  out.push(...says);
  const defs = `<defs><marker id="lesson-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" style="fill:${INK}"/></marker></defs>`;
  return { svg: `<svg class="lesson-pic" viewBox="${x0.toFixed(0)} ${y0.toFixed(0)} ${(x1 - x0).toFixed(0)} ${(y1 - y0).toFixed(0)}" width="100%" style="max-height:560px" role="img" aria-label="lesson">${defs}${out.join('')}</svg>`, legend: [...kinds] };
}

const CSS = `.rofl-pic .lesson.themed { --l-body: 30%; --l-shade: var(--rofl-ground, #000); }
.rofl-pic .lesson { background: var(--rofl-ground, #f5f0e6); border: 1px solid var(--rofl-edge, #d9d0bf); border-radius: 10px; padding: 10px; color: ${INK}; font-family: ui-monospace, 'JetBrains Mono', monospace; }
.rofl-pic .lesson .meters { display: flex; flex-wrap: wrap; gap: 8px; }
.rofl-pic .lesson .meter { background: var(--rofl-face, #fffdf8); border: 1px solid var(--rofl-edge, #d9d0bf); border-radius: 6px; padding: 5px 10px; min-width: 92px; }
.rofl-pic .lesson .meter small { display: block; font-size: 10px; letter-spacing: .06em; text-transform: uppercase; color: var(--rofl-mute, #6d6455); }
.rofl-pic .lesson .meter b { font-size: 15px; } .rofl-pic .lesson .meter.moved { border-color: #d98a3a; background: color-mix(in srgb, #d98a3a 14%, var(--rofl-face, #fffdf8)); } .rofl-pic .lesson .meter.moved b { color: #b85f12; }
.rofl-pic .lesson .meter s { font-size: 11px; color: var(--rofl-mute, #6d6455); margin-left: 6px; }
.rofl-pic .lesson-pic polygon, .rofl-pic .lesson-pic path, .rofl-pic .lesson-pic ellipse { stroke: ${INK}; stroke-width: 1.6; stroke-linejoin: round; }
.rofl-pic .lesson-pic .floor { stroke: color-mix(in srgb, var(--rofl-edge, #cfc5b0) 55%, transparent); stroke-width: 1; } .rofl-pic .lesson-pic .wire path { fill: none; stroke: ${INK}; stroke-width: 2; }
.rofl-pic .lesson-pic text { font: 600 12px ui-monospace, monospace; fill: ${INK}; stroke: none; } .rofl-pic .lesson-pic .on-top { font-size: 12.5px; }
.rofl-pic .lesson-pic .pill rect { fill: var(--rofl-face, #fffdf8); stroke: ${INK}; stroke-width: 1.6; } .rofl-pic .lesson-pic .pill.hot rect { fill: #fde8e6; stroke: #d6453d; } .rofl-pic .lesson-pic .pill.hot text { fill: #b3261e; }
.rofl-pic .lesson-pic .part.hot > polygon, .rofl-pic .lesson-pic .part.hot > path, .rofl-pic .lesson-pic .part.hot > ellipse { stroke: #e5484d; stroke-width: 2.4; } .rofl-pic .lesson-pic .part.hot { animation: lesson-hot 1.6s ease-in-out infinite; }
.rofl-pic .lesson-pic .wire.hot path { stroke: #e5484d; stroke-width: 3; }
@keyframes lesson-hot { 0%, 100% { filter: drop-shadow(0 0 3px #e5484d); } 50% { filter: drop-shadow(0 0 14px #e5484d); } }
.rofl-pic .lesson-pic .part { cursor: pointer; transition: opacity .25s; } .rofl-pic .lesson-pic .kit-dim { opacity: .3; }
.rofl-pic .lesson-pic .part.new > polygon, .rofl-pic .lesson-pic .part.new > path { animation: lesson-in .5s ease-out; }
@keyframes lesson-in { from { opacity: 0; transform: translateY(-14px); } }
.rofl-pic .lesson .changed { margin: 6px 2px 0; padding: 0; list-style: none; font-size: 12.5px; } .rofl-pic .lesson .changed li::before { content: attr(data-sign); color: #b85f12; margin-right: 8px; font-weight: 700; }
.rofl-pic .lesson .legend { font-size: 11px; color: var(--rofl-mute, #6d6455); display: flex; gap: 14px; margin-top: 4px; } .rofl-pic .lesson .legend i { display: inline-block; width: 9px; height: 9px; border-radius: 50%; margin-right: 5px; border: 1.5px solid ${INK}; vertical-align: -1px; }`;

export const pictures: Picture[] = [{ kind: 'lesson', mount: (el, v, _h, detail) => {
  const doc = el.ownerDocument;
  if (!doc.getElementById('rofl-lesson-css')) { const s = doc.createElement('style'); s.id = 'rofl-lesson-css'; s.textContent = CSS; doc.head.append(s); }
  const l = lesson(v);
  if (!l.parts.length) { el.innerHTML = '<div class="mute" style="padding:8px">nothing stands on the floor at this step</div>'; return; }
  const { svg, legend } = lessonSvg(v), name = (m: string) => v.marks[m]?.label ?? unquote(m);
  const meters = l.meters.map((m) => `<div class="meter${m.was !== undefined ? ' moved' : ''}" data-meter="${esc(m.k)}"><small>${esc(m.label)}</small><b>${m.v}${m.unit ? ` ${esc(m.unit)}` : ''}</b>${m.was !== undefined ? `<s>${m.was}</s>` : ''}</div>`).join('');
  const changed = [...l.appeared.map((m) => `<li data-sign="+">${esc(name(m))}</li>`), ...l.meters.filter((m) => m.was !== undefined).map((m) => `<li data-sign="~">${esc(m.label)} ${m.was} → ${m.v}${m.unit ? ` ${esc(m.unit)}` : ''}</li>`)].join('');
  const dots = legend.map((k) => { const [f, s] = DOT[k] ?? ['#8fa3c7', INK]; return `<span><i style="background:${f};border-color:${s}"></i>${esc(k)}</span>`; }).join('');
  el.innerHTML = `<div class="lesson${(v.styles ?? []).some((x) => x.target === 'all' && x.prop === 'face') ? ' themed' : ''}">${meters ? `<div class="meters">${meters}</div>` : ''}${svg}${dots ? `<div class="legend">${dots}</div>` : ''}${changed ? `<ul class="changed" aria-label="what changed">${changed}</ul>` : ''}</div>`;
  el.addEventListener('click', (e) => { const g = (e.target as Element).closest<SVGElement>('g.part[data-mark]'); if (g) detail(g.dataset.mark!); });
} }];
