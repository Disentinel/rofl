// One notebook drawn into any page, the workbench without its editor: `mount(el, text)` runs a `.rofl.md` in the page and shows its pictures,
// its screen and, with `answers`, what each line said. What a person does comes back to the notebook as facts and it runs again: a mark picked in a
// picture is `picked(M)` (visual/graph.rofl.md), a button `clicked[A](W)`, a field `filled[A](W, Text)` (notebook/screen.ts). A mark's and a
// row's `why` is the proof of the fact. The vocabularies come from `base`, by default the directory this module is served from, one level up.
import { Bench, esc, said, split, type Cell, type Ran } from './bench.ts';
import { draw, graphLibs } from '../vscode/visual/pictures.ts';
import { clicked, done, filled, type Part } from '../notebook/screen.ts';
import type { View } from '../notebook/draw.ts';

export type Options = { base?: string; answers?: boolean };
export type Embed = {
  /** the notebook replaced, what was done on it kept */
  update(text: string): Promise<Ran>;
  /** facts given beside the notebook, as a datalog cell: the host's own state (a selection, a filter) */
  give(facts: string): Promise<Ran>;
  /** a mark picked, as a click on it does; undefined lets the pick go */
  pick(mark?: string): Promise<Ran>;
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
.rofl-embed .picked { outline: 2px solid #2b5fd9; outline-offset: 2px; }`;

const PICKED = /^picked\(/;

export async function mount(el: HTMLElement, text: string, opts: Options = {}): Promise<Embed> {
  const base = opts.base ?? new URL('../', import.meta.url).href;
  const bench = new Bench((p) => fetch(new URL(p, base)).then((r) => { if (!r.ok) throw new Error(`${p}: ${r.status}`); return r.text(); }));
  const doc = el.ownerDocument;
  if (!doc.getElementById('rofl-embed-css')) { const s = doc.createElement('style'); s.id = 'rofl-embed-css'; s.textContent = CSS; doc.head.append(s); }
  el.classList.add('rofl-embed');
  let cells: Cell[] = [], events: string[] = [], given = '', ran: Ran | undefined, typed = new Map<string, string>();
  const load = (t: string) => { cells = split(t).map((c, i) => ({ id: `c${i}`, ...c })); };
  const hooks = {
    libs: () => graphLibs(doc),
    why: (literal: string, into: HTMLElement) => { into.textContent = bench.why(literal); },
    pick: (mark: string) => void pick(mark),
    showAs: ['Full screen', 'the picture over the whole page'] as [string, string],
  };
  async function run(): Promise<Ran> {
    const extra: Cell[] = given.trim() ? [{ id: 'given', kind: 'datalog', text: given }] : [];
    ran = await bench.run([...cells, ...extra], undefined, events);
    await paint(ran);
    return ran;
  }
  async function paint(r: Ran) {
    const views: View[] = [];
    const parts = [...r.byCell.values()].map((s) => opts.answers ? said(s, views) : picturesOf(s, views)).join('');
    el.innerHTML = [...r.head.errors.map((e) => `<div class="err">${esc(e)}</div>`), screen(r.screen), parts].join('');
    wire(r.screen);
    for (const b of el.querySelectorAll<HTMLButtonElement>('button.why')) b.onclick = () => {
      const next = b.closest('li')?.nextElementSibling;
      if (next?.classList.contains('why-row')) { next.remove(); return; }
      const li = doc.createElement('li'); li.className = 'why-row'; li.innerHTML = `<pre class="why-tree">${esc(bench.why(b.dataset.why!))}</pre>`; b.closest('li')!.after(li);
    };
    await Promise.all([...el.querySelectorAll<HTMLElement>('.pic[data-view]')].map((p) => draw(p, views[Number(p.dataset.view)], hooks)));
    const now = events.find((e) => PICKED.test(e));
    if (now) for (const m of el.querySelectorAll<HTMLElement>(`[data-mark="${CSS_ESC(now.slice(7, -2))}"]`)) m.classList.add('picked');
  }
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
  load(text);
  await run();
  return {
    update: (t) => { load(t); return run(); },
    give: (facts) => { given = facts; return run(); },
    pick,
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
