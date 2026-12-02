// The parts a page made of a notebook's facts is put together from, whatever it draws: the atlas (atlas/page.ts), a notebook in any page
// (workbench/embed.ts). None of them decides anything: each shows facts a run concluded and turns what a person does into a fact.
//
//   marks   anything drawn that carries `data-mark` is a mark: it can be lit, dimmed and picked, a hexagon of the atlas, a node or an edge
//           of a graph, a line of code, a row of a panel alike (`light`)
//   panes   windows over the page, several at once, each moved by its header and closed by its ✕, stacked in a corner, a dashed line from
//           each to the mark it is about (`Panes`)
//   tours   the list of tours, the bar that walks one (Previous, Next, leave) and the narrative of its step (`tourBar`), in the words of
//           domains/visual/tour/tour.rofl.md
//   code    a window of code, its lines named by the tour marked (workbench/code.ts)
import { find, grammarOf, window as codeWindow, type Grammar } from './code.ts';

export const KIT_CSS = `
.kit-caption { position: absolute; left: 50%; bottom: 18px; transform: translateX(-50%); width: min(820px, calc(100% - 32px)); box-sizing: border-box; z-index: 5; pointer-events: none; text-align: center; padding: 10px 18px 12px; background: #000000c4; color: #fff; border-radius: 10px; font: 500 19px/1.4 system-ui, sans-serif; text-wrap: balance; animation: kit-caption-in .45s ease-out; }
.kit-caption b { display: block; font: 600 12px ui-monospace, Menlo, monospace; letter-spacing: .08em; text-transform: uppercase; color: #ffd166; margin-bottom: 4px; }
@keyframes kit-caption-in { from { opacity: 0; transform: translate(-50%, 8px); } }
.kit-dim { opacity: .18; transition: opacity .25s; } .kit-lit { opacity: 1; filter: drop-shadow(0 0 4px #ffd166aa); }
.kit-pane { position: fixed; z-index: 40; width: min(520px, calc(100% - 28px)); background: #151a22f2; color: #e6e9ef; border: 1px solid #ffd166; border-radius: 10px; box-shadow: 0 10px 30px #0008; overflow: hidden; font: 13px/1.45 system-ui, sans-serif; }
.kit-pane > header { display: flex; justify-content: space-between; align-items: center; gap: 8px; padding: 6px 10px; font: 12px ui-monospace, Menlo, monospace; cursor: move; border-bottom: 1px solid #2a3140; user-select: none; }
.kit-pane > header b { color: #ffd166; font-weight: 600; } .kit-pane > header button { all: unset; cursor: pointer; padding: 0 6px; color: #8a93a3; } .kit-pane > header button:hover { color: #fff; }
.kit-pane .kit-text { padding: 8px 12px; }
.kit-links { position: fixed; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 39; }
.kit-links path { fill: none; stroke: #ffd166; stroke-width: 1.5; stroke-dasharray: 5 4; } .kit-links circle { fill: none; stroke: #ffd166; stroke-width: 2; }
.code { max-height: 30vh; overflow: auto; font: 12px/1.5 ui-monospace, Menlo, monospace; padding: 4px 0; }
.code .ln { display: flex; white-space: pre; } .code .ln i { flex: none; width: 4.2em; padding-right: 10px; text-align: right; color: #566074; font-style: normal; user-select: none; }
.code .ln.on { background: #ffd16620; } .code .ln.on i { color: #ffd166; }
.tok-comment { color: #6f7b8f; font-style: italic; } .tok-keyword { color: #c792ea; } .tok-string { color: #c3e88d; } .tok-constant { color: #89ddff; }
.tok-number { color: #f78c6c; } .tok-variable { color: #ffcb6b; } .tok-type { color: #82aaff; } .tok-macro { color: #89ddff; }
.kit-tours { display: flex; flex-wrap: wrap; gap: 6px; } .kit-tours button.on { border-color: #ffd166; color: #ffd166; }
.kit-bar { display: flex; gap: 8px; align-items: center; } .kit-bar .pos { flex: 1; }
.kit-narrative b { display: block; font: 600 12.5px ui-monospace, Menlo, monospace; letter-spacing: .04em; }`;

export function kitStyle(doc: Document) {
  if (doc.getElementById('rofl-kit-css')) return;
  const s = doc.createElement('style'); s.id = 'rofl-kit-css'; s.textContent = KIT_CSS; doc.head.append(s);
}

// ------------------------------------------------------------ marks
/** The name of a mark: its `data-mark`, or the `data-id` of a graph's node (vscode/visual/schema.ts). */
const nameOf = (el: HTMLElement | SVGElement) => el.dataset.mark ?? el.dataset.id;
const MARKS = '[data-mark], g.node[data-id], g[data-s][data-t]';
/** Every mark under `root` lit or dimmed: with nothing lit nothing is dimmed. A graph's edge is lit when both its ends are. */
export function light(root: ParentNode, lit: Set<string>) {
  for (const el of root.querySelectorAll<HTMLElement | SVGElement>(MARKS)) {
    const on = el.dataset.s !== undefined && !el.dataset.mark ? lit.has(el.dataset.s) && lit.has(el.dataset.t!) : lit.has(nameOf(el)!);
    el.classList.toggle('kit-lit', lit.size > 0 && on);
    el.classList.toggle('kit-dim', lit.size > 0 && !on);
  }
}
/** The first element of a mark under `root`, for a pane to point at. */
export const markEl = (root: ParentNode, mark: string) => {
  const m = mark.replace(/["\\]/g, '\\$&');
  return root.querySelector<HTMLElement | SVGElement>(`[data-mark="${m}"], g.node[data-id="${m}"]`) ?? undefined;
};
/** The centre of a mark on the screen, for `PaneSpec.at`. */
export const markAt = (root: ParentNode, mark: string) => () => {
  const r = markEl(root, mark)?.getBoundingClientRect();
  return r && r.width ? { x: r.left + r.width / 2, y: r.top + r.height / 2 } : undefined;
};

// ------------------------------------------------------------ panes
export type Corner = 'top-right' | 'top-left' | 'bottom-right' | 'bottom-left';
export type PaneSpec = { key: string; title: string; html: string; corner?: Corner; at?: () => { x: number; y: number } | undefined };

export class Panes {
  private open: { spec: PaneSpec; el: HTMLElement }[] = [];
  private svg: SVGSVGElement;
  private doc: Document;
  constructor(doc: Document) {
    this.doc = doc;
    kitStyle(doc);
    this.svg = doc.createElementNS('http://www.w3.org/2000/svg', 'svg');
    this.svg.classList.add('kit-links'); doc.body.append(this.svg);
  }
  /** These panes and no others; a pane already open under the same key stays where it was moved. */
  show(specs: PaneSpec[]) {
    const keep = new Map(this.open.map((p) => [p.spec.key, p]));
    for (const p of this.open) if (!specs.some((s) => s.key === p.spec.key)) p.el.remove();
    const count: Record<string, number> = {};
    this.open = specs.map((spec) => {
      const was = keep.get(spec.key), el = was?.el ?? this.doc.createElement('section');
      el.className = 'kit-pane';
      el.innerHTML = `<header><span>${spec.title}</span><button title="close">✕</button></header>${spec.html}`;
      if (!was) {
        // stacked in its corner below (or above) the panes already there, by their measured height
        const c = spec.corner ?? 'top-right', [v, h] = c.split('-'), at = count[c] ?? 14;
        el.style[v as 'top' | 'bottom'] = `${at}px`; el.style[h as 'left' | 'right'] = '14px';
        this.doc.body.append(el); this.wire(el);
        count[c] = at + el.getBoundingClientRect().height + 12;
      }
      const code = el.querySelector<HTMLElement>('.code'), on = code?.querySelector<HTMLElement>('.ln.on');
      if (code && on) code.scrollTop = on.offsetTop - code.clientHeight / 2 + on.offsetHeight * 2;
      return { spec, el };
    });
    this.follow();
  }
  /** the dashed lines from each pane to what it is about, drawn again as the page moves */
  links() {
    this.svg.innerHTML = this.open.flatMap(({ spec, el }) => {
      const pt = spec.at?.(); if (!pt) return [];
      const r = el.getBoundingClientRect(), left = pt.x < r.left, hx = left ? r.left : r.right, hy = r.top + 16, k = left ? -80 : 80;
      return [`<path d="M${hx},${hy} C${hx + k},${hy} ${pt.x - k * 0.7},${pt.y} ${pt.x},${pt.y}"/><circle cx="${pt.x}" cy="${pt.y}" r="7"/>`];
    }).join('');
  }
  // a picture under the panes pans, zooms and lays itself out with no event the page hears, so the lines follow it frame by frame while a pane is open
  private frame = 0;
  private follow() {
    this.links();
    if (this.frame || !this.open.length) return;
    const tick = () => { this.links(); this.frame = this.open.length ? requestAnimationFrame(tick) : 0; };
    this.frame = requestAnimationFrame(tick);
  }
  get count() { return this.open.length; }
  // a pane's header is drawn again on every show, so what it does is listened for on the pane itself, once
  private wire(el: HTMLElement) {
    el.addEventListener('click', (e) => {
      if (!(e.target as HTMLElement).closest('header button')) return;
      el.remove(); this.open = this.open.filter((p) => p.el !== el); this.links();
    });
    el.addEventListener('pointerdown', (e) => {
      const t = e.target as HTMLElement, head = t.closest('header');
      if (!head || t.closest('button')) return;
      e.preventDefault(); head.setPointerCapture(e.pointerId);
      const r = el.getBoundingClientRect(), dx = e.clientX - r.left, dy = e.clientY - r.top;
      const mv = (m: PointerEvent) => Object.assign(el.style, { left: `${m.clientX - dx}px`, top: `${m.clientY - dy}px`, right: 'auto', bottom: 'auto' });
      const up = () => { head.removeEventListener('pointermove', mv); head.removeEventListener('pointerup', up); };
      head.addEventListener('pointermove', mv); head.addEventListener('pointerup', up);
    });
  }
}

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]!);

/** The pane of a piece of code a step shows: `step_code(T, N, F, A, L)`, the file's text fetched by `source`. */
export async function codePane(f: string, anchor: string, lines: number, source: (f: string) => Promise<string>, rofl: Grammar, corner?: Corner, at?: PaneSpec['at']): Promise<PaneSpec> {
  const text = await source(f), from = find(text, anchor), to = from + lines - 1;
  return { key: `code:${f}:${anchor}`, title: `${esc(f)} <b>${from ? `${from}–${to}` : 'not found'}</b>`, html: from ? codeWindow(text, grammarOf(f, rofl), from, to) : `<div class="kit-text">no line begins with ${esc(anchor)}</div>`, corner, at };
}
/** The pane of a text a step says: `step_note(T, N, S, X)`. */
export const notePane = (title: string, text: string, corner?: Corner, at?: PaneSpec['at']): PaneSpec => ({ key: `note:${title}`, title: esc(title), html: `<div class="kit-text">${esc(text)}</div>`, corner, at });

// ------------------------------------------------------------ tours
export type Tour = { t: string; title: string; captions: boolean; steps: { n: number; title: string; text: string }[] };
type Q = (lit: string) => Record<string, string>[];
const unq = (v: string) => /^"(?:[^"\\]|\\.)*"$/.test(v) ? JSON.parse(v) as string : v;

/** The tours a run concluded, their steps in the order of N. */
export const toursOf = (q: Q): Tour[] => q('tour(T, S)').map((r) => ({ t: r.T, title: unq(r.S), captions: q(`tour_captions(${r.T})`).length > 0, steps: q(`tour_step(${r.T}, N, S, X)`).map((s) => ({ n: Number(s.N), title: unq(s.S), text: unq(s.X) })).sort((a, b) => a.n - b.n) }));

/** What a step of a tour asks of a page: the marks it lights, the code and the notes it shows, each where the tour put it. */
export function stepOf(q: Q, step: [string, number]) {
  const [t, n] = step, corner = (p: string) => unq(q(`pane_at(${p}, Z)`)[0]?.Z ?? 'top-right') as Corner;
  return {
    lights: new Set(q(`step_lights(${t}, ${n}, M)`).map((r) => r.M)),
    code: q(`step_code(${t}, ${n}, F, A, L)`).map((r) => ({ f: unq(r.F), anchor: unq(r.A), lines: Number(r.L), corner: corner(r.F) })),
    notes: q(`step_note(${t}, ${n}, S, X)`).map((r) => ({ title: unq(r.S), text: unq(r.X), corner: corner(r.S) })),
    points: q(`step_points(${t}, ${n}, S, M)`).map((r) => ({ title: unq(r.S), mark: r.M })),
  };
}

/** The tours as buttons and, while one is walked, its bar: where it is, Previous, Next and leave. */
export function tourBar(tours: Tour[], step: [string, number] | undefined): string {
  const t = tours.find((x) => x.t === step?.[0]), k = t ? t.steps.findIndex((s) => s.n === step![1]) : -1;
  const list = `<div class="kit-tours">${tours.map((x) => `<button type="button" class="${x === t ? 'on' : ''}" data-tour="${esc(x.t)}">${esc(x.title)} · ${x.steps.length}</button>`).join('')}</div>`;
  if (!t) return list;
  const s = t.steps[k];
  return `${list}<div class="kit-bar"><button type="button" data-step="-1" ${k <= 0 ? 'disabled' : ''}>◀ Prev</button><span class="pos">${esc(t.title)} · step ${k + 1} of ${t.steps.length}</span><button type="button" data-step="1" ${k >= t.steps.length - 1 ? 'disabled' : ''}>Next ▶</button><button type="button" data-step="0" title="leave the tour">✕</button></div>`
    + (t.captions ? '' : `<div class="kit-narrative"><b>${esc(s?.title ?? '')}</b>${esc(s?.text ?? '')}</div>`);
}
/** The step shown as subtitles over the bottom of a picture, for a tour told in captions; nothing otherwise. */
export function caption(tours: Tour[], step: [string, number] | undefined): string {
  const t = tours.find((x) => x.t === step?.[0]), s = t?.steps.find((x) => x.n === step![1]);
  return t?.captions && s ? `<div class="kit-caption"><b>${esc(s.title)}</b><span>${esc(s.text)}</span></div>` : '';
}
/** The step `d` steps from `step` in its tour; undefined at either end, or for 0, which leaves the tour. */
export function moveStep(tours: Tour[], step: [string, number] | undefined, d: number): [string, number] | undefined {
  const t = tours.find((x) => x.t === step?.[0]); if (!t || !d) return undefined;
  const k = t.steps.findIndex((s) => s.n === step![1]) + d;
  return t.steps[k] ? [t.t, t.steps[k].n] : step;
}

/** A question asked of a picture (domains/visual/ask): Q its name, `about` the mark it was asked at (`all` for none), its text. */
export type Asked = { q: string; about: string; text: string };
/** Who answers a question the notebook does not: given the question, its intents and the facts around its mark, it answers in facts,
 *  a tour named Q; `failed` is what the notebook's checks said of its last answer. */
export type AskHook = (a: { q: string; question: string; intents: string[]; about: string; context: string; failed?: string }) => Promise<string>;
const quoted = (s: string) => JSON.stringify(s.replace(/\s+/g, ' '));
/** The facts a question is: what it is about, its text and its words in lower case. */
export const askFacts = (a: Asked) => [`asked(${a.q}, ${a.about}).`, `asked_text(${a.q}, ${quoted(a.text)}).`,
  ...[...new Set(a.text.toLowerCase().match(/[\p{L}\p{N}_]+/gu) ?? [])].map((w) => `asked_word(${a.q}, ${quoted(w)}).`)];
/** What a page that takes questions asks of the run besides its cells: a notebook asks none of these itself, so the run would not conclude them. */
export const ASK_CELL = '? needs_agent(Q)\n? ask_intent(Q, K)\n? intent_named(K, S)';
/** The failing never lines of a run, each said by its answers. */
export type Failing = { answers: { sentence: string; literal: string }[] }[];

/** A question answered: the notebook's own tour if its rules answer it; else the agent's, held by the notebook's checks, sent back once with
 *  what failed. The step to show first, or undefined and why not. `answers` keeps each agent's facts by question for the page's runs. */
export async function answer(a: Asked, io: { run(): Promise<Failing>; q: Q; agent?: AskHook; context(about: string): string; say(s: string): void; answers: Map<string, string> }): Promise<number | undefined> {
  await io.run();
  if (io.q(`needs_agent(${a.q})`).length) {
    if (!io.agent) { io.say('The notebook does not answer this from its facts, and there is no agent to ask.'); return undefined; }
    const intents = io.q(`ask_intent(${a.q}, K)`).map((r) => unq(io.q(`intent_named(${r.K}, S)`)[0]?.S ?? r.K));
    let failed: string | undefined, fails: Failing = [];
    for (const attempt of [1, 2]) {
      io.say(attempt === 1 ? `Asking the agent: ${intents.join(', ')}…` : 'The answer failed the notebook\'s checks; asking again with what failed…');
      try { io.answers.set(a.q, await io.agent({ q: a.q, question: a.text, intents, about: a.about === 'all' ? 'the whole' : unq(a.about), context: io.context(a.about), failed })); }
      catch (e) { io.answers.delete(a.q); await io.run(); io.say(`The agent did not answer: ${(e as { message?: string }).message ?? String(e)}`); return undefined; }
      fails = (await io.run()).filter((l) => l.answers.some((x) => x.sentence.includes(a.q)));
      if (!fails.length && io.q(`tour_step(${a.q}, N, S, X)`).length) break;
      failed = fails.map((l) => l.answers.map((x) => x.sentence).join('; ')).join('\n') || 'no step came back';
    }
    if (fails.length) {
      const bad = fails.flatMap((l) => l.answers.map((x) => new Set(argsOf(x.literal)))).filter((b) => b.has(a.q));
      const lines = io.answers.get(a.q)!.split('\n'), kept = lines.filter((f) => !bad.some((b) => argsOf(f).every((x) => b.has(x))));
      io.answers.set(a.q, kept.join('\n'));
      if ((await io.run()).some((l) => l.answers.some((x) => x.sentence.includes(a.q))) || !io.q(`tour_step(${a.q}, N, S, X)`).length) {
        io.answers.delete(a.q); await io.run(); io.say(`The answer still fails the notebook's checks: ${failed}`); return undefined;
      }
      io.say(`${lines.length - kept.length} of what the agent said failed the notebook's checks and is left out.`);
    }
  }
  const first = io.q(`tour_step(${a.q}, N, S, X)`).map((r) => Number(r.N)).sort((x, y) => x - y)[0];
  if (first === undefined) io.say('Nothing came of it.');
  return first;
}

/** The arguments of a fact or a literal, as written: `r(a, "b, c").` gives a and "b, c". */
function argsOf(f: string): string[] {
  const m = /^\s*\w+\((.*)\)\.?\s*$/.exec(f); if (!m) return [];
  return [...m[1].matchAll(/"(?:[^"\\]|\\.)*"|[^,\s][^,]*/g)].map((x) => x[0].trim());
}

/** The agent of a page that is a claude.ai artifact allowed to ask Claude: it writes the tour as JSON and the page turns it into facts. */
/** `term` writes a mark the answer names as the notebook's term: an atom where it is one, else a string. */
export async function claudeAgent(term = (m: string) => /^[a-z]\w*$/.test(m) ? m : quoted(m)): Promise<AskHook | undefined> {
  const use = (globalThis as unknown as { claude?: { use(n: string): Promise<unknown> } }).claude?.use;
  const sample = use && await use('sample').catch(() => null) as null | { json(input: string, o?: object): Promise<unknown> };
  if (!sample) return undefined;
  return async (a) => {
    const prompt = `You answer a question by writing a short guided tour over a picture of a system. The question: "${a.question}", asked about ${a.about}; it reads as asking ${a.intents.join(' and ')}.
What the picture knows around it:
${a.context}
${a.failed ? `Your last answer failed these checks; every mark you light must be one listed above, exactly as written:\n${a.failed}\n` : ''}Reply with only JSON: {"title": string, "steps": [{"title": string, "text": string, "lights": [mark, ...]}]}, 3 to 6 steps, each text one to three plain sentences in the language of the question, each "lights" the exact marks (as listed above) the step is about.`;
    const r = await sample.json(prompt, { cache: false }) as { title?: unknown; steps?: { title?: unknown; text?: unknown; lights?: unknown }[] };
    if (!Array.isArray(r?.steps) || !r.steps.length) throw new Error('no steps in the answer');
    return [`tour(${a.q}, ${quoted(String(r.title ?? a.question))}).`, `tour_captions(${a.q}).`, ...r.steps.flatMap((s, i) => [`tour_step(${a.q}, ${i + 1}, ${quoted(String(s.title ?? ''))}, ${quoted(String(s.text ?? ''))}).`,
      ...(Array.isArray(s.lights) ? s.lights : []).map((l) => `step_lights(${a.q}, ${i + 1}, ${term(String(l))}).`)])].join('\n');
  };
}
