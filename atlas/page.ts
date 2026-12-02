// The atlas page: a notebook's map drawn as hexagons, its panels, its narrative and its tours, in the words of domains/visual/atlas/atlas.rofl.md. The page keeps
// two facts of its own, what is picked and which step of which tour is shown; it gives them to the notebook, runs it in the page and draws
// whatever the run concluded. Nothing else on it is decided here: what is lit, in focus, listed, counted and said is the notebook's.
import { Bench, esc, split, type Cell } from '../workbench/bench.ts';
import type { Ground } from './layout.ts';
import type { Grammar } from '../workbench/code.ts';
import { answer, ASK_CELL, askFacts, claudeAgent, codePane, notePane, Panes, stepOf, type AskHook, type Asked } from '../workbench/kit.ts';

type Row = Record<string, string>;
type Place = { m: string; r: string; d: string; x: number; y: number };

const S = 9, W = Math.sqrt(3) * S;   // a hexagon's radius and width, pointy top
const PALETTE = ['#3E7BFA', '#E8743B', '#19A979', '#ED4A7B', '#945ECF', '#13A4B4', '#D6BB2E', '#6C8893', '#EE6868', '#2F6497', '#B3A06B', '#5FB55F', '#C0619D', '#8D6E4D'];
const ROUTE: Record<string, string> = { uses: '#7FA6D9', impact: '#FF5A6E', mentions: '#9CC9C0', tour: '#FFD166' };

const $ = <T extends Element = HTMLElement>(id: string) => document.getElementById(id) as unknown as T;
const unq = (v: string) => /^"(?:[^"\\]|\\.)*"$/.test(v) ? JSON.parse(v) as string : v;
const num = (v: string) => Number.isFinite(Number(v)) ? Number(v) : NaN;

const bench = new Bench((p) => fetch(p).then((r) => { if (!r.ok) throw new Error(`${p}: ${r.status}`); return r.text(); }));
const [model, facts, plates] = await Promise.all(['atlas.rofl.md', 'repo.rofl', 'ground.json'].map((p) => fetch(p).then((r) => r.text())));
const ground = JSON.parse(plates) as Ground;
const roflGrammar = await fetch('code/rofl.tmLanguage.json').then((r) => r.json()) as Grammar;
const code = new Map<string, Promise<string>>();
const source = (f: string) => code.get(f) ?? code.set(f, fetch(`code/${f}`).then((r) => r.ok ? r.text() : '')).get(f)!;
// what the page reads that no cell of the notebook asks for: the questions' intents and who answers them
const cells: Cell[] = [...split(model).map((c, i) => ({ id: `c${i}`, ...c })), { id: 'facts', kind: 'datalog', text: facts },
  { id: 'page asks', kind: 'rofl', text: ASK_CELL }];
let picked: string | undefined, step: [string, number] | undefined;
/** The questions asked so far, each a fact the notebook reads (domains/visual/ask), the facts an agent answered with, and the agent. */
const asks: Asked[] = [], answers = new Map<string, string>();
let agent: AskHook | undefined;
let places = new Map<string, Place>(), view = [0, 0, 1, 1], tours: { t: string; title: string; steps: { n: number; title: string }[] }[] = [];

const q = (lit: string): Row[] => bench.query(lit) ?? [];

async function run() {
  $('busy').hidden = false;
  const state = [picked && `picked(${picked}).`, step && `at_step(${step[0]}, ${step[1]}).`, ...asks.flatMap(askFacts), ...answers.values()].filter(Boolean).join('\n');
  const t = performance.now();
  const r = await bench.run(state ? [...cells, { id: 'state', kind: 'datalog', text: state }] : cells);
  $('busy').hidden = true;
  $('ms').textContent = `ran in ${Math.round(performance.now() - t)} ms, in this page`;
  $('errors').innerHTML = [...r.head.errors, ...[...r.byCell.values()].flatMap((c) => c.errors)].map((e) => `<div>${esc(e)}</div>`).join('');
  const fails = [...r.byCell.values()].flatMap((c) => c.lines).filter((l) => l.verdict === 'fails');
  $('checks').innerHTML = fails.map((l) => `<div class="fail">✗ ${esc(l.text)}: ${l.answers.slice(0, 3).map((a) => esc(a.sentence)).join('; ')}</div>`).join('');
  if (!places.size) layout();
  paint();
  return fails;
}


// ------------------------------------------------------------ the map's ground, computed when the page was built (atlas/layout.rofl, atlas/layout.ts)
function layout() {
  const district = new Map(q('district(M, D)').map((r) => [r.M, unq(r.D)]));
  for (const [p, [x, y]] of Object.entries(ground.at)) {
    const m = JSON.stringify(p), [px, py] = xy(x, y), r = p.includes('/') ? p.slice(0, p.indexOf('/')) : '.';
    places.set(m, { m, r, d: district.get(m) ?? '', x: px, y: py }); cell.set(`${x},${y}`, m); region.set(`${x},${y}`, ground.regions.indexOf(r));
  }
  // one path a plate, and one for every border between plates: some thirty elements however many files
  const ds = ground.regions.map(() => [] as string[]), border: string[] = [];
  for (const [k, i] of region) {
    const [x, y] = k.split(',').map(Number), [cx, cy] = xy(x, y);
    ds[i].push(hexPath(cx, cy));
    for (const [dx, dy] of [[1, 0], ...(y % 2 ? [[1, 1], [0, 1]] : [[0, 1], [-1, 1]])]) {
      const o = region.get(`${x + dx},${y + dy}`);
      if (o === undefined || o === i) continue;
      const [ox, oy] = xy(x + dx, y + dy), mx = (cx + ox) / 2, my = (cy + oy) / 2, n = Math.hypot(ox - cx, oy - cy), vx = (oy - cy) / n * S * 0.55, vy = -(ox - cx) / n * S * 0.55;
      border.push(`M${(mx - vx).toFixed(1)} ${(my - vy).toFixed(1)}L${(mx + vx).toFixed(1)} ${(my + vy).toFixed(1)}`);
    }
  }
  const mid = (ps: { x: number; y: number }[]) => [ps.reduce((s, p) => s + p.x, 0) / ps.length, ps.reduce((s, p) => s + p.y, 0) / ps.length];
  const all = [...places.values()];
  const labels = ground.regions.map((r) => {
    const ps = all.filter((p) => p.r === r); if (!ps.length) return '';
    const [mx, my] = mid(ps), name = `${r === '.' ? 'the root' : r} · ${ps.length}`;
    return `<text class="region" data-s="${Math.min(22, Math.max(9, Math.sqrt(ps.length) * 2.2)).toFixed(1)}" x="${mx.toFixed(1)}" y="${my.toFixed(1)}">${esc(name)}</text>`;
  });
  const byD = new Map<string, Place[]>();
  for (const p of all) if (p.d !== '.') (byD.get(`${p.r}/${p.d}`) ?? byD.set(`${p.r}/${p.d}`, []).get(`${p.r}/${p.d}`)!).push(p);
  const districts = [...byD.entries()].filter(([, ps]) => ps.length >= 12).map(([k, ps]) => { const [mx, my] = mid(ps); return `<text class="district" data-s="9" x="${mx.toFixed(1)}" y="${(my + 3).toFixed(1)}">${esc(k.slice(k.indexOf('/') + 1))}</text>`; });
  const axes = ground.axes.map((a) => `<text class="axis" data-s="16" x="${(a.x * W).toFixed(1)}" y="${(a.y / 0.866 * S * 1.5).toFixed(1)}">${esc(a.a)}</text>`);
  const svg = $<SVGSVGElement>('map');
  svg.innerHTML = `<g id="ground">${ds.map((d, i) => `<path d="${d.join('')}" fill="${PALETTE[i % PALETTE.length]}"/>`).join('')}<path id="borders" d="${border.join('')}"/></g><g id="lit"></g><g id="routes"></g><g id="labels">${axes.join('')}${labels.join('')}${districts.join('')}<g id="names"></g></g>`;
  const w = (ground.cols + 0.5) * W, h = ground.rows * S * 1.5;
  home = [-2 * S, -2 * S, w + 4 * S, h + 4 * S];
  view = home; show();
}
const xy = (x: number, y: number) => [(x + (y % 2) * 0.5) * W, y * S * 1.5];
const hexPath = (cx: number, cy: number) => `M${[0, 1, 2, 3, 4, 5].map((k) => { const a = Math.PI / 180 * (60 * k - 30); return `${(cx + S * 0.92 * Math.cos(a)).toFixed(1)} ${(cy + S * 0.92 * Math.sin(a)).toFixed(1)}`; }).join('L')}Z`;
const cell = new Map<string, string>(), region = new Map<string, number>();
/** the file under a point of the map: the nearest cell centre */
function under(px: number, py: number): string | undefined {
  const y0 = Math.round(py / (S * 1.5));
  let best: string | undefined, bd = Infinity;
  for (const y of [y0 - 1, y0, y0 + 1]) for (const x of [Math.floor(px / W - (y % 2) * 0.5), Math.ceil(px / W - (y % 2) * 0.5)]) {
    const [cx, cy] = xy(x, y), d = (cx - px) ** 2 + (cy - py) ** 2, m = cell.get(`${x},${y}`);
    if (m && d < bd && d < S * S) { bd = d; best = m; }
  }
  return best;
}
/** The view set, its labels kept one size on the screen however far it zooms. */
function show() {
  if (!(view[2] > 0 && view[3] > 0)) return;
  const svg = $<SVGSVGElement>('map'), k = Math.min(1, view[2] / home[2]);
  svg.setAttribute('viewBox', view.join(' '));
  for (const t of svg.querySelectorAll<SVGTextElement>('#labels text')) t.style.fontSize = `${Number(t.dataset.s) * Math.max(k, 0.12)}px`;
  if (typeof panes !== 'undefined' && panes.count) panes.links();
}
let home = [0, 0, 1, 1], verbs: Row[] = [];

// ------------------------------------------------------------ what the run concluded, drawn
function paint() {
  const lit = new Set(q('lit(M)').map((r) => r.M)), focus = q('focus(M)').map((r) => r.M).filter((m) => places.has(m));
  const svg = $<SVGSVGElement>('map');
  svg.classList.toggle('some-lit', lit.size > 0);
  $('lit').innerHTML = [...lit].flatMap((m) => { const p = places.get(m); return p ? [`<path class="${m === picked ? 'picked' : ''}" d="${hexPath(p.x, p.y)}" fill="${PALETTE[ground.regions.indexOf(p.r) % PALETTE.length]}"/>`] : []; }).join('');
  // routes as arrows, one marker per kind; what each says is read on hover and in the legend
  const routes = q('route(A, B, K)'), kinds = [...new Set(routes.map((r) => unq(r.K)))];
  verbs = q('route_verb(A, B, S)');
  $('routes').innerHTML = `<defs>${kinds.map((k) => `<marker id="arrow-${k}" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="5" markerHeight="5" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="${ROUTE[k] ?? '#ccc'}"/></marker>`).join('')}</defs>`
    + routes.flatMap((r) => {
      const a = places.get(r.A), b = places.get(r.B); if (!a || !b) return [];
      const k = unq(r.K), d = Math.hypot(b.x - a.x, b.y - a.y), mx = (a.x + b.x) / 2, my = (a.y + b.y) / 2 - d * 0.18;
      // the arrow stops at the rim of the hexagon it points at
      const ex = b.x - (b.x - mx) / Math.hypot(b.x - mx, b.y - my) * S * 0.8, ey = b.y - (b.y - my) / Math.hypot(b.x - mx, b.y - my) * S * 0.8;
      return [`<path d="M${a.x},${a.y} Q${mx},${my} ${ex},${ey}" stroke="${ROUTE[k] ?? '#ccc'}" marker-end="url(#arrow-${k})"/>`];
    }).join('');
  const legend = q('route_kind(K, S)').filter((r) => kinds.includes(unq(r.K)));
  $('legend').hidden = !legend.length;
  $('legend').innerHTML = legend.map((r) => `<span><i style="background:${ROUTE[unq(r.K)] ?? '#ccc'}"></i>${esc(unq(r.S))}</span>`).join('');
  // a few lit places say their names
  $('names').innerHTML = lit.size > 0 && lit.size <= 12 ? [...lit].flatMap((m) => { const p = places.get(m); return p ? [`<text data-s="11" x="${p.x}" y="${p.y - S - 3}">${esc(unq(m).split('/').pop()!)}</text>`] : []; }).join('') : '';
  fly(focus.length ? bounds(focus.map((m) => places.get(m)!)) : home);
  // the panels, by zone
  const panels = q('panel(P, Z, S)'), rows = q('panel_row(P, I, S, V)'), items = q('panel_item(P, I, M, S)');
  for (const zone of ['left', 'right']) {
    $(`${zone}-panels`).innerHTML = panels.filter((p) => unq(p.Z) === zone).map((p) => {
      const rs = rows.filter((r) => r.P === p.P).sort((a, b) => num(a.I) - num(b.I) || a.I.localeCompare(b.I));
      const is = items.filter((r) => r.P === p.P).sort((a, b) => num(a.I) - num(b.I) || a.I.localeCompare(b.I));
      return `<section class="panel"><h3>${esc(unq(p.S))}</h3>`
        + (rs.length ? `<dl>${rs.map((r) => `<div class="row" data-why="${esc(`panel_row(${r.P}, ${r.I}, ${r.S}, ${r.V})`)}" title="why this number"><dt>${esc(unq(r.S))}</dt><dd>${esc(unq(r.V))}</dd></div>`).join('')}</dl>` : '')
        + (is.length ? `<ul>${is.slice(0, 40).map((r) => `<li data-pick="${esc(r.M)}">${esc(unq(r.S))}</li>`).join('')}${is.length > 40 ? `<li class="more">and ${is.length - 40} more</li>` : ''}</ul>` : '')
        + '</section>';
    }).join('');
  }
  const n = q('narrative(T, S)')[0];
  $('narrative').innerHTML = n ? `<b>${esc(unq(n.T))}</b> ${esc(unq(n.S))}` : '';
  paintTours();
  void paintPanes();
}

function paintTours() {
  tours = q('tour(T, S)').map((r) => ({ t: r.T, title: unq(r.S), steps: q(`tour_step(${r.T}, N, S, X)`).map((s) => ({ n: num(s.N), title: unq(s.S) })).sort((a, b) => a.n - b.n) }));
  $('tours').innerHTML = tours.map((t) => `<li class="${step?.[0] === t.t ? 'on' : ''}" data-tour="${esc(t.t)}">${esc(t.title)} <span class="mute">${t.steps.length} steps</span></li>`).join('');
  const t = tours.find((x) => x.t === step?.[0]), k = t ? t.steps.findIndex((s) => s.n === step![1]) : -1;
  $('tourbar').hidden = !t;
  if (t) $('tourpos').innerHTML = `${esc(t.title)} · step ${k + 1} of ${t.steps.length}: <b>${esc(t.steps[k]?.title ?? '')}</b>`;
  ($('prev') as HTMLButtonElement).disabled = k <= 0;
  ($('next') as HTMLButtonElement).disabled = !t || k >= t.steps.length - 1;
}

// ------------------------------------------------------------ panes: what a step shows beside the map, each pointing at its file or mark
const panes = new Panes(document);
let paneRun = 0;
async function paintPanes() {
  const id = ++paneRun;
  if (!step) { panes.show([]); return; }
  const s = stepOf(q, step), svg = $<SVGSVGElement>('map');
  const toward = (m: string | undefined) => () => { const p = m && places.get(m), k = svg.getScreenCTM(); return p && k ? new DOMPoint(p.x, p.y).matrixTransform(k) : undefined; };
  const point = (title: string) => s.points.find((x) => x.title === title)?.mark;
  const specs = [...await Promise.all(s.code.map((c) => codePane(c.f, c.anchor, c.lines, source, roflGrammar, c.corner, toward(point(c.f) ?? JSON.stringify(c.f))))),
    ...s.notes.map((n) => notePane(n.title, n.text, n.corner, toward(point(n.title))))];
  if (id === paneRun) panes.show(specs);
}

// ------------------------------------------------------------ the camera
const bounds = (ps: Place[]) => {
  const xs = ps.map((p) => p.x), ys = ps.map((p) => p.y), w = Math.max(...xs) - Math.min(...xs), h = Math.max(...ys) - Math.min(...ys);
  const pad = Math.max(150, Math.max(w, h) * 0.08);
  return [Math.min(...xs) - pad, Math.min(...ys) - pad, w + 2 * pad, h + 2 * pad];
};
let anim = 0;
function fly(to: number[]) {
  const svg = $<SVGSVGElement>('map'), r = svg.getBoundingClientRect(), wide = r.width > 900;
  // the target fitted into the part of the screen the panels leave free, so nothing lands under them
  const [l, rt, t, b] = wide ? [320, step && (q(`step_code(${step[0]}, ${step[1]}, F, A, L)`).length || q(`step_note(${step[0]}, ${step[1]}, S, X)`).length) ? 560 : 350, 20, 150] : [10, 10, 60, 160], fw = Math.max(100, r.width - l - rt), fh = Math.max(100, r.height - t - b);
  const [x, y, w, h] = to, k = Math.max(w / fw, h / fh);
  const target = [x - l * k - (fw * k - w) / 2, y - t * k - (fh * k - h) / 2, r.width * k, r.height * k];
  const from = [...view], t0 = performance.now(), id = ++anim;
  const frame = (now: number) => {
    if (id !== anim) return;
    const k = Math.min(1, (now - t0) / 700), e = k < 0.5 ? 2 * k * k : 1 - (-2 * k + 2) ** 2 / 2;
    view = from.map((v, i) => v + (target[i] - v) * e); show();
    if (k < 1) requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}

// ------------------------------------------------------------ what a person does
const pick = (m: string | undefined) => { picked = m === picked ? undefined : m; void run(); };
const go = (t: string, n: number) => { step = [t, n]; picked = undefined; void run(); };

/** The region under a point of the map, as the mark a question is asked about: `"notebook/"`, or `all` off the plates. */
function regionAt(e: MouseEvent): string {
  const svg = $<SVGSVGElement>('map'), p = new DOMPoint(e.clientX, e.clientY).matrixTransform(svg.getScreenCTM()!.inverse()), y = Math.round(p.y / (S * 1.5)), x = Math.round(p.x / W - (y % 2) * 0.5), i = region.get(`${x},${y}`);
  return i === undefined ? 'all' : JSON.stringify(`${ground.regions[i]}/`);
}
const at = (e: MouseEvent) => { const svg = $<SVGSVGElement>('map'), pt = new DOMPoint(e.clientX, e.clientY).matrixTransform(svg.getScreenCTM()!.inverse()); return under(pt.x, pt.y); };
$('map').addEventListener('click', (e) => { if (moved > 3) return; const m = at(e); if (m) pick(m); else openAsk(regionAt(e)); });
$('map').addEventListener('mousemove', (e) => {
  const m = at(e), tip = $('tip');
  tip.hidden = !m; $('map').style.cursor = m ? 'pointer' : '';
  if (!m) return;
  // a place on a route says what the route means, in the notebook's verbs
  const name = unq, says = verbs.filter((r) => r.A === m || r.B === m).slice(0, 8).map((r) => `${name(r.A)} ${unq(r.S)} ${name(r.B)}`);
  tip.innerHTML = [`<b>${esc(unq(m))}</b>`, ...says.map(esc)].join('<br>'); tip.style.left = `${e.clientX + 12}px`; tip.style.top = `${e.clientY + 12}px`;
});
document.addEventListener('click', (e) => {
  const t = e.target as HTMLElement;
  const p = t.closest<HTMLElement>('[data-pick]'); if (p) { pick(p.dataset.pick); return; }
  const tour = t.closest<HTMLElement>('[data-tour]'); if (tour) { const x = tours.find((y) => y.t === tour.dataset.tour)!; go(x.t, x.steps[0].n); return; }
  const w = t.closest<HTMLElement>('[data-why]'); if (w) { const open = w.nextElementSibling?.classList.contains('why'); w.parentElement!.querySelectorAll('.why').forEach((x) => x.remove()); if (!open) w.insertAdjacentHTML('afterend', `<pre class="why">${esc(bench.why(w.dataset.why!))}</pre>`); }
});
$('prev').addEventListener('click', () => move(-1));
$('next').addEventListener('click', () => move(1));
$('leave').addEventListener('click', () => { step = undefined; void run(); });
function move(d: number) { const t = tours.find((x) => x.t === step?.[0]); if (!t) return; const k = t.steps.findIndex((s) => s.n === step![1]) + d; if (t.steps[k]) go(t.t, t.steps[k].n); }
document.addEventListener('keydown', (e) => {
  if (['INPUT', 'TEXTAREA'].includes((e.target as HTMLElement).tagName) || $<HTMLDialogElement>('ask').open) return;
  if (e.key === 'Escape') { picked = undefined; step = undefined; void run(); }
  if (e.key === 'ArrowRight' && step) move(1);
  if (e.key === 'ArrowLeft' && step) move(-1);
});
$<HTMLInputElement>('find').addEventListener('change', (e) => {
  const v = (e.target as HTMLInputElement).value.trim().toLowerCase(); if (!v) return;
  const hit = [...places.keys()].find((m) => unq(m).toLowerCase() === v) ?? [...places.keys()].find((m) => unq(m).toLowerCase().includes(v));
  if (hit) { picked = undefined; pick(hit); }
});

// pan and zoom: a wheel zooms round the pointer, a drag pans
let drag = false, moved = 0;
const map = $<SVGSVGElement>('map');
map.addEventListener('wheel', (e) => {
  e.preventDefault(); anim++;
  const r = map.getBoundingClientRect(), k = Math.exp(e.deltaY * 0.0015), px = view[0] + (e.clientX - r.left) / r.width * view[2], py = view[1] + (e.clientY - r.top) / r.height * view[3];
  view = [px - (px - view[0]) * k, py - (py - view[1]) * k, view[2] * k, view[3] * k]; show();
}, { passive: false });
map.addEventListener('pointerdown', () => { drag = true; moved = 0; });
addEventListener('pointerup', () => { drag = false; });
addEventListener('pointermove', (e) => {
  if (!drag) return; anim++; moved += Math.abs(e.movementX) + Math.abs(e.movementY);
  const r = map.getBoundingClientRect(); view = [view[0] - e.movementX / r.width * view[2], view[1] - e.movementY / r.height * view[3], view[2], view[3]]; show();
});

// ------------------------------------------------------------ a question: a fact the notebook reads; one it does not answer goes to the agent
const name = (m: string) => m === 'all' ? 'the whole tree' : unq(m);
function openAsk(about = picked ?? 'all') {
  const d = $<HTMLDialogElement>('ask');
  d.dataset.about = about; $('ask-about').textContent = name(about); $('ask-status').textContent = agent ? '' : 'No agent here: only questions the notebook answers from its own facts (what a change touches, what uses it, what it uses).';
  $<HTMLTextAreaElement>('ask-text').value = ''; d.showModal(); $('ask-text').focus();
}
async function ask(about: string, text: string) {
  const a: Asked = { q: `q${asks.length + 1}`, about, text }; asks.push(a);
  const first = await answer(a, { run, q, agent, context, say: (x) => { $('ask-status').textContent = x; }, answers });
  if (first === undefined) return false;
  go(a.q, first); return true;
}
/** What the agent is told of the mark: its region, what it uses and what uses it, or the files of a region, or the regions of the tree. */
function context(about: string): string {
  const lines = (rs: Row[], f: (r: Row) => string, n: number) => rs.slice(0, n).map(f).join('\n');
  if (places.has(about)) return [`file ${unq(about)}`, 'it uses:', lines(q(`uses(${about}, G, H)`), (r) => unq(r.G), 60), 'used by:', lines(q(`uses(F, ${about}, H)`), (r) => unq(r.F), 60)].join('\n');
  if (about !== 'all') { const pre = unq(about), files = [...places.keys()].filter((m) => unq(m).startsWith(pre)); return [`region ${unq(about).replace(/\/$/, '')}, which lights all its files; its ${files.length} files:`, lines(files.map((m) => ({ m })), (r) => unq(r.m), 250)].join('\n'); }
  const used = new Map<string, number>(); for (const r of q('uses(F, G, H)')) used.set(r.G, (used.get(r.G) ?? 0) + 1);
  const by = new Map<string, string[]>(); for (const p of places.values()) by.set(p.r, [...by.get(p.r) ?? [], p.m]);
  return ['The marks are the regions, each lighting all its files, and the files, each written as its path. The regions, with how many files each holds and the files most used in it:',
    ...[...by].map(([r, ms]) => `${unq(r)} (${ms.length}): ${ms.sort((x, y) => (used.get(y) ?? 0) - (used.get(x) ?? 0)).slice(0, 8).map(unq).join(', ')}`),
    'Tours there are already:', ...q('tour(T, S)').map((r) => unq(r.S))].join('\n');
}
$('ask-form').addEventListener('submit', async (e) => {
  e.preventDefault();
  const d = $<HTMLDialogElement>('ask'), text = $<HTMLTextAreaElement>('ask-text').value.trim(); if (!text) return;
  const btn = $<HTMLButtonElement>('ask-go'); btn.disabled = true;
  try { if (await ask(d.dataset.about!, text)) d.close(); } finally { btn.disabled = false; }
});
$('ask-cancel').addEventListener('click', () => $<HTMLDialogElement>('ask').close());
$('ask-open').addEventListener('click', () => openAsk());

await run();
(window as unknown as { atlas: unknown }).atlas = { pick, go, ask, query: q, ready: true, set agent(h: AskHook | undefined) { agent = h; } };
void claudeAgent((m) => JSON.stringify(m)).then((h) => { agent ??= h; });
