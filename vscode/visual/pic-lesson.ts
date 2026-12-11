// A lesson (domains/cs/hci/visual/lesson/lesson.rofl.md): the parts of a small system as bodies on an isometric floor, requests running along the links, the meters
// over the picture and what changed since the step before under it. Everything comes from the rules as of the step shown; this only draws.
// Each part is a g[data-mark], so a page lights, picks and points panes at it as at any mark.
import { unquote, type View } from '../../notebook/draw.ts';
import { lesson, type Part, type Wire } from '../../notebook/draw-lesson.ts';
import { esc, tagsOf, type Picture } from './picture.ts';

const U = 30, C = Math.cos(Math.PI / 6), INK = 'var(--rofl-ink, #2b2b2b)';
// a theme said of `all` (@style) recolours the lesson: its ground, ink, mute, edge and face, and a body keeps a part of its own colour over the face
const FILL: Record<string, string> = { server: '#b9cff5', dns: '#f6d48c', balancer: '#f4b27e', database: '#d8cdf6', cache: '#f5b8b8', queue: '#c9e6c4', laptop: '#efe8dc', phone: '#efe8dc', crowd: '#efe8dc', file: '#fffdf8', rules: '#b9cff5', fact: '#f6d48c', derived: '#a9dcb8',
  person: '#9cc2f2', agent: '#cbbff2', board: '#e8c999', doc: '#fffdf8', branch: '#a9dcb8', test: '#f2d58a' };
const DOT: Record<string, [string, string]> = { request: ['#e9a25f', INK], response: ['#79b86f', INK], handshake: ['#fff', '#4f9a55'] };
// a flow said by its sense travels as its sign
const SIGN: Record<string, [string, string]> = { edit: ['\u270e', '#f6d48c'], question: ['?', '#9cc2f2'], finding: ['!', '#f5b8b8'], commit: ['\u25cf', '#a9dcb8'], answer: ['\u2713', '#a9dcb8'] };
const iso = (x: number, y: number, z = 0): [number, number] => [(x - y) * C * U, (x + y) * 0.5 * U - z * U];
const pts = (ps: [number, number][]) => ps.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(' ');
const tint = (c: string) => `color-mix(in srgb, ${c} var(--l-body, 100%), var(--rofl-face, ${c}))`;
const shade = (c: string, p: number) => `color-mix(in srgb, ${tint(c)} ${p}%, var(--l-shade, #5b4e3a))`;

/** An upright box of w by d by h grid units centred on (x, y), standing at z0, its three faces. */
function prism(x: number, y: number, w: number, d: number, h: number, fill: string, z0 = 0): string {
  const [a, b] = [x - w / 2, y - d / 2], [e, f] = [x + w / 2, y + d / 2], z = z0 + h;
  const top = pts([iso(a, b, z), iso(e, b, z), iso(e, f, z), iso(a, f, z)]);
  const left = pts([iso(a, f, z0), iso(e, f, z0), iso(e, f, z), iso(a, f, z)]);
  const right = pts([iso(e, b, z0), iso(e, f, z0), iso(e, f, z), iso(e, b, z)]);
  return `<polygon points="${left}" style="fill:${shade(fill, 80)}"/><polygon points="${right}" style="fill:${shade(fill, 65)}"/><polygon points="${top}" style="fill:${tint(fill)}"/>`;
}
function cylinder(x: number, y: number, r: number, h: number, fill: string): string {
  const [cx, cy] = iso(x, y), rx = r * U * 1.05, ry = rx * 0.55, top = cy - h * U;
  return `<path d="M${cx - rx},${cy} L${cx - rx},${top} A${rx},${ry} 0 0 1 ${cx + rx},${top} L${cx + rx},${cy} A${rx},${ry} 0 0 1 ${cx - rx},${cy} Z" style="fill:${shade(fill, 82)}"/>`
    + `<ellipse cx="${cx}" cy="${top}" rx="${rx}" ry="${ry}" style="fill:${tint(fill)}"/>`
    + `<path d="M${cx - rx},${top + h * U * 0.45} A${rx},${ry} 0 0 0 ${cx + rx},${top + h * U * 0.45}" fill="none" stroke-opacity=".35"/>`;
}
/** How tall a body stands, in grid units: where its label and badge go and where its links leave. */
const HEIGHT: Record<string, number> = { laptop: 1.6, phone: 1.2, crowd: 1.4, database: 1.9, cache: 1.1, queue: 0.9, file: 0.3, rules: 1.0, fact: 0.4, derived: 0.4,
  person: 2.0, agent: 2.0, board: 2.0, doc: 0.3, branch: 0.4, test: 0.3 };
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
    case 'person': {
      const [cx, cy] = iso(x, y), [, hy] = iso(x, y, 1.75);
      return `<ellipse cx="${cx}" cy="${cy}" rx="${U * 0.7}" ry="${U * 0.35}" style="fill:${shade(f, 60)}" stroke-opacity=".25"/>`
        + `<path d="M${cx - 13},${cy} L${cx - 13},${cy - U * 0.95} Q${cx - 13},${cy - U * 1.4} ${cx},${cy - U * 1.4} Q${cx + 13},${cy - U * 1.4} ${cx + 13},${cy - U * 0.95} L${cx + 13},${cy} Z" style="fill:${tint(f)}"/>`
        + `<circle cx="${cx}" cy="${hy}" r="10" style="fill:#f3dcc5"/>`;
    }
    case 'agent': {
      const [hx, hy] = iso(x, y, 1.6), [ax, ay] = iso(x, y, 2.15);
      return prism(x, y, 1.4, 1.2, 1.0, f) + prism(x, y, 1.1, 1.0, 0.75, f, 1.1)
        + `<line x1="${hx}" y1="${hy - 4}" x2="${ax}" y2="${ay}"/><circle cx="${ax}" cy="${ay}" r="3.5" fill="#e9a25f"/>`
        + `<circle class="eye" cx="${hx - 8}" cy="${hy + 7}" r="2.6" fill="${INK}"/><circle class="eye" cx="${hx + 3}" cy="${hy + 12}" r="2.6" fill="${INK}"/>`;
    }
    case 'board': {
      let out = prism(x, y, 2.6, 0.2, 1.9, f);
      const hues = ['#f6d48c', '#f5b8b8', '#b9cff5', '#c9e6c4', '#d8cdf6'], fy = y + 0.1;
      for (let i = 0; i < 3; i++) for (let j = 0; j < 2; j++) {
        const [a, z] = [x - 1.1 + i * 0.75, 0.35 + j * 0.8];
        out += `<polygon points="${pts([iso(a, fy, z), iso(a + 0.55, fy, z), iso(a + 0.55, fy, z + 0.55), iso(a, fy, z + 0.55)])}" fill="${hues[(i * 2 + j) % hues.length]}" stroke-width="1"/>`;
      }
      const [p, q] = [iso(x - 0.8, fy, 0.65), iso(x + 0.45, fy, 1.4)];
      return out + `<line x1="${p[0]}" y1="${p[1]}" x2="${q[0]}" y2="${q[1]}" stroke="#d6453d" stroke-width="1.6"/>`;
    }
    case 'doc': {
      let out = prism(x, y, 2.0, 2.6, 0.3, f);
      for (let i = 0; i < 4; i++) { const [p, q] = [iso(x - 0.6, y - 0.9 + i * 0.45, 0.3), iso(x + 0.5, y - 0.9 + i * 0.45, 0.3)]; out += `<line x1="${p[0]}" y1="${p[1]}" x2="${q[0]}" y2="${q[1]}" stroke="#8a8070" stroke-width="2"/>`; }
      const [sx, sy] = iso(x + 0.4, y + 0.85, 0.3);
      return out + `<ellipse cx="${sx}" cy="${sy}" rx="9" ry="5.5" fill="#d6453d" stroke-width="1"/>`;
    }
    case 'branch': {
      const c = [[-1.2, 0], [0, 0], [1.2, 0], [0.6, 1.0]].map(([dx, dy]) => iso(x + dx, y + dy, 0.2));
      const line = (i: number, j: number) => `<line x1="${c[i][0]}" y1="${c[i][1]}" x2="${c[j][0]}" y2="${c[j][1]}" stroke-width="3"/>`;
      return line(0, 1) + line(1, 2) + line(1, 3) + c.map(([cx, cy], i) => `<circle cx="${cx}" cy="${cy}" r="${i === 3 ? 8 : 7}" style="fill:${i === 3 ? '#f6d48c' : tint(f)}"/>`).join('');
    }
    case 'test': {
      let out = prism(x, y, 1.8, 2.4, 0.3, f);
      for (let i = 0; i < 3; i++) {
        const [cx, cy] = iso(x - 0.5, y - 0.7 + i * 0.6, 0.3), [p, q] = [iso(x - 0.2, y - 0.7 + i * 0.6, 0.3), iso(x + 0.6, y - 0.7 + i * 0.6, 0.3)];
        out += `<path d="M${cx - 5},${cy} l4,4 l7,-8" fill="none" stroke="#2f8f6f" stroke-width="2.4"/><line x1="${p[0]}" y1="${p[1]}" x2="${q[0]}" y2="${q[1]}" stroke="#8a8070" stroke-width="2"/>`;
      }
      return out;
    }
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
/** What a part does, drawn over it by its sense; (cx, top) is the top of the body. */
function act(a: string, cx: number, top: number, cy: number): string {
  switch (a) {
    case 'writes': return `<g class="act act-writes"><path class="ink" d="M${cx - 18},${top - 8} q6,-8 12,0 t12,0 t12,0" fill="none" stroke="#2b5fd9" stroke-width="2"/>`
      + `<g class="pen"><polygon points="${cx + 2},${top - 14} ${cx + 22},${top - 40} ${cx + 28},${top - 35} ${cx + 8},${top - 9}" fill="#f6d48c" stroke-width="1.2"/><polygon points="${cx + 2},${top - 14} ${cx + 8},${top - 9} ${cx},${top - 6}" fill="${INK}"/></g></g>`;
    case 'reads': return `<g class="act act-reads"><rect class="beam" x="${cx - 4}" y="${top - 6}" width="8" height="${cy - top + 12}" rx="4" fill="#2b5fd9" fill-opacity=".28" stroke="none"/></g>`;
    case 'checks': return `<g class="act act-checks"><g class="lens"><circle cx="${cx}" cy="${top - 18}" r="10" fill="#fffdf8" fill-opacity=".6" stroke-width="2.4"/><line x1="${cx + 7}" y1="${top - 11}" x2="${cx + 16}" y2="${top - 2}" stroke-width="3.4" stroke-linecap="round"/></g></g>`;
    case 'thinks': return `<g class="act act-thinks">${[0, 1, 2].map((i) => `<circle cx="${cx + 10 + i * 8}" cy="${top - 14 - i * 9}" r="${3 + i}" fill="#fffdf8" stroke-width="1.4" style="animation-delay:${i * 0.25}s"/>`).join('')}</g>`;
    case 'alarms': return `<g class="act act-alarms"><circle cx="${cx}" cy="${top - 52}" r="11" fill="#e5484d" stroke="none"/><text x="${cx}" y="${top - 47}" text-anchor="middle" style="fill:#fff;font-size:14px">!</text></g>`;
    default: return '';
  }
}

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
    const sign = SIGN[w.kind], dot = sign ? undefined : DOT[w.kind] ?? (w.kind === 'still' ? undefined : ['#8fa3c7', INK]);
    if (sign) {
      kinds.add(w.kind);
      for (const k of [0, 1]) out.push(`<g class="token"><circle r="9" style="fill:${sign[1]};stroke:${INK}" stroke-width="1.5"/><text y="4.5" text-anchor="middle" style="font-size:12px">${sign[0]}</text><animateMotion dur="2.6s" begin="${k * 1.3}s" repeatCount="indefinite"><mpath href="#${id}"/></animateMotion></g>`);
    }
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
    const acts = p.acts.map((a) => act(a, cx, top, cy)).join(''), moves = p.acts.filter((a) => a === 'alarms' || a === 'waits').map((a) => ` does-${a}`).join('');
    out.push(`<g class="part ${esc(tags.join(' '))}${hot(p.m) ? ' hot' : ''}${l.appeared.includes(p.m) ? ' new' : ''}${moves}" data-mark="${esc(p.m)}"><title>${esc(name(p.m))}</title><g class="shape">${body(p)}</g>${label}${badge}${acts}</g>`);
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
.rofl-pic .lesson-pic .part.hot > .shape > polygon, .rofl-pic .lesson-pic .part.hot > .shape > path, .rofl-pic .lesson-pic .part.hot > .shape > ellipse { stroke: #e5484d; stroke-width: 2.4; } .rofl-pic .lesson-pic .part.hot { animation: lesson-hot 1.6s ease-in-out infinite; }
.rofl-pic .lesson-pic .wire.hot path { stroke: #e5484d; stroke-width: 3; }
@keyframes lesson-hot { 0%, 100% { filter: drop-shadow(0 0 3px #e5484d); } 50% { filter: drop-shadow(0 0 14px #e5484d); } }
.rofl-pic .lesson-pic .part { cursor: pointer; transition: opacity .25s; } .rofl-pic .lesson-pic .kit-dim { opacity: .3; }
.rofl-pic .lesson-pic .part.new > .shape { animation: lesson-in .5s ease-out; }
.rofl-pic .lesson-pic .act .pen { animation: lesson-pen .9s ease-in-out infinite alternate; } .rofl-pic .lesson-pic .act .ink { stroke-dasharray: 60; animation: lesson-ink 1.8s linear infinite; }
@keyframes lesson-pen { from { transform: translate(-16px, 2px); } to { transform: translate(10px, -2px); } } @keyframes lesson-ink { from { stroke-dashoffset: 60; } to { stroke-dashoffset: 0; } }
.rofl-pic .lesson-pic .act .beam { animation: lesson-beam 1.6s ease-in-out infinite alternate; } @keyframes lesson-beam { from { transform: translateX(-34px); } to { transform: translateX(34px); } }
.rofl-pic .lesson-pic .act .lens { animation: lesson-lens 2.4s linear infinite; } @keyframes lesson-lens { 0% { transform: translate(-14px, 0); } 25% { transform: translate(0, 8px); } 50% { transform: translate(14px, 0); } 75% { transform: translate(0, -6px); } 100% { transform: translate(-14px, 0); } }
.rofl-pic .lesson-pic .act-thinks circle { animation: lesson-think 1.5s ease-in-out infinite; } @keyframes lesson-think { 0%, 100% { opacity: .2; transform: translateY(3px); } 50% { opacity: 1; transform: translateY(-3px); } }
.rofl-pic .lesson-pic .act-alarms { animation: lesson-bell .5s ease-in-out infinite alternate; } @keyframes lesson-bell { from { transform: translateY(0); } to { transform: translateY(-5px); } }
.rofl-pic .lesson-pic .part.does-alarms > .shape { animation: lesson-shake .35s linear infinite; filter: drop-shadow(0 0 8px #e5484d); } @keyframes lesson-shake { 0%, 100% { transform: translateX(0); } 25% { transform: translateX(-3px); } 75% { transform: translateX(3px); } }
.rofl-pic .lesson-pic .part.does-waits > .shape { transform-box: fill-box; transform-origin: 50% 100%; animation: lesson-breathe 2.4s ease-in-out infinite; } @keyframes lesson-breathe { 50% { transform: scale(1.04, .97); } }
.rofl-pic .lesson-pic .agent-eye, .rofl-pic .lesson-pic .eye { animation: lesson-blink 3.2s infinite; } @keyframes lesson-blink { 0%, 92%, 100% { opacity: 1; } 95% { opacity: 0; } }
.rofl-pic .lesson-pic .token text { font: 700 12px system-ui, sans-serif; fill: ${INK}; }
@media (prefers-reduced-motion: reduce) { .rofl-pic .lesson-pic .act *, .rofl-pic .lesson-pic .part > .shape { animation: none !important; } }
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
  const dots = legend.map((k) => { const [f, s] = SIGN[k] ? [SIGN[k][1], INK] : DOT[k] ?? ['#8fa3c7', INK]; return `<span><i style="background:${f};border-color:${s}"></i>${SIGN[k] ? `${SIGN[k][0]} ` : ''}${esc(k)}</span>`; }).join('');
  el.innerHTML = `<div class="lesson${(v.styles ?? []).some((x) => x.target === 'all' && x.prop === 'face') ? ' themed' : ''}">${meters ? `<div class="meters">${meters}</div>` : ''}${svg}${dots ? `<div class="legend">${dots}</div>` : ''}${changed ? `<ul class="changed" aria-label="what changed">${changed}</ul>` : ''}</div>`;
  el.addEventListener('click', (e) => { const g = (e.target as Element).closest<SVGElement>('g.part[data-mark]'); if (g) detail(g.dataset.mark!); });
} }];
