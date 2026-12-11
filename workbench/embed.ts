// One notebook drawn into any page, the workbench without its editor: `mount(el, text)` runs a `.rofl.md` in the page and shows its pictures,
// its screen and, with `answers`, what each line said. What a person does comes back to the notebook as facts and it runs again: a mark picked in a
// picture is `picked(M)` (domains/cs/hci/visual/graph/graph.rofl.md), a button `clicked[A](W)`, a field `filled[A](W, Text)` (notebook/screen.ts). A mark's and a
// row's `why` is the proof of the fact. A notebook that says tours (domains/cs/hci/visual/tour/tour.rofl.md) gets their list and bar above its pictures; the step
// shown is `at_step(T, N)`, its marks lit and its code and notes in panes over the page (workbench/kit.ts). The vocabularies, the code a tour
// shows and ROFL's grammar come from `base`, by default the directory this module is served from, one level up.
import { Bench, esc, said, split, type Cell, type Near, type Ran } from './bench.ts';
import { draw, graphLibs, register } from '../vscode/visual/pictures.ts';
import type { Picture } from '../vscode/visual/picture.ts';
export { register, type Picture };
import { clicked, done, filled, type Part } from '../notebook/screen.ts';
import type { View } from '../notebook/draw.ts';
import { answer, ASK_CELL, askFacts, caption, claudeAgent, codePane, kitStyle, light, markAt, moveStep, notePane, Panes, stepOf, toursOf, tourBar, notebookTools, type Answered, type AskHook, type Tool, type Asked, type PaneSpec, type Tour } from './kit.ts';
import { parseFront } from '../notebook/front.ts';
import type { Grammar } from './code.ts';

/** `ask`: who answers a question the notebook's rules do not (domains/cs/hci/visual/ask); by default Claude, where the page is an artifact allowed to ask it. */
/** `pictures`: pictures the page brings (`register`): one named as a kind of the notebook's own (@kind) draws it, one named as a shipped kind replaces it. */
export type Options = { base?: string; answers?: boolean; ask?: AskHook; tools?: Tool[]; near?: Near; pictures?: Picture[] };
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
  /** a question asked about a mark (`all` for the whole), as a click on a picture's ground does where the notebook reads "@ask": the answer
   *  in words, a diagram's notebook if the agent drew one, and the step its tour over this notebook's marks opens at */
  ask(text: string, about?: string): Promise<Answered>;
  /** the last run */
  readonly ran: Ran | undefined;
};

const CSS = `/* the page's own tokens restyle it, as they do the pictures (vscode/visual/picture.ts): --fg, --mute, --line, --accent, --pass, --fail, --warn */
.rofl-embed { --e-mute: var(--mute, #6b6b6b); --e-line: var(--line, #d4d1c8); --e-fail: var(--fail, #b3261e); --e-pass: var(--pass, #1f8a5a); --e-accent: var(--accent, #2b5fd9); --e-warn: var(--warn, #c08a00);
  display: grid; gap: 10px; font: 14px/1.45 system-ui, sans-serif; }
.rofl-embed .err { color: var(--e-fail); } .rofl-embed .note { color: var(--e-mute); font-size: 13px; }
.rofl-embed .screen { display: grid; gap: 8px; } .rofl-embed .screen h2 { margin: 0; font-size: 17px; }
.rofl-embed .ui-card { border: 1px solid var(--e-line); border-radius: 6px; padding: 7px 11px; } .rofl-embed .ui-card b { display: block; }
.rofl-embed .screen label { display: grid; gap: 3px; font-size: 13px; } .rofl-embed .ui-button { justify-self: start; }
.rofl-embed .rows { list-style: none; margin: 0; padding: 0; } .rofl-embed .rows li { display: flex; gap: 8px; align-items: baseline; }
.rofl-embed .rows .s { flex: 1; } .rofl-embed .why-tree { white-space: pre-wrap; font: 12px/1.4 ui-monospace, monospace; margin: 2px 0 6px; }
.rofl-embed .verdict { font: 600 12px ui-monospace, monospace; margin-left: 8px; } .rofl-embed .verdict.pass { color: var(--e-pass); } .rofl-embed .verdict.fail { color: var(--e-fail); }
.rofl-embed dialog.rofl-ask { border: 1px solid var(--e-line); border-radius: 10px; padding: 14px 16px; width: min(760px, calc(100% - 32px)); font: 14px/1.45 system-ui, sans-serif; }
.rofl-embed dialog.rofl-ask h3 { margin: 0 0 6px; font-size: 16px; } .rofl-embed dialog.rofl-ask textarea { width: 100%; box-sizing: border-box; font: inherit; padding: 6px 8px; }
.rofl-embed dialog.rofl-ask .said p { margin: 0 0 8px; } .rofl-embed dialog.rofl-ask .board:not(:empty) { margin: 6px 0 10px; border: 1px solid var(--e-line); border-radius: 8px; padding: 6px; max-height: 60vh; overflow: auto; }
.rofl-embed dialog.rofl-ask .row { display: flex; gap: 8px; align-items: center; margin-top: 8px; } .rofl-embed dialog.rofl-ask .row span { flex: 1; color: var(--e-mute); font-size: 12.5px; }
.rofl-embed .picked { outline: 2px solid var(--e-accent); outline-offset: 2px; }
.rofl-embed .tour { display: grid; gap: 8px; } .rofl-embed .tour button { font: 12.5px ui-monospace, monospace; padding: 3px 9px; }
.rofl-embed .kit-narrative { border-left: 3px solid var(--e-warn); padding: 4px 10px; } .rofl-embed .kit-tours button.on { border-color: var(--e-warn); color: var(--e-warn); }`;

const PICKED = /^picked\(/;

export async function mount(el: HTMLElement, text: string, opts: Options = {}): Promise<Embed> {
  const base = opts.base ?? new URL('../', import.meta.url).href;
  if (opts.pictures?.length) register(...opts.pictures);
  const bench = new Bench((p) => fetch(new URL(p, base)).then((r) => { if (!r.ok) throw new Error(`${p}: ${r.status}`); return r.text(); }));
  const doc = el.ownerDocument;
  // a vocabulary of the page's own (`reads: ["./corp.rofl.md"]`) is fetched beside the page
  const near: Near = opts.near ?? { path: '', read: (p) => fetch(new URL(p, doc.baseURI)).then((r) => r.ok ? r.text() : undefined, () => undefined), list: async () => [] };
  kitStyle(doc);
  if (!doc.getElementById('rofl-embed-css')) { const s = doc.createElement('style'); s.id = 'rofl-embed-css'; s.textContent = CSS; doc.head.append(s); }
  el.classList.add('rofl-embed');
  let cells: Cell[] = [], events: string[] = [], given = '', ran: Ran | undefined, typed = new Map<string, string>();
  let step: [string, number] | undefined, tours: Tour[] = [], panes: Panes | undefined, grammar: Promise<Grammar> | undefined;
  const asks: Asked[] = [], answers = new Map<string, string>();
  let agent = opts.ask, askable = false;
  if (!agent) void claudeAgent().then((h) => { agent ??= h; });
  const fetched = new Map<string, Promise<string>>();
  const source = (f: string) => fetched.get(f) ?? fetched.set(f, fetch(new URL(f, base)).then((r) => r.ok ? r.text() : '')).get(f)!;
  const load = (t: string) => { cells = split(t).map((c, i) => ({ id: `c${i}`, ...c })); askable = parseFront(t).reads.some((r) => /^@ask\b/.test(r)); };
  const hooks = {
    libs: () => graphLibs(doc),
    why: (literal: string, into: HTMLElement) => { into.textContent = bench.why(literal); },
    pick: (mark: string) => void pick(mark),
    showAs: ['Full screen', 'the picture over the whole page'] as [string, string],
  };
  async function run(): Promise<Ran> {
    const state = [given, step ? `at_step(${step[0]}, ${step[1]}).` : '', ...asks.flatMap(askFacts), ...answers.values()].join('\n');
    const extra: Cell[] = [...state.trim() ? [{ id: 'given', kind: 'datalog' as const, text: state }] : [], ...asks.length ? [{ id: 'asks', kind: 'rofl' as const, text: ASK_CELL }] : []];
    ran = await bench.run([...cells, ...extra], near, events);
    await paint(ran);
    return ran;
  }
  let dialog: HTMLDialogElement | undefined;
  async function paint(r: Ran) {
    const open = dialog?.open;
    const views: View[] = [];
    const parts = [...r.byCell.values()].map((s) => opts.answers ? said(s, views) : picturesOf(s, views)).join('');
    const q = (lit: string) => bench.query(lit) ?? [];
    tours = toursOf(q);
    el.innerHTML = [...r.head.errors.map((e) => `<div class="err">${esc(e)}</div>`), tours.length ? `<div class="tour">${tourBar(tours, step)}</div>` : '', screen(r.screen), parts].join('');
    if (dialog) { el.append(dialog); if (open && !dialog.open) dialog.showModal(); }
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
  // a question: a click on a picture's ground, where nothing is a mark, asks one, about the picked mark if there is one
  const marks = () => (ran ? [...ran.byCell.values()].flatMap((c) => c.lines.flatMap((l) => l.view ? Object.entries(l.view.marks) : [])) : []);
  const context = () => ['the marks of the pictures, each as its term and its label:', ...[...new Map(marks()).entries()].slice(0, 300).map(([id, m]) => `${id}  ${m.label}`)].join('\n');
  const history: { q: string; a: string }[] = [];
  async function ask(text: string, about = 'all', say: (s: string) => void = () => {}): Promise<Answered> {
    const a: Asked = { q: `q${asks.length + 1}`, about, text }; asks.push(a);
    const fails = async () => [...(await run()).byCell.values()].flatMap((c) => c.lines).filter((l) => l.verdict === 'fails');
    const checkPicture = async (t: string) => { const m = await mount(doc.createElement('div'), t, opts.ask ? { base, ask: opts.ask } : { base });
      return [...m.ran!.byCell.values()].flatMap((c) => c.lines.filter((l) => l.verdict === 'fails').flatMap((l) => l.answers.map((x) => x.sentence))); };
    const r = await answer(a, { run: fails, q: (l) => bench.query(l) ?? [], agent, context, say, answers, history, checkPicture, tools: [...notebookTools((l) => bench.query(l) ?? [], (l) => bench.why(l)), ...opts.tools ?? []] });
    history.push({ q: text, a: r.say });
    if (r.first !== undefined) await go([a.q, r.first]);
    return r;
  }
  el.addEventListener('click', (e) => {
    const t = e.target as Element;
    if (!askable || !t.closest('.pic') || t.closest('[data-mark], [data-group], button, input, a, .pbar, .kit-pane, dialog')) return;
    const d = dialog ??= Object.assign(doc.createElement('dialog'), { className: 'rofl-ask',
      innerHTML: '<div class="said"></div><div class="board"></div><form><h3>What is your question?</h3><textarea rows="3" required></textarea><div class="row"><span></span><button type="button" value="cancel">Close</button><button>Ask</button></div></form>' });
    el.append(d);
    const about = events.find((x) => PICKED.test(x))?.slice(7, -2) ?? 'all', say = (x: string) => { d.querySelector('span')!.textContent = x; };
    say(agent ? '' : 'No agent here: only what the notebook answers itself.');
    d.querySelector('textarea')!.value = '';
    d.querySelector<HTMLButtonElement>('button[value=cancel]')!.onclick = () => d.close();
    d.querySelector('form')!.onsubmit = async (ev) => {
      ev.preventDefault();
      const r = await ask(d.querySelector('textarea')!.value.trim(), about, say); say('');
      d.querySelector('.said')!.innerHTML = r.say.split(/\n{2,}/).map((p) => `<p>${esc(p)}</p>`).join('');
      const b = d.querySelector<HTMLElement>('.board')!; b.replaceChildren();
      if (r.picture) { const host = doc.createElement('div'); b.append(host); const m = await mount(host, r.picture, { base }); if (/^tour_step\(show, 1,/m.test(r.picture)) await m.go(['show', 1]); }
      d.querySelector('textarea')!.value = '';
    };
    d.showModal();
  });
  load(text);
  await run();
  return {
    update: (t) => { load(t); return run(); },
    give: (facts) => { given = facts; return run(); },
    pick,
    go,
    why: (literal) => bench.why(literal),
    ask: (text, about) => ask(text, about),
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
