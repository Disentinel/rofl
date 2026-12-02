// One notebook drawn into any page, the workbench without its editor: `mount(el, text)` runs a `.rofl.md` in the page and shows its pictures,
// its screen and, with `answers`, what each line said. What a person does comes back to the notebook as facts and it runs again: a mark picked in a
// picture is `picked(M)` (domains/visual/graph/graph.rofl.md), a button `clicked[A](W)`, a field `filled[A](W, Text)` (notebook/screen.ts). A mark's and a
// row's `why` is the proof of the fact. A notebook that says tours (domains/visual/tour/tour.rofl.md) gets their list and bar above its pictures; the step
// shown is `at_step(T, N)`, its marks lit and its code and notes in panes over the page (workbench/kit.ts). The vocabularies, the code a tour
// shows and ROFL's grammar come from `base`, by default the directory this module is served from, one level up.
import { Bench, esc, said, split, type Cell, type Ran } from './bench.ts';
import { draw, graphLibs } from '../vscode/visual/pictures.ts';
import { clicked, done, filled, type Part } from '../notebook/screen.ts';
import type { View } from '../notebook/draw.ts';
import { caption, codePane, kitStyle, light, markAt, moveStep, notePane, Panes, stepOf, toursOf, tourBar, type PaneSpec, type Tour } from './kit.ts';
import type { Grammar } from './code.ts';

export type Options = { base?: string; answers?: boolean };
export type Embed = {
  /** the notebook replaced, what was done on it kept */
  update(text: string): Promise<Ran>;
  /** facts given beside the notebook, as a datalog cell: the host's own state (a selection, a filter) */
  give(facts: string): Promise<Ran>;
  /** a mark picked, as a click on it does; undefined lets the pick go */
  pick(mark?: string): Promise<Ran>;
  /** a step of a tour shown, as its bar does; undefined leaves the tour */
  go(step?: [string, number]): Promise<Ran>;
  /** the proof of one fact of the last run */
  why(literal: string): string;
  /** the last run */
  readonly ran: Ran | undefined;
};

const CSS = `.rofl-embed { display: grid; gap: 10px; font: 14px/1.45 system-ui, sans-serif; }
.rofl-embed .err { color: #b3261e; } .rofl-embed .note { color: #6b6b6b; font-size: 13px; }
.rofl-embed .screen { display: grid; gap: 8px; } .rofl-embed .screen h2 { margin: 0; font-size: 17px; }
.rofl-embed .ui-card { border: 1px solid #d4d1c8; border-radius: 6px; padding: 7px 11px; } .rofl-embed .ui-card b { display: block; }
.rofl-embed .screen label { display: grid; gap: 3px; font-size: 13px; } .rofl-embed .ui-button { justify-self: start; }
.rofl-embed .rows { list-style: none; margin: 0; padding: 0; } .rofl-embed .rows li { display: flex; gap: 8px; align-items: baseline; }
.rofl-embed .rows .s { flex: 1; } .rofl-embed .why-tree { white-space: pre-wrap; font: 12px/1.4 ui-monospace, monospace; margin: 2px 0 6px; }
.rofl-embed .verdict { font: 600 12px ui-monospace, monospace; margin-left: 8px; } .rofl-embed .verdict.pass { color: #1f8a5a; } .rofl-embed .verdict.fail { color: #b3261e; }
.rofl-embed .picked { outline: 2px solid #2b5fd9; outline-offset: 2px; }
.rofl-embed .tour { display: grid; gap: 8px; } .rofl-embed .tour button { font: 12.5px ui-monospace, monospace; padding: 3px 9px; }
.rofl-embed .kit-narrative { border-left: 3px solid #d9a400; padding: 4px 10px; } .rofl-embed .kit-tours button.on { border-color: #c08a00; color: #c08a00; }`;

const PICKED = /^picked\(/;

export async function mount(el: HTMLElement, text: string, opts: Options = {}): Promise<Embed> {
  const base = opts.base ?? new URL('../', import.meta.url).href;
  const bench = new Bench((p) => fetch(new URL(p, base)).then((r) => { if (!r.ok) throw new Error(`${p}: ${r.status}`); return r.text(); }));
  const doc = el.ownerDocument;
  kitStyle(doc);
  if (!doc.getElementById('rofl-embed-css')) { const s = doc.createElement('style'); s.id = 'rofl-embed-css'; s.textContent = CSS; doc.head.append(s); }
  el.classList.add('rofl-embed');
  let cells: Cell[] = [], events: string[] = [], given = '', ran: Ran | undefined, typed = new Map<string, string>();
  let step: [string, number] | undefined, tours: Tour[] = [], panes: Panes | undefined, grammar: Promise<Grammar> | undefined;
  const fetched = new Map<string, Promise<string>>();
  const source = (f: string) => fetched.get(f) ?? fetched.set(f, fetch(new URL(f, base)).then((r) => r.ok ? r.text() : '')).get(f)!;
  const load = (t: string) => { cells = split(t).map((c, i) => ({ id: `c${i}`, ...c })); };
  const hooks = {
    libs: () => graphLibs(doc),
    why: (literal: string, into: HTMLElement) => { into.textContent = bench.why(literal); },
    pick: (mark: string) => void pick(mark),
    showAs: ['Full screen', 'the picture over the whole page'] as [string, string],
  };
  async function run(): Promise<Ran> {
    const state = [given, step ? `at_step(${step[0]}, ${step[1]}).` : ''].join('\n');
    const extra: Cell[] = state.trim() ? [{ id: 'given', kind: 'datalog', text: state }] : [];
    ran = await bench.run([...cells, ...extra], undefined, events);
    await paint(ran);
    return ran;
  }
  async function paint(r: Ran) {
    const views: View[] = [];
    const parts = [...r.byCell.values()].map((s) => opts.answers ? said(s, views) : picturesOf(s, views)).join('');
    const q = (lit: string) => bench.query(lit) ?? [];
    tours = toursOf(q);
    el.innerHTML = [...r.head.errors.map((e) => `<div class="err">${esc(e)}</div>`), tours.length ? `<div class="tour">${tourBar(tours, step)}</div>` : '', screen(r.screen), parts].join('');
    for (const b of el.querySelectorAll<HTMLButtonElement>('.tour button')) b.onclick = () => {
      const t = tours.find((x) => x.t === b.dataset.tour);
      void go(t ? [t.t, t.steps[0].n] : moveStep(tours, step, Number(b.dataset.step)));
    };
    wire(r.screen);
    for (const b of el.querySelectorAll<HTMLButtonElement>('button.why')) b.onclick = () => {
      const next = b.closest('li')?.nextElementSibling;
      if (next?.classList.contains('why-row')) { next.remove(); return; }
      const li = doc.createElement('li'); li.className = 'why-row'; li.innerHTML = `<pre class="why-tree">${esc(bench.why(b.dataset.why!))}</pre>`; b.closest('li')!.after(li);
    };
    await Promise.all([...el.querySelectorAll<HTMLElement>('.pic[data-view]')].map((p) => draw(p, views[Number(p.dataset.view)], hooks)));
    const cap = caption(tours, step), under = el.querySelector<HTMLElement>('.pic .stage') ?? el.querySelector<HTMLElement>('.pic');
    if (cap && under) { under.style.position = 'relative'; under.insertAdjacentHTML('beforeend', cap); }
    const now = events.find((e) => PICKED.test(e));
    if (now) for (const m of el.querySelectorAll<HTMLElement>(`[data-mark="${CSS_ESC(now.slice(7, -2))}"]`)) m.classList.add('picked');
    await showStep(q);
  }
  // the step shown: its marks lit, its code and its notes in panes, each with a line to the mark it is about
  async function showStep(q: (lit: string) => Record<string, string>[]) {
    const s = step ? stepOf(q, step) : undefined;
    light(el, s?.lights ?? new Set());
    if (!s && !panes) return;
    panes ??= new Panes(doc);
    if (!s) { panes.show([]); return; }
    grammar ??= fetch(new URL('vscode/rofl.tmLanguage.json', base)).then((r) => r.ok ? r.json() : { patterns: [] });
    const g = await grammar, to = (title: string, own?: string) => { const m = s.points.find((p) => p.title === title)?.mark ?? own; return m ? markAt(el, m) : undefined; };
    const specs: PaneSpec[] = [...await Promise.all(s.code.map((c) => codePane(c.f, c.anchor, c.lines, source, g, c.corner, to(c.f)))),
      ...s.notes.map((n) => notePane(n.title, n.text, n.corner, to(n.title)))];
    panes.show(specs);
  }
  function go(to?: [string, number]): Promise<Ran> { step = to; return run(); }
  for (const e of ['scroll', 'resize']) doc.defaultView?.addEventListener(e, () => panes?.links(), { passive: true, capture: true });
  function screen(ps: Part[]): string {
    if (!ps.length) return '';
    const slot = (p: Part, k: string) => esc(p.slots[k] ?? Object.values(p.slots)[0] ?? '');
    return `<div class="screen">${ps.map((p, i) => p.kind === 'heading' ? `<h2>${slot(p, 'text')}</h2>`
      : p.kind === 'card' ? `<div class="ui-card"><b>${slot(p, 'title')}</b>${esc(p.slots.body ?? '')}</div>`
      : p.kind === 'button' ? `<button type="button" class="ui-button" data-part="${i}">${slot(p, 'label')}</button>`
      : p.kind === 'field' ? `<label>${slot(p, 'label')}<input data-part="${i}" value="${esc(typed.get(p.key) ?? '')}"></label>`
      : `<div>${esc(Object.values(p.slots).join(' '))}</div>`).join('')}</div>`;
  }
  function wire(ps: Part[]) {
    const at = (t: HTMLElement) => ps[Number(t.dataset.part)];
    for (const b of el.querySelectorAll<HTMLButtonElement>('.screen button[data-part]')) b.onclick = () => { events = done(events, clicked(at(b))); void run(); };
    for (const f of el.querySelectorAll<HTMLInputElement>('.screen input[data-part]')) f.onchange = () => { const p = at(f); typed.set(p.key, f.value); events = done(events, filled(p, f.value)); void run(); };
  }
  function pick(mark?: string): Promise<Ran> {
    const was = events.find((e) => PICKED.test(e)), fact = mark === undefined ? undefined : `picked(${mark}).`;
    events = events.filter((e) => !PICKED.test(e));
    if (fact && fact !== was) events.push(fact);
    return run();
  }
  // a tour told in captions is walked by the arrow keys too, as a film is
  doc.addEventListener('keydown', (e) => {
    const t = tours.find((x) => x.t === step?.[0]);
    if (!t?.captions || !['ArrowLeft', 'ArrowRight'].includes(e.key) || (e.target as Element)?.closest?.('input, textarea, [contenteditable]')) return;
    const to = moveStep(tours, step, e.key === 'ArrowRight' ? 1 : -1);
    if (to && to[1] !== step![1]) { e.preventDefault(); void go(to); }
  });
  load(text);
  await run();
  return {
    update: (t) => { load(t); return run(); },
    give: (facts) => { given = facts; return run(); },
    pick,
    go,
    why: (literal) => bench.why(literal),
    get ran() { return ran; },
  };
}

/** A cell's pictures alone, and a failing never's rows, which are the point of a picture that shows them. */
function picturesOf(s: { errors: string[]; lines: { view?: View; verdict: string; kind: string }[] }, views: View[]): string {
  const errs = s.errors.map((e) => `<div class="err">${esc(e)}</div>`);
  const pics = s.lines.filter((l) => l.view).map((l) => { views.push(l.view!); return `<div class="pic" data-view="${views.length - 1}"></div>`; });
  return [...errs, ...pics].join('');
}

const CSS_ESC = (s: string) => s.replace(/["\\]/g, '\\$&');
