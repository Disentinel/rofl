// A stage (domains/cs/hci/visual/stage/stage.rofl.md): the same pieces shown in the view a step names, lines of text read flat or blocks on a floor seen from
// above, in CSS 3D. Between two runs of one stage each piece moves from where it stood to where it stands now: what was drawn is kept
// by the stage's pieces, and every element is animated from it. Everything else is the rules'; this only draws.
import { lineOf, linesOf, stage, type Stage } from '../../notebook/draw-stage.ts';
import { esc, type Picture } from './picture.ts';

const LH = 34, PAD = 5, BW = 112, BD = 64, H = 34, COL = 250, ROW = 170, TILT = 56, TURN = -34, MS = 950;
type Look = { x: number; y: number; z: number; w: number; h: number; d: number; o: number; fill: number };
const tf = (l: Look) => `translate3d(${l.x}px,${l.y}px,${l.z}px)`;
const kept = new Map<string, { world: string; looks: Map<string, Look> }>();
let charW = 0;

/** Where every element stands in the view shown: pieces, the cells of every text view, the arrows and what marks say. */
function layout(s: Stage, colour: (m: string) => string | undefined) {
  const looks = new Map<string, Look>(), cells: { key: string; text: string }[] = [];
  const textViews = [...s.kinds].filter(([, k]) => k === 'text').map(([w]) => w), scheme = s.kinds.get(s.view) === 'scheme';
  const textAt = new Map<string, Map<string, [number, number, number]>>();
  for (const w of textViews) {
    const at = new Map<string, [number, number, number]>(), gap = (s.gaps.get(w) ?? 0) * charW;
    linesOf(s, w).forEach((l, i) => {
      let x = 0;
      for (const c of lineOf(s, w, l)) {
        const text = 'piece' in c ? c.piece.text : c.cell.text, wide = text.length * charW + 2 * PAD, key = 'piece' in c ? c.piece.m : `cell ${w} ${l} ${c.cell.place}`;
        at.set(key, [x, i * LH, wide]);
        if ('cell' in c) cells.push({ key, text });
        x += wide + gap;
      }
    });
    textAt.set(w, at);
  }
  const flat = (x: number, y: number, w: number, o: number, fill = 0): Look => ({ x, y, z: 0, w, h: LH - 6, d: 0, o, fill });
  for (const p of s.pieces) {
    const here = textAt.get(s.view)?.get(p.m), b = p.thing ? s.blocks.get(p.thing) : undefined;
    if (scheme && b) looks.set(p.m, { x: b[0] * COL, y: b[1] * ROW, z: H, w: BW, h: BD, d: H, o: 1, fill: 1 });
    else if (here) looks.set(p.m, flat(here[0], here[1], here[2], 1, colour(p.m) ? 1 : 0));
    else { const any = [...textAt.values()].map((a) => a.get(p.m)).find(Boolean) ?? [0, 0, 40]; looks.set(p.m, flat(any[0], any[1], any[2], 0)); }
  }
  for (const c of cells) { const [w] = c.key.split(' ').slice(1), at = textAt.get(w)!.get(c.key)!; looks.set(c.key, flat(at[0], at[1], at[2], w === s.view ? 1 : 0)); }
  // the content's middle, flat or on the floor
  const shown = [...looks.values()].filter((l) => l.o > 0).map((l) => [l.x, l.y, l.z, l.w, l.h]);
  const [x0, x1] = [Math.min(...shown.map((v) => v[0])), Math.max(...shown.map((v) => v[0] + v[3]))], [y0, y1] = [Math.min(...shown.map((v) => v[1])), Math.max(...shown.map((v) => v[1] + v[4]))];
  return { looks, cells, mid: [(x0 + x1) / 2, (y0 + y1) / 2, x1 - x0, y1 - y0], scheme };
}

const CSS = `.rofl-pic .stage3 { position: relative; height: 540px; overflow: hidden; background: var(--rofl-ground, #f7f3ea); border: 1px solid var(--rofl-edge, #d9d0bf); border-radius: 10px; perspective: 1600px; font: 600 var(--rofl-size, 16px) var(--rofl-font, ui-monospace, 'JetBrains Mono', monospace); color: var(--rofl-ink, #2b2b2b); }
.rofl-pic .stage3 .world { position: absolute; left: 0; top: 0; transform-style: preserve-3d; transform-origin: 0 0; }
.rofl-pic .stage3 .sp, .rofl-pic .stage3 .cl { position: absolute; left: 0; top: 0; transform-style: preserve-3d; }
.rofl-pic .stage3 .in { position: absolute; inset: 0; transform-style: preserve-3d; }
.rofl-pic .stage3 .f { position: absolute; box-sizing: border-box; }
.rofl-pic .stage3 .top { inset: 0; display: flex; align-items: center; justify-content: center; border-radius: 4px; white-space: pre; }
.rofl-pic .stage3 .top i { position: absolute; inset: 0; border-radius: 4px; background: var(--rofl-mark-face, var(--c, var(--rofl-face, #fffdf8))); border: 1.6px solid var(--rofl-mark-ink, var(--rofl-ink, #2b2b2b)); z-index: -1; }
.rofl-pic .stage3 .top span { position: relative; color: var(--rofl-mark-ink, inherit); }
.rofl-pic .stage3 .sp.boxed .top { outline: 2px solid var(--rofl-accent, #d98a3a); outline-offset: 2px; }
.rofl-pic .stage3 .s, .rofl-pic .stage3 .n { left: 0; width: 100%; transform-origin: 0 0; transform: rotateX(-90deg); background: color-mix(in srgb, var(--rofl-mark-face, var(--c, var(--rofl-face, #e8dfcc))) 70%, #5b4e3a); border: 1.2px solid var(--rofl-mark-ink, var(--rofl-ink, #2b2b2b)); }
.rofl-pic .stage3 .s { top: 100%; } .rofl-pic .stage3 .n { top: 0; }
.rofl-pic .stage3 .e, .rofl-pic .stage3 .w { top: 0; height: 100%; transform-origin: 0 0; transform: rotateY(90deg); background: color-mix(in srgb, var(--rofl-mark-face, var(--c, var(--rofl-face, #e8dfcc))) 55%, #5b4e3a); border: 1.2px solid var(--rofl-mark-ink, var(--rofl-ink, #2b2b2b)); }
.rofl-pic .stage3 .e { left: 100%; } .rofl-pic .stage3 .w { left: 0; }
.rofl-pic .stage3 .cl { color: var(--rofl-mute, #8a8070); font-weight: 400; display: flex; align-items: center; justify-content: center; white-space: pre; }
.rofl-pic .stage3 svg.arrows { position: absolute; left: 0; top: 0; overflow: visible; transform: translateZ(1px); }
.rofl-pic .stage3 svg.arrows path { fill: none; stroke-width: 4; stroke-linecap: round; }
.rofl-pic .stage3 svg.arrows path.flowing { stroke-dasharray: 10 8; animation: stage-flow 1s linear infinite; }
@keyframes stage-flow { to { stroke-dashoffset: -18; } }
.rofl-pic .stage3 .say { position: absolute; left: 0; top: 0; transform-style: preserve-3d; }
.rofl-pic .stage3 .say b { display: block; transform: translate(-50%, -100%); white-space: nowrap; font-size: 13px; background: #fde8e6; color: #b3261e; border: 1.6px solid #d6453d; border-radius: 12px; padding: 3px 10px; }
.rofl-pic .stage3 .sp { cursor: pointer; } .rofl-pic .stage3 .sp.kit-lit, .rofl-pic .stage3 .sp.kit-dim { opacity: 1; filter: none; } .rofl-pic .stage3 .sp.kit-lit .top i { box-shadow: 0 0 0 3px var(--rofl-accent, #ffd166); } .rofl-pic .stage3 .sp.kit-dim .f { opacity: .35; } .rofl-pic .stage3 .sp.kit-dim .top span { color: #b5ab99; }
.rofl-pic .stage3 .vname { position: absolute; right: 12px; top: 10px; font: 11px ui-monospace, monospace; letter-spacing: .06em; text-transform: uppercase; color: var(--rofl-mute, #8a8070); }`;

type Timing = { duration: number; delay: number; easing: string };
const EASE = 'cubic-bezier(.65,0,.35,1)';
const animate = (el: Element | null | undefined, from: Keyframe, to: Keyframe, t: Timing) => el?.animate?.([from, to], { ...t, fill: 'backwards' });
/** How a target moves, as the rules resolved it (`motion_of`), the renderer's own values where they say nothing. */
function timing(s: Stage, target: string, turn = 0): Timing {
  const get = (p: string) => s.motion.get(`${target} ${p}`), num = (p: string, d: number) => { const v = Number(get(p)); return Number.isFinite(v) && get(p) !== undefined ? v : d; };
  return { duration: num('duration', MS), delay: num('delay', 0) + turn * num('stagger', 30), easing: get('easing') ?? EASE };
}

export const pictures: Picture[] = [{ kind: 'stage', mount: (el, v) => {
  const doc = el.ownerDocument;
  if (!doc.getElementById('rofl-stage-css')) { const st = doc.createElement('style'); st.id = 'rofl-stage-css'; st.textContent = CSS; doc.head.append(st); }
  if (!charW) { const m = doc.createElement('span'); m.style.cssText = "font: 600 16px ui-monospace, 'JetBrains Mono', monospace; position: absolute; visibility: hidden"; m.textContent = 'x'.repeat(40); doc.body.append(m); charW = m.getBoundingClientRect().width / 40 || 9; m.remove(); }
  const s = stage(v), colourOf = (tags: string[]) => tags.map((t) => v.colours?.[t]).find(Boolean);
  const colour = (m: string) => colourOf(v.marks[m]?.tags ?? []);
  const { looks, cells, mid, scheme } = layout(s, colour);
  el.innerHTML = `<div class="stage3"><div class="vname">${esc(s.view)}</div><div class="world"></div></div>`;
  const box = el.querySelector<HTMLElement>('.stage3')!, world = box.querySelector<HTMLElement>('.world')!;
  const W = box.clientWidth || 900, k = scheme ? 0.95 : Math.min(1.25, (W - 60) / Math.max(mid[2], 1), 400 / Math.max(mid[3], 1));
  const camera = `translate3d(${W / 2}px,${scheme ? 215 : 200}px,0px) scale(${k}) rotateX(${scheme ? TILT : 0}deg) rotateZ(${scheme ? TURN : 0}deg) translate3d(${-mid[0]}px,${-mid[1]}px,0px)`;
  const html: string[] = [];
  s.pieces.forEach((p) => {
    const c = colour(p.m);
    html.push(`<div class="sp${s.boxed.has(p.m) ? ' boxed' : ''}" data-mark="${esc(p.m)}" data-k="${esc(p.m)}"${c ? ` style="--c:${esc(c)}"` : ''}><div class="in"><div class="f s"></div><div class="f n"></div><div class="f e"></div><div class="f w"></div><div class="f top"><i></i><span>${esc(p.text)}</span></div></div></div>`);
  });
  for (const c of cells) html.push(`<div class="cl" data-k="${esc(c.key)}">${esc(c.text)}</div>`);
  // arrows on the floor, between the blocks, curved so that two between the same things part
  const centre = (e: string) => { const b = s.blocks.get(e); return b ? [b[0] * COL + BW / 2, b[1] * ROW + BD / 2] : undefined; };
  const paths = s.arrows.flatMap((a) => {
    const p = centre(a.from), q = centre(a.to);
    if (!p || !q) return [];
    const [dx, dy] = [q[0] - p[0], q[1] - p[1]], len = Math.hypot(dx, dy), [ux, uy] = [dx / len, dy / len], r = Math.min(70, len / 3);
    const [sx, sy, ex, ey] = [p[0] + ux * r, p[1] + uy * r, q[0] - ux * r, q[1] - uy * r], bend = Math.min(60, len * 0.18);
    const [mx, my] = [(sx + ex) / 2 - uy * bend, (sy + ey) / 2 + ux * bend], c = v.colours?.[a.kind] ?? '#2b2b2b';
    return [`<path class="${a.kind === 'flow' ? 'flowing' : ''}" d="M${sx},${sy} Q${mx},${my} ${ex},${ey}" stroke="${esc(c)}" marker-end="url(#stage-head-${esc(a.kind)})"/>`];
  });
  const heads = [...new Set(s.arrows.map((a) => a.kind))].map((kd) => `<marker id="stage-head-${esc(kd)}" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="4" markerHeight="4" orient="auto"><path d="M0,0 L10,5 L0,10 z" fill="${esc(v.colours?.[kd] ?? '#2b2b2b')}" stroke="none"/></marker>`);
  html.push(`<svg class="arrows" data-k="arrows" width="1" height="1"><defs>${heads.join('')}</defs>${paths.join('')}</svg>`);
  // what a mark says: over its block in a scheme, standing up to the eye; over the piece in text
  for (const [m, t] of s.says) {
    const b = s.blocks.get(m), p = looks.get(m) ?? looks.get(s.pieces.find((q) => q.thing === m)?.m ?? '');
    const at = scheme && b ? `translate3d(${b[0] * COL + BW / 2}px,${b[1] * ROW + BD / 2}px,${H + 8}px) rotateZ(${-TURN}deg) rotateX(${-TILT}deg)` : p ? `${tf(p)} rotateZ(0deg) rotateX(0deg)` : '';
    if (at) html.push(`<div class="say" data-k="say ${esc(m)}" style="transform:${at}"><b>${esc(t)}</b></div>`);
  }
  world.innerHTML = html.join('');
  world.style.transform = camera;
  const before = kept.get(s.pieces.map((p) => p.m).join(' '));
  let i = 0;
  for (const e of world.querySelectorAll<HTMLElement>('[data-k]')) {
    const key = e.dataset.k!, l = looks.get(key), was = before?.looks.get(key);
    if (key === 'arrows') { e.style.opacity = scheme ? '1' : '0'; animate(e, { opacity: before?.world.includes(`rotateX(${TILT}deg)`) ? 1 : 0 }, { opacity: scheme ? 1 : 0 }, timing(s, 'arrows')); continue; }
    if (!l) { const t = timing(s, 'says'); animate(e, { opacity: 0 }, { opacity: 1 }, { ...t, delay: t.delay + t.duration * 0.6 }); continue; }
    e.style.transform = tf(l); e.style.width = `${l.w}px`; e.style.height = `${l.h}px`;
    const faces = e.classList.contains('sp') ? [...e.querySelectorAll<HTMLElement>('.top span')] : [e], fill = e.querySelector<HTMLElement>('.top i'), sides = [...e.querySelectorAll<HTMLElement>('.s, .n, .e, .w')];
    for (const f of faces) f.style.opacity = String(l.o);
    for (const f of sides) f.style.opacity = String(l.d && l.o ? 1 : 0);
    if (fill) fill.style.opacity = String(l.fill * l.o);
    for (const f of e.querySelectorAll<HTMLElement>('.s, .n')) f.style.height = `${l.d}px`;
    for (const f of e.querySelectorAll<HTMLElement>('.e, .w')) f.style.width = `${l.d}px`;
    if (!was) continue;
    const t = e.classList.contains('sp') ? timing(s, key, s.order.get(key) ?? i++) : timing(s, l.o > was.o && [...s.motion.keys()].some((k) => k.startsWith('cells_in ')) ? 'cells_in' : 'cells');
    animate(e, { transform: tf(was), width: `${was.w}px`, height: `${was.h}px` }, { transform: tf(l), width: `${l.w}px`, height: `${l.h}px` }, t);
    for (const f of faces) animate(f, { opacity: was.o }, { opacity: l.o }, t);
    for (const f of sides) animate(f, { opacity: was.d && was.o ? 1 : 0 }, { opacity: l.d && l.o ? 1 : 0 }, t);
    if (fill) animate(fill, { opacity: was.fill * was.o }, { opacity: l.fill * l.o }, t);
    for (const f of e.querySelectorAll('.s, .n')) animate(f, { height: `${was.d}px` }, { height: `${l.d}px` }, t);
    for (const f of e.querySelectorAll('.e, .w')) animate(f, { width: `${was.d}px` }, { width: `${l.d}px` }, t);
  }
  if (before) animate(world, { transform: before.world }, { transform: camera }, timing(s, 'camera'));
  kept.set(s.pieces.map((p) => p.m).join(' '), { world: camera, looks });
} }];
