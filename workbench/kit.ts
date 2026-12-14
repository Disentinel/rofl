// The parts a page made of a notebook's facts is put together from, whatever it draws: the atlas (atlas/page.ts), a notebook in any page
// (workbench/embed.ts). None of them decides anything: each shows facts a run concluded and turns what a person does into a fact.
//
//   marks   anything drawn that carries `data-mark` is a mark: it can be lit, dimmed and picked, a hexagon of the atlas, a node or an edge
//           of a graph, a line of code, a row of a panel alike (`light`)
//   panes   windows over the page, several at once, each moved by its header, sized by its corner and closed by its ✕, stacked in a corner, a dashed line from
//           each to the mark it is about (`Panes`)
//   tours   the list of tours, the bar that walks one (Previous, Next, leave) and the narrative of its step (`tourBar`), in the words of
//           domains/cs/hci/visual/tour/tour.rofl.md
//   code    a window of code, its lines named by the tour marked (workbench/code.ts)
import { find, grammarOf, window as codeWindow, type Grammar } from './code.ts';

export const KIT_CSS = `
.kit-caption { position: absolute; left: 50%; bottom: 18px; transform: translateX(-50%); width: min(820px, calc(100% - 32px)); box-sizing: border-box; z-index: 5; pointer-events: none; text-align: center; padding: 10px 18px 12px; background: #000000c4; color: #fff; border-radius: 10px; font: 500 19px/1.4 system-ui, sans-serif; text-wrap: balance; animation: kit-caption-in .45s ease-out; }
.kit-caption b { display: block; font: 600 12px ui-monospace, Menlo, monospace; letter-spacing: .08em; text-transform: uppercase; color: #ffd166; margin-bottom: 4px; }
@keyframes kit-caption-in { from { opacity: 0; transform: translate(-50%, 8px); } }
.kit-dim { opacity: .18; transition: opacity .25s; } .kit-lit { opacity: 1; filter: drop-shadow(0 0 4px #ffd166aa); }
.kit-pane { position: fixed; z-index: 40; width: min(520px, calc(100% - 28px)); background: #151a22f2; color: #e6e9ef; border: 1px solid #ffd166; border-radius: 10px; box-shadow: 0 10px 30px #0008; overflow: hidden; font: 13px/1.45 system-ui, sans-serif;
  resize: both; min-width: 240px; min-height: 60px; max-width: calc(100vw - 28px); max-height: calc(100vh - 28px); display: flex; flex-direction: column; }
.kit-pane > :not(header) { flex: 1 1 auto; min-height: 0; overflow: auto; } .kit-pane[style*="height"] .code { max-height: none; }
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

/** A question asked of a picture (domains/cs/hci/visual/ask): Q its name, `about` the mark it was asked at (`all` for none), its text. */
export type Asked = { q: string; about: string; text: string };
/** A diagram an answer draws beside its text: boxes, arrows, groups, and steps that light boxes, as a presentation walked through. */
export type Diagram = { title?: string; nodes: { id: string; label?: string; group?: string }[]; links?: { from: string; to: string }[];
  steps?: { title?: string; text?: string; lights?: string[] }[] };
/** What an agent answers: `say`, the answer in words, first; a diagram beside it if a picture helps; facts the host's notebook reads if it
 *  is about the host's own marks (a tour named Q over the map). */
export type Reply = { say: string; diagram?: Diagram; facts?: string };
/** A function of the page an agent may call while it answers: what it does and returns, its one argument's JSON Schema, and the call. */
export type Tool = { name: string; description: string; inputSchema?: { type: 'object'; properties?: Record<string, unknown>; required?: string[] }; execute(input: Record<string, unknown>): unknown };
/** Who answers a question the notebook does not: given the question, what the page is and the facts around its mark, the talk so far and
 *  the page's tools to read more; `failed` is what the notebook's checks said of its last answer. */
export type AskHook = (a: { q: string; question: string; about: string; context: string; history: { q: string; a: string }[]; tools: Tool[]; failed?: string }) => Promise<Reply>;
const quoted = (s: string) => JSON.stringify(s.replace(/\s+/g, ' '));
/** The facts a question is: what it is about and its text. */
export const askFacts = (a: Asked) => [`asked(${a.q}, ${a.about}).`, `asked_text(${a.q}, ${quoted(a.text)}).`];
/** The tools every notebook gives its agent: its facts asked as a literal, and the proof of one. */
export const notebookTools = (q: Q, why: (literal: string) => string): Tool[] => [
  { name: 'query', description: 'Ask the notebook which rows hold for a literal with variables, e.g. uses(F, "src/api.ts", H) or reaches(G, "notebook/front.ts"); returns at most 200 rows of bindings. Use it for what uses what and how far a change reaches.',
    inputSchema: { type: 'object', properties: { literal: { type: 'string' } }, required: ['literal'] }, execute: (i) => q(String(i.literal)).slice(0, 200) },
  { name: 'why', description: 'The proof of one ground fact of the notebook, as a tree of the facts and rules it stands on.',
    inputSchema: { type: 'object', properties: { literal: { type: 'string' } }, required: ['literal'] }, execute: (i) => why(String(i.literal)).slice(0, 12000) },
];
/** What a page that takes questions asks of the run besides its cells: a notebook asks none of these itself, so the run would not conclude them. */
export const ASK_CELL = '? needs_agent(Q)';
/** The failing never lines of a run, each said by its answers. */
export type Failing = { answers: { sentence: string; literal: string }[] }[];

/** A diagram as a notebook in the words of @graph and @tour, its own checks under `never`: a link or a step names a box there is not. */
export function diagramNotebook(d: Diagram): string {
  const t = (x: string) => quoted(x);
  const groups = [...new Set(d.nodes.flatMap((n) => n.group ? [n.group] : []))];
  const facts = [
    ...d.nodes.flatMap((n) => [`box(${t(n.id)}).`, `label(${t(n.id)}, ${quoted(n.label ?? n.id)}).`, ...(n.group ? [`inside(${t(n.id)}, ${t('group:' + n.group)}).`] : [])]),
    ...groups.flatMap((g) => [`node(${t('group:' + g)}).`, `label(${t('group:' + g)}, ${quoted(g)}).`]),
    ...(d.links ?? []).map((l) => `arrow(${t(l.from)}, ${t(l.to)}).`),
    ...(d.steps?.length ? [`tour(show, ${quoted(d.title ?? 'The answer')}).`, `tour_captions(show).`] : []),
    ...(d.steps ?? []).flatMap((s, i) => [`tour_step(show, ${i + 1}, ${quoted(s.title ?? '')}, ${quoted(s.text ?? '')}).`, ...(s.lights ?? []).map((m) => `step_lights(show, ${i + 1}, ${t(m)}).`)]),
    'node(M) :- box(M).', 'link(A, B) :- arrow(A, B).', 'labelled(M, S) :- label(M, S).',
    'tagged(M, lit) :- at_step(T, N), step_lights(T, N, M).', 'tag_colour(lit, orange).',
    'no_box(A) :- arrow(A, _), not box(A).', 'no_box(B) :- arrow(_, B), not box(B).', 'lights_no_box(N, M) :- step_lights(show, N, M), not node(M).',
  ];
  return `---\nreads:\n  - "@graph"\n  - "@tour"\n---\n\n# ${(d.title ?? 'The answer').replace(/\n/g, ' ')}\n\n\`\`\`datalog\n${facts.join('\n')}\n\`\`\`\n\n\`\`\`rofl\nnever no_box(M)\nnever lights_no_box(N, M)\ndraw graph\n\`\`\`\n`;
}

/** What a question came to: the answer in words, a diagram's notebook beside it, the first step of a tour over the host's own marks. */
export type Answered = { say: string; picture?: string; first?: number };

/** A question answered: the notebook's own tour if its rules answer it; else the agent's words, its diagram and its facts, the facts held by the
 *  notebook's checks and the diagram by its own (`checkPicture`, the failing sentences of its notebook), sent back once with what failed; what
 *  still fails then is left out, not the answer. `answers` keeps each agent's facts by question for the page's runs. */
export async function answer(a: Asked, io: { run(): Promise<Failing>; q: Q; agent?: AskHook; context(about: string): string; say(s: string): void;
  answers: Map<string, string>; history: { q: string; a: string }[]; tools: Tool[]; checkPicture?(text: string): Promise<string[]> }): Promise<Answered> {
  await io.run();
  const firstStep = () => io.q(`tour_step(${a.q}, N, S, X)`).map((r) => Number(r.N)).sort((x, y) => x - y)[0];
  if (!io.q(`needs_agent(${a.q})`).length) {
    const title = unq(io.q(`tour(${a.q}, S)`)[0]?.S ?? '');
    return { say: title ? `The notebook answers this itself, as a tour on the map: ${title}.` : 'The notebook answers this itself.', first: firstStep() };
  }
  if (!io.agent) return { say: 'The notebook does not answer this from its facts, and there is no agent to ask.' };
  const own = (fs: Failing) => fs.filter((l) => l.answers.some((x) => x.sentence.includes(a.q)));
  let failed: string | undefined, fails: Failing = [], reply: Reply | undefined, picture: string | undefined, pictureFails: string[] = [];
  for (const attempt of [1, 2]) {
    io.say(attempt === 1 ? 'Reading and thinking…' : 'The answer failed the checks; asking again with what failed…');
    try { reply = await io.agent({ q: a.q, question: a.text, tools: io.tools, about: a.about === 'all' ? 'the whole' : unq(a.about), context: io.context(a.about), history: io.history, failed }); }
    catch (e) { io.answers.delete(a.q); await io.run(); return { say: `The agent did not answer: ${(e as { message?: string }).message ?? String(e)}` }; }
    if (reply.facts) io.answers.set(a.q, reply.facts); else io.answers.delete(a.q);
    fails = own(await io.run());
    picture = reply.diagram?.nodes?.length ? diagramNotebook(reply.diagram) : undefined;
    pictureFails = picture && io.checkPicture ? await io.checkPicture(picture) : [];
    if (!fails.length && !pictureFails.length) break;
    failed = [...fails.map((l) => l.answers.map((x) => x.sentence).join('; ')), ...pictureFails].join('\n');
  }
  let said = reply!.say;
  if (fails.length) {
    const bad = fails.flatMap((l) => l.answers.map((x) => new Set(argsOf(x.literal)))).filter((b) => b.has(a.q));
    const lines = io.answers.get(a.q)!.split('\n'), kept = lines.filter((f) => !bad.some((b) => argsOf(f).every((x) => b.has(x))));
    io.answers.set(a.q, kept.join('\n'));
    if (own(await io.run()).length) { io.answers.delete(a.q); await io.run(); }
  }
  if (pictureFails.length) { picture = undefined; said += '\n\n(The diagram failed its checks and is not shown.)'; }
  return { say: said, picture, first: io.answers.has(a.q) ? firstStep() : undefined };
}

/** The arguments of a fact or a literal, as written: `r(a, "b, c").` gives a and "b, c". */
function argsOf(f: string): string[] {
  const m = /^\s*\w+\((.*)\)\.?\s*$/.exec(f); if (!m) return [];
  return [...m[1].matchAll(/"(?:[^"\\]|\\.)*"|[^,\s][^,]*/g)].map((x) => x[0].trim());
}

/** The agent of a page that is a claude.ai artifact allowed to ask Claude. It answers in words first, draws a diagram where one helps, and
 *  walks the host's own marks only where the answer is about them; `term` writes such a mark as the notebook's term. */
export async function claudeAgent(term = (m: string) => /^[a-z]\w*$/.test(m) ? m : quoted(m)): Promise<AskHook | undefined> {
  const use = (globalThis as unknown as { claude?: { use(n: string): Promise<unknown> } }).claude?.use;
  const sample = use && await use('sample').catch(() => null) as null | { json(input: string, o?: object): Promise<unknown> };
  if (!sample) return undefined;
  return async (a) => {
    const prompt = `You are the guide of a page a person opened. What the page is, and what it knows:
${a.context}

The talk so far:
${a.history.map((h) => `Q: ${h.q}\nA: ${h.a}`).join('\n') || '(none)'}

The question now: "${a.question}", asked about ${a.about}.
You have tools to read the project itself and to ask its model: read what you need before you answer, and say what the model's facts
say rather than guess.
Answer as a good colleague would to someone who may not yet know what they are looking at: first what it is and why it matters to them, in
plain words and in the language of the question, then the detail asked for. Do not just list files. Add a diagram when a picture of the idea
helps (a flow, the parts and how they connect, a before and after), with steps that walk through it like slides. Add a tour of the map only
when the answer is about particular places on it, lighting only marks named in what the page knows.
${a.failed ? `Your last answer failed these checks; fix what they name:\n${a.failed}\n` : ''}Reply with only JSON:
{"answer": string (a few short paragraphs),
 "diagram": optional {"title": string, "nodes": [{"id": string, "label": string, "group": optional string}], "links": [{"from": id, "to": id}],
   "steps": [{"title": string, "text": string, "lights": [id, ...]}]},
 "map": optional {"title": string, "steps": [{"title": string, "text": string, "lights": [mark, ...]}]}}`;
    type Steps = { title?: unknown; text?: unknown; lights?: unknown }[];
    const r = await sample.json(prompt, { cache: false, ...(a.tools.length && { tools: a.tools }) }) as { answer?: unknown; diagram?: Diagram; map?: { title?: unknown; steps?: Steps } };
    if (typeof r?.answer !== 'string' || !r.answer.trim()) throw new Error('no answer in the reply');
    const m = Array.isArray(r.map?.steps) && r.map!.steps!.length ? r.map! : undefined;
    const facts = m && [`tour(${a.q}, ${quoted(String(m.title ?? a.question))}).`, `tour_captions(${a.q}).`, ...m.steps!.flatMap((s, i) => [`tour_step(${a.q}, ${i + 1}, ${quoted(String(s.title ?? ''))}, ${quoted(String(s.text ?? ''))}).`,
      ...(Array.isArray(s.lights) ? s.lights : []).map((l) => `step_lights(${a.q}, ${i + 1}, ${term(String(l))}).`)])].join('\n');
    const d = r.diagram && Array.isArray(r.diagram.nodes) && r.diagram.nodes.length ? r.diagram : undefined;
    return { say: r.answer.trim(), ...(d && { diagram: d }), ...(facts && { facts }) };
  };
}
