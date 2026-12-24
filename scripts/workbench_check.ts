// npm run test:workbench: the workbench as `npm run workbench` builds it, loaded the way its page loads it, with no browser. Every example runs and
// says its verdicts, each coloured by its meaning; every draw gives a picture with marks and its failing tag; a translation whose first cell checks
// nothing is asked again and its second kept. Then each planted defect, made in a copy of the build, must turn it red for its own reason.
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import { RESERVED } from '../src/reflect.ts';
import { chrome, drift, panned, reading, type Drift } from './workbench_browser.ts';
import { publishedDiff } from './published_diff.ts';

const ROOT = new URL('..', import.meta.url).pathname;
const tmp = mkdtempSync(path.join(os.tmpdir(), 'rofl-workbench-'));
const built = path.join(tmp, 'as-built');
const b = spawnSync(process.execPath, ['--experimental-strip-types', path.join(ROOT, 'scripts/workbench.ts'), '--out', built], { encoding: 'utf8', timeout: 60_000 });
if (b.status !== 0) { console.error(b.stdout, b.stderr); process.exit(1); }
// in a browser: the line being typed in a long cell holds still while the notebook runs under it (scripts/workbench_browser.ts)
const still = (d: Drift, how: string, regrow = true) => [...d.error ? [`${how}: ${d.error}`] : [], ...d.max > d.line ? [`${how}: the line being typed moved ${d.max.toFixed(0)} px, more than a line (${d.line} px)`] : [],
  ...regrow && d.regrown ? [`${how}: ${d.regrown} times a textarea no one typed in was grown`] : []];
const browsed = (async () => {
if (!chrome() || process.env.ROFL_NO_BROWSER === '1') return () => say(process.env.ROFL_NO_BROWSER === '1', 'in a browser: no Chrome here (CHROME names one; ROFL_NO_BROWSER=1 to go without), so the line being typed was not measured');
const said: (() => void)[] = [];
  const HOWS = ['plain', 'newest', 'end', 'peer'] as const;
  const ds = await Promise.all(HOWS.map((h) => drift(built, h)));
  const bad = HOWS.flatMap((h, k) => still(ds[k], h, h !== 'peer'));
  said.push(() => say(!bad.length, `in a browser: typing 30 characters mid a 60-line cell, and at its end, with newest first, and while someone rewrites a cell above, the line moves at most ${Math.max(...ds.map((d) => d.max)).toFixed(1)} px (a line is ${ds[0].line} px)`, bad.join('\n     ')));
  const BROWSER_PLANTS: [string, string, [string, string], (typeof HOWS)[number], RegExp][] = [
    ['grow collapsing the page', 'lib/page.js', ['scrollTo(scrollX, y);', ';'], 'plain', /the line being typed moved/],
    ['fill regrowing every textarea', 'lib/page.js', ['    if (fresh)\n        requestAnimationFrame(() => steady(() => grow(t)));', '    requestAnimationFrame(() => grow(t));'], 'plain', /a textarea no one typed in was grown/],
    ['the anchor removed', 'lib/page.js', ['        if (d)\n            scrollBy(0, d);', ''], 'peer', /the line being typed moved/],
    ['the reading view on whatever the viewer chose', 'lib/page.js', ["localStorage.getItem('rofl-workbench:reading') !== '0'", 'true'], 'plain', /the typing did not reach/],
  ];
  const got = await Promise.all(BROWSER_PLANTS.map(async ([name, file, [from, to], how]) => {
    const dir = path.join(tmp, `browser-${name.replace(/\W+/g, '-')}`);
    cpSync(built, dir, { recursive: true });
    const f = path.join(dir, file), text = readFileSync(f, 'utf8');
    if (!text.includes(from)) throw new Error(`${file}: the planted defect did not apply`);
    writeFileSync(f, text.split(from).join(to));
    return still(await drift(dir, how), how);
  }));
  BROWSER_PLANTS.forEach(([name, , , , why], k) => said.push(() => say(got[k].some((x) => why.test(x)), `planted in a browser, ${name}: red, because ${why.source}`, got[k].join('\n     ') || 'green')));
  // the reading view: sentences and datalog cells fold to their head and pictures, a click opens one, and turned off every cell is whole again
  const READING_PLANTS: [string, string, [string, string], RegExp][] = [
    ['the reading view folding nothing', 'lib/page.js', ['folded = foldable && !unfolded.has(c.id) && editing !== c.id', 'folded = false'], /is not folded to its head/],
    ['a folded cell losing its picture', 'index.html', ['.cell.folded .out:not(:has(.pic)) { display: none; }', '.cell.folded .out { display: none; }'], /the picture of a folded cell is gone/],
    ['a click not opening a folded cell', 'lib/page.js', ['if (!unfolded.delete(id))\n            unfolded.add(id);', 'unfolded.delete(id);'], /does not open it to its answers/],
  ];
  const [read, ...readPlanted] = await Promise.all([reading(built), ...READING_PLANTS.map(async ([name, file, [from, to]]) => {
    const dir = path.join(tmp, `reading-${name.replace(/\W+/g, '-')}`);
    cpSync(built, dir, { recursive: true });
    const f = path.join(dir, file), text = readFileSync(f, 'utf8');
    if (!text.includes(from)) throw new Error(`${file}: the planted defect did not apply`);
    writeFileSync(f, text.split(from).join(to));
    return reading(dir);
  })]);
  said.push(() => say(!read.length, 'in a browser: the reading view folds each sentences and datalog cell to its head and pictures, keeps prose, opens a cell to its answers and then its source on a click, and turned off shows every cell whole', read.join('\n     ')));
  READING_PLANTS.forEach(([name, , , why], k) => said.push(() => say(readPlanted[k].some((x) => why.test(x)), `planted in a browser, ${name}: red, because ${why.source}`, readPlanted[k].join('\n     ') || 'green')));
  // full screen, every kind of picture in the workbench's overlay and in VS Code's panel: wheeled, pinched, dragged and fitted, it stays drawn
  const pan = await panned(built);
  said.push(() => say(!pan.bad.length, `in a browser: every kind of picture full screen, in the workbench and in VS Code's panel, zooms about the pointer, keeps a drawable view within 1/50..50 through wheels, ±1000, pinches, lines, pages and a drag, Fit gives back the view as drawn, and it fills its height; ${pan.numbers.join('; ')}`, pan.bad.join('\n     ')));
  // each planted in pan.js, in the workbench's copy and the panel's alike, or where it says
  const PAN_PLANTS: [string, string, [string, string], string[], RegExp][] = [
    ['the schema not left to its own view', 'pan.js', ["return s?.closest('.sch') ? null : s;", 'return s;'], ['graph'], /graph, workbench: .*(outside 1\/50\.\.50|point under the pointer|Fit gives|did not zoom in)/],
    ['no view made for an SVG drawn without a viewBox', 'pan.js', ['return usable(b) ? b : [0, 0, r.width, r.height];', 'return b;'], ['bare'], /did not zoom in/],
    ['no bound on the zoom', 'pan.js', ['Math.min(w0 * ZOOM, Math.max(w0 / ZOOM, ', '(('], ['sequence'], /outside 1\/50\.\.50/],
    ['a picture moved while it is not shown', 'pan.js', ['if (!r.width || !r.height || !m?.a || !m.d)', 'if (!m?.a || !m.d)'], ['sequence', 'bare'], /sequence, \w+: a wheel on the picture while it was not shown moved it/],
    ['Fit not giving back a drawn viewBox', 'pan.js', ["svg.setAttribute('viewBox', svg.dataset.fit);", ';'], ['sequence'], /Fit gives the viewBox/],
    ['Fit giving an empty viewBox for none', 'pan.js', ["svg.removeAttribute('viewBox');", "svg.setAttribute('viewBox', '');"], ['bare'], /Fit gives the viewBox ""/],
    ['the schema deaf to a plain wheel full screen', 'schema.js', [" && !host.closest('.pans')", ''], ['graph'], /did not zoom in/],
    ['the overlay not filling its height', 'index.html', ['#ostage .rofl-pic > .stage > svg { flex: 1; min-height: 0;', '#ostage .rofl-pic > .stage > svg {'], ['sequence'], /workbench: the picture fills/],
  ];
  const panPlanted: string[][] = [];
  for (let i = 0; i < PAN_PLANTS.length; i += 3) panPlanted.push(...await Promise.all(PAN_PLANTS.slice(i, i + 3).map(async ([name, file, [from, to], kinds]) => {
    const dir = path.join(tmp, `pan-${name.replace(/\W+/g, '-')}`);
    cpSync(built, dir, { recursive: true });
    for (const f of file === 'index.html' ? [file] : [`lib/${file}`, `panel/${file}`]) spoil(dir, f, from, to);
    return (await panned(dir, kinds)).bad;
  })));
  PAN_PLANTS.forEach(([name, , , , why], k) => said.push(() => say(panPlanted[k].some((x) => why.test(x)), `planted in a browser, ${name}: red, because ${why.source}`, panPlanted[k].join('\n     ') || 'green')));
  return () => said.forEach((f) => f());
})();

/** What each notebook of examples/visual must say, run through the built modules (they are not published): the lines that fail, the pictures it
 *  draws and the tag a failing never gives them. */
const WANT: Record<string, { fails: string[]; draws: number; moves?: string }> = {
  'platform-whatif': { fails: ['never A calls up to B', 'never A reaches into B'], draws: 2, moves: '1 line moves' },
  'paint-shop': { fails: ['never M is tagged `unpainted`', 'never N dangles'], draws: 1 },
  'outage-timeline': { fails: ['never A is late'], draws: 1 },
  'coverage-heatmap': { fails: ['never unqueued(K, L)'], draws: 1 },
};
/** Every relation name outside a notebook: the kernel's boot and phrases, the shipped vocabularies and inquiry rules, the reflection's. */
const OUTSIDE = [...new Set([...['boot.rofl', 'facts/phrases.rofl', 'domains/cs/hci/visual/graph/graph.rofl.md', 'domains/cs/hci/visual/time/time.rofl.md', 'domains/cs/hci/visual/table/table.rofl.md', 'domains/cs/hci/visual/space/space.rofl.md', 'domains/cs/hci/visual/notation/notation.rofl.md',
  ...readdirSync(path.join(ROOT, 'rules/inquiry')).map((f) => `rules/inquiry/${f}`)].flatMap((f) => [...readFileSync(path.join(ROOT, f), 'utf8').matchAll(/^([a-z_]\w*)(?:\[[^\]\n]*\])?\(|<a id="(\w+)"><\/a>/gm)].map((m) => m[1] ?? m[2])),
  ...RESERVED])].filter((r) => /^[a-z]/.test(r)).sort();
const example = (name: string) => readFileSync(path.join(ROOT, 'examples/visual', `${name}.rofl.md`), 'utf8');
const HOLDS = 'A container A neglects a container B if A owns B, unless A calls B.\n\nnever A neglects B';
const NATURAL = 'Only the service that owns a database may call it.';
const VACUOUS = 'A container A is a risky caller if A calls `billing_dbb`, unless A owns some container.\n\nnever A is a risky caller';
const FACTS = 'Declared as facts:\n\n- <a id="leads"></a>A thing A leads to a thing B\n\nThe facts:\n\n- `a` leads to `b`.\n- `b` leads to `c`.';
const BLANK_DRAW = 'draw graph';
const DRAWS = 'A mark X is a node if X leads to something.\n\nA mark X is a node if something leads to X.\n\nA mark X links to a mark Y if X leads to Y.\n\ndraw graph';
const UNDECLARED = 'An entity `writer` sends the artifact `pages` to the entity `store`.\n\n? A service S sends an artifact A to a service T';
const DECLARED = 'Declared as facts:\n\n- <a id="sends"></a>A service S sends an artifact A to a service T\n\nThe flows:\n\n- `writer` sends `pages` to `store`.\n\n? A service S sends an artifact A to a service T';
const FACTS_ONLY = 'Declared as facts:\n\n- <a id="sends"></a>A service S sends an artifact A to a service T\n\nThe flows:\n\n- `writer` sends `pages` to `store`.';
const QUARTERS = 'Declared as facts:\n\n- <a id="leads"></a>A thing A leads to a thing B\n- <a id="quarter"></a>A thing A is in the quarter Q\n\nThe facts:\n\n- `a` leads to `b`.\n- `c` leads to `d`.\n- `b` leads to `c`.\n- `a` leads to `d`.\n- `a` is in the quarter `q1`.\n- `b` is in the quarter `q1`.\n- `b` is in the quarter `q2`.\n- `c` is in the quarter `q2`.\n- `d` is in the quarter `q2`.\n\n'
  + 'A mark X is a node if X leads to something.\n\nA mark X is a node if something leads to X.\n\nA mark X links to a mark Y if X leads to Y.\n\nA mark X is in the frame Q if X is in the quarter Q.\n\n'
  + 'draw graph in q1\ndraw graph in the frame `q2`\ndraw graph in q9\ndraw graph\ndraw graph on q1';
const GOOD = 'A container A is a risky caller if A calls B, B has the shape `database`, unless A owns B.\n\nnever A is a risky caller';

/** Everything wrong with the build in `dir`, said; nothing when it is right. */
/** `every`: also the generative check over every outside name, which only the build as it is and the plant that turns ownership off need. */
async function problems(dir: string, every = true): Promise<string[]> {
  const bad: string[] = [];
  writeFileSync(path.join(dir, 'lib/package.json'), '{"type":"module"}');   // node reads the page's modules as the browser does; not published
  const wb = await import(path.join(dir, 'lib/bench.js'));
  const bench = new wb.Bench((p: string) => Promise.resolve(readFileSync(path.join(dir, p), 'utf8')));
  let n = 0;
  const cellsOf = (text: string) => wb.split(text).map((c: object) => ({ id: `c${++n}`, ...c }));
  const html = (l: object) => wb.line(l, []);
  for (const [name, want] of Object.entries(WANT)) {
    const ran = await bench.run(cellsOf(example(name))), lines = ran.result.cells.flatMap((c: { lines: object[] }) => c.lines) as { text: string; verdict: string; kind: string; total: number; view?: { marks: Record<string, { tags: string[] }>; cells?: { tags: string[] }[] } }[];
    if (ran.head.errors.length) bad.push(`${name}: not read: ${ran.head.errors.join('; ')}`);
    const fails = lines.filter((l) => l.verdict === 'fails').map((l) => l.text);
    if (fails.join('|') !== want.fails.join('|')) bad.push(`${name}: fails ${JSON.stringify(fails)}, not ${JSON.stringify(want.fails)}`);
    for (const l of lines.filter((x) => x.verdict === 'fails')) if (!html(l).includes('<span class="verdict fail">✗ FAILS')) bad.push(`${name}: "${l.text}" fails and is not drawn as a failing verdict: ${html(l).slice(0, 160)}`);
    const draws = lines.filter((l) => l.kind === 'draw');
    if (draws.length !== want.draws) bad.push(`${name}: ${draws.length} pictures, not ${want.draws}`);
    for (const d of draws) {
      if (!d.view || !Object.keys(d.view.marks).length) { bad.push(`${name}: "${d.text}" drew no marks`); continue; }
      const tags = [...Object.values(d.view.marks).flatMap((m) => m.tags), ...(d.view.cells ?? []).flatMap((c) => c.tags)];
      if (!tags.includes('failing')) bad.push(`${name}: "${d.text}" has no mark tagged failing, where a never fails`);
      if (!html(d).includes('class="pic" data-view="0"')) bad.push(`${name}: "${d.text}" has no slot for its picture`);
    }
    if (want.moves && !lines.some((l) => l.kind === 'excise' && html(l).includes(want.moves!))) bad.push(`${name}: the what-if does not say ${want.moves}`);
  }
  // a screen (examples/intents/screen.rofl.md): the wants of its render adapter drawn as their components; a press and a typed field run again as facts of its book
  const screen = cellsOf(readFileSync(path.join(ROOT, 'examples/intents/screen.rofl.md'), 'utf8'));
  const shownOf = (r: { screen: { kind: string; slots: Record<string, string> }[] }) => r.screen.map((p) => `${p.kind} ${Object.values(p.slots).join('/')}`).join('; ');
  const s0 = await bench.run(screen), parts = s0.screen as { kind: string }[];
  const SHOWN = 'heading Release 1.5; card build/done; card deploy/waits for approval; button Approve deploy; field Why this release';
  if (shownOf(s0) !== SHOWN) bad.push(`the screen is not drawn from its wants: ${shownOf(s0) || JSON.stringify([...s0.head.errors, ...[...s0.byCell.values()].flatMap((c: { errors: string[] }) => c.errors)])}`);
  else {
    const sc = await import(path.join(dir, 'lib/screen.js'));
    let ev = sc.done([], sc.clicked(parts.find((p) => p.kind === 'button')));
    ev = sc.done(sc.done(ev, sc.filled(parts.find((p) => p.kind === 'field'), 'first')), sc.filled(parts.find((p) => p.kind === 'field'), 'the "disk" wall'));
    const s1 = shownOf(await bench.run(screen, undefined, ev)), WANT1 = 'heading Release 1.5; card build/done; card deploy/approved; card why/the "disk" wall; field Why this release';
    if (s1 !== WANT1) bad.push(`a press and a typed field do not run the screen again: ${s1}`);
  }
  // a tutorial scene as the page draws it: each car an icon, painted its colour
  const scene = (await bench.run(cellsOf(readFileSync(path.join(ROOT, 'examples/tutorial/2-paint-shop.rofl.md'), 'utf8')))).result.cells.flatMap((c: { lines: { view?: { marks: Record<string, { icon?: string }>; icons?: Record<string, string>; colours?: Record<string, string> } }[] }) => c.lines).find((l: { view?: object }) => l.view)?.view;
  if (scene?.marks.c1?.icon !== 'car' || !scene.icons?.car || scene.colours?.blue !== 'blue') bad.push(`the paint shop's scene does not carry its icons and colours: ${JSON.stringify({ c1: scene?.marks.c1, colours: scene?.colours })}`);
  // a never that holds, in the colour of one that holds, and each verdict's colour a token of its own
  const platform = cellsOf(example('platform-whatif'));
  const held = (await bench.run([...platform, { id: 'h', kind: 'rofl', text: HOLDS }])).byCell.get('h')?.lines[0];
  if (held?.verdict !== 'holds' || !html(held).includes('<span class="verdict pass">✓ holds')) bad.push(`a never that holds is not drawn as one: ${held ? html(held).slice(0, 160) : 'no line'}`);
  // the page's hint is one sentences cell with no front matter: it reads the graph's words by default, holds, and draws
  const hint = (await bench.run([{ id: 'hint', kind: 'rofl', text: wb.HINT }])), hl = hint.byCell.get('hint');
  if (hint.result.status !== 'ok' || hl?.lines.map((l: { verdict: string }) => l.verdict).join(' ') !== 'holds answers' || !Object.keys(hl.lines[1].view?.marks ?? {}).length) bad.push(`the hint does not read, hold and draw: ${hint.result.status}; ${JSON.stringify([...hint.head.errors, ...hl?.errors ?? []])}`);
  const key = (k: string) => ({ key: 'Enter', shiftKey: k === 'shift', metaKey: k === 'meta', ctrlKey: k === 'ctrl' });
  const keys = (['prose', 'rofl', 'datalog', 'natural'] as const).map((k) => `${k}: ${wb.keyAction(key('shift'), k)} ${wb.keyAction(key('meta'), k)} ${wb.keyAction(key('ctrl'), k)}`).join('; ');
  if (keys !== 'prose: null run run; rofl: run run run; datalog: run run run; natural: null translate translate') bad.push(`the keys do the wrong thing (Shift, Cmd, Ctrl+Enter by cell): ${keys}`);
  if (/prose: run/.test(keys)) bad.push('Shift+Enter in prose runs');
  if (/natural: run/.test(keys)) bad.push('Shift+Enter in natural runs');
  if (!/natural: \w+ translate translate/.test(keys)) bad.push('Cmd/Ctrl+Enter in natural does not translate');
  // `draw K in F` draws the frame F alone, however F is said; one that nothing is in says so, and `draw K` keeps every frame. Decided by the
  // owner on 2026-09-30: a mark is in every frame it is placed in (`b`, in both), and a link whose far end is outside the frame is not drawn in it
  // (`b` to `c` only in q2, `a` to `d` in neither)
  const qs = (await bench.run([{ id: 'q', kind: 'rofl', text: QUARTERS }])).byCell.get('q');
  const inFrame = (qs?.lines ?? []).map((l: { text: string; view?: { marks: object; notes: string[]; facts: { rel: string }[] } }) => `${l.text}: ${Object.keys(l.view?.marks ?? {}).join(' ')}; links ${l.view?.facts.filter((f) => f.rel === 'link').map((f) => (f as unknown as { args: string[] }).args.join('>')).join(' ')}; ${l.view?.facts.filter((f) => f.rel === 'frame').length} frame facts${l.view?.notes.length ? '; ' + l.view.notes.join() : ''}`);
  const wantFrames = ['draw graph in q1: a b; links a>b; 0 frame facts', 'draw graph in the frame `q2`: b c d; links b>c c>d; 0 frame facts', 'draw graph in q9: ; links ; 0 frame facts; nothing is in the frame q9: say which marks are, "A mark M is in the frame `q9` if …"', 'draw graph: a b c d; links a>b a>d b>c c>d; 5 frame facts'];
  for (const w of wantFrames) {
    const line = w.slice(0, w.indexOf(': ')), got = inFrame.find((x: string) => x.startsWith(`${line}: `));
    if (got !== w) bad.push(got ? `\`draw K in F\` drew ${JSON.stringify(got)}, not ${JSON.stringify(w)}` : `\`draw K in F\` did not draw "${line}"`);
  }
  if (!qs?.errors.some((e: string) => e.startsWith('draw graph on q1: draw takes'))) bad.push(`\`draw graph on q1\` was not refused: ${JSON.stringify(qs?.errors)}`);
  // a domain's own sentence is not a picture's: `reads` labels nothing, and one that does read as a picture's sentence is said
  const reads = (await bench.run([{ id: 'r', kind: 'rofl', text: 'A service S reads a feed F if S is "w", F is "f".\n\nA mark X is a node if X is "w".\n\ndraw graph' }])).byCell.get('r');
  const label = (Object.values(reads?.lines.at(-1)?.view?.marks ?? {}) as { label: string }[]).map((m) => m.label).join();
  if (label !== 'w') bad.push(`a domain sentence "S reads F" relabelled a mark: it is drawn as ${JSON.stringify(label)}`);
  const links = (await bench.run([{ id: 'l', kind: 'rofl', text: 'A service S links to a service T if S is "a", T is "b".\n\ndraw graph' }])).byCell.get('l');
  const drawnLinks = links?.lines[0]?.view?.facts.filter((f: { rel: string }) => f.rel === 'link').length ?? 0;
  if (drawnLinks) bad.push(`a domain sentence about services drew as the picture's "links to": ${drawnLinks} links`);
  // newest first reverses what is shown, and neither the notebook's order nor its run
  const logical = cellsOf(example('platform-whatif')).map((c: object, i: number) => ({ ...c, order: (i + 1) * 10 })), before = JSON.stringify(logical);
  const view = wb.shown(logical, true), ran1 = JSON.stringify((await bench.run(logical)).result.cells);
  if (JSON.stringify(view.map((c: { id: string }) => c.id)) !== JSON.stringify(logical.map((c: { id: string }) => c.id).reverse())) bad.push('newest first does not reverse the cells shown');
  if (JSON.stringify(logical) !== before || JSON.stringify((await bench.run(logical)).result.cells) !== ran1) bad.push('newest first changed the notebook: its order or its run');
  // a hyphen in an anchor is said as a name, not left to the parser
  const hy = (await bench.run([{ id: 'h', kind: 'rofl', text: 'Declared as facts:\n\n- <a id="pipeline-config"></a>A thing X is a pipeline config\n\nThe configs:\n\n- `c1` is a pipeline config.' }])).byCell.get('h')?.errors ?? [];
  if (!hy.some((e: string) => e.includes('names no relation, a name is one word: "pipeline_config"'))) bad.push(`a hyphenated anchor is not said as a name: ${JSON.stringify(hy)}`);
  // a capitalised name in a fact is said as one
  const grRan = await bench.run([{ id: 'g', kind: 'datalog', text: 'system(Firehose).' }]), gr = [...grRan.head.errors, ...grRan.byCell.get('g')?.errors ?? []] as string[];
  if (!gr.some((e) => e.includes('`Firehose` is read as a variable: a name is lower-case in backticks, `firehose`'))) bad.push(`a capitalised name in a fact is not said as one: ${JSON.stringify(gr)}`);
  // two declared sentences that differ only in a noun are said as one
  const tw = (await bench.run([{ id: 't', kind: 'rofl', text: 'Declared as facts:\n\n- <a id="defines_match"></a>A config C defines a match M\n- <a id="defines_stage"></a>A config C defines a stage S\n\nThe configs:\n\n- `c1` defines `m1`.' }])).byCell.get('t')?.notes ?? [];
  if (!tw.some((n: string) => n.includes("read as one sentence: a row can't tell them apart"))) bad.push(`two sentences that differ only in a noun are not said: ${JSON.stringify(tw)}`);
  // a question's answers fold under its line and count, closed; a failing never's rows are open
  const q1 = (await bench.run([...platform, { id: 'q', kind: 'rofl', text: '? A container A calls a container B' }])).byCell.get('q')?.lines[0];
  const qh = q1 ? html(q1) : '';
  if (!/<details class="fold-line" data-line="[^"]*"><summary class="q">/.test(qh) || !qh.includes('answers</span></summary><ul class="rows">')) bad.push(`a ? list is rendered unfolded: ${qh.slice(0, 200)}`);
  const failing = (await bench.run(platform)).result.cells.flatMap((c: { lines: { verdict: string }[] }) => c.lines).find((l: { verdict: string }) => l.verdict === 'fails');
  if (!failing || !/<details class="fold-line" data-line="[^"]*" open>/.test(html(failing))) bad.push('a failing never\'s rows are not open');
  const rows = [wb.addWhere('top', false), wb.addWhere('bottom', false), wb.addWhere('top', true), wb.addWhere('bottom', true)].join(' ');
  if (rows !== 'start end end start') bad.push(`the add rows do not add next to where they sit (top, bottom; then newest first): ${rows}`);
  // the kernel's own rows stay out: a domain "writes to" is its own relation, a ? of the kernel's relation and a rule over it are said, not answered
  const kr = await bench.run([
    { id: 'w', kind: 'rofl', text: 'A component C writes to a component D if all of:\n  - C is "webarchive-writer";\n  - D is "S3".\n\nA component C writes to a component D if C is "webarchive-indexer", D is "WebarchiveIndex".\n\nA component C writes to a component D if C is "webarchive-writer", D is "webarchive-indexer".\n\nA component C sends a component P to a component D if C is "unblocker", P is "pages", D is "webarchive-writer".\n\n? A component writes to a component' },
    { id: 'p', kind: 'rofl', text: 'A mark M is a node if M writes to something.\n\nA mark M is a node if something writes to M.\n\nA mark M links to a mark N if M writes to N, unless M sends some component to N.\n\ndraw graph' },
    { id: 'x', kind: 'datalog', text: 'node(R) :- rule(R).\n\ndraw graph' }]);
  const kq = (await bench.run([{ id: 'k', kind: 'datalog', text: '? writes_to(R, B)\n? writes_to[$kernel](R, B)' }])).byCell.get('k')?.lines ?? [];
  const rid = /\br[0-9a-f]{8}\b/, wq = kr.byCell.get('w')?.lines[0], pic = kr.byCell.get('p')?.lines[0]?.view;
  if (wq?.total !== 3 || wq.answers.some((a: { sentence: string }) => rid.test(a.sentence))) bad.push(`the owner's "writes to" does not give its 3 domain rows alone: ${wq?.total} rows`);
  if (!pic || Object.keys(pic.marks).length !== 4 || Object.keys(pic.marks).some((m) => rid.test(m))) bad.push(`the owner's picture is not its 4 components: ${JSON.stringify(Object.keys(pic?.marks ?? {}))}`);
  if (kq[0]?.verdict !== 'unasked') bad.push(`a kernel row reaches a ? answer: ${kq[0]?.total} rows`);
  if (!(kq[1]?.total > 30)) bad.push(`the kernel's rows asked by their book do not answer: ${kq[1]?.total}`);
  const xm = Object.keys(kr.byCell.get('x')?.lines[0]?.view?.marks ?? {});
  if (xm.some((m) => rid.test(m)) || !kr.byCell.get('x')?.errors.some((e: string) => e.startsWith("rule is the kernel's, not this notebook's"))) bad.push(`a kernel row reaches a picture: ${xm.length} marks`);
  // every relation outside the notebook, said as a domain sentence from its own words, is the notebook's own: its question answers the cell's one row
  const leaks: string[] = [];
  for (const rel of every ? OUTSIDE : []) {
    const w = rel.replace(/_/g, ' ').trim();
    const ran = await bench.run([{ id: 'g', kind: 'rofl', text: `A thing X ${w} a thing Y if X is \`p\`, Y is \`q\`.\n\n? A thing ${w} a thing` }]);
    const n = ran.byCell.get('g')?.lines[0]?.total ?? 0;
    if (n !== 1) leaks.push(`${rel} ${n}`);
  }
  if (leaks.length) bad.push(`a domain sentence named like a relation outside the notebook does not answer its own one row (name, rows): ${leaks.join(', ')}`);
  if (existsSync(path.join(dir, 'examples'))) bad.push('examples are published with the page');
  const css = readFileSync(path.join(dir, 'index.html'), 'utf8');
  for (const [cls, token] of [['pass', '--pass'], ['fail', '--fail'], ['warn', '--warn']]) if (!css.includes(`.verdict.${cls} { color: var(${token}); }`)) bad.push(`the page does not colour .verdict.${cls} with var(${token})`);
  // a translation by a model that first writes a cell checking nothing, then one that checks something
  const asked: string[] = [];
  const replies = [VACUOUS, GOOD, GOOD];
  const fake = Object.assign(async (prompt: string) => { asked.push(prompt); return { ok: true, text: '```rofl\n' + replies[asked.length - 1] + '\n```' }; }, { who: 'the fake model' });
  const withNatural = [...platform, { id: 'nat', kind: 'natural', text: NATURAL }];
  const t = await bench.translate(withNatural, 'nat', fake);
  if (asked.length !== 2 || !t.said.some((s: string) => s.includes('the first try read, and checks nothing'))) bad.push(`a first cell that checks nothing was not refused and asked again: ${asked.length} calls; ${t.said.join(' / ')}`);
  if (t.code !== 0 || t.cell !== GOOD) bad.push(`the second, good cell was not kept: exit ${t.code}, cell ${JSON.stringify(t.cell)}`);
  // a drawing asked for: a cell whose picture shows nothing is asked again, one that maps the things onto the view's sentences is kept
  const drew: string[] = [], drawing = [BLANK_DRAW, DRAWS, DRAWS];
  const painter = Object.assign(async (prompt: string) => { drew.push(prompt); return { ok: true, text: '```rofl\n' + drawing[drew.length - 1] + '\n```' }; }, { who: 'the fake model' });
  const d = await bench.translate([{ id: 'f', kind: 'rofl', text: FACTS }, { id: 'n', kind: 'natural', text: 'Draw what leads where.' }], 'n', painter);
  if (drew.length !== 2 || !d.said.some((s: string) => s.includes('draws nothing'))) bad.push(`a first cell that draws nothing was not refused and asked again: ${drew.length} calls; ${d.said.join(' / ')}`);
  if (d.code !== 0 || d.cell !== DRAWS) bad.push(`the drawing cell was not kept: exit ${d.code}, ${d.said.join(' / ')}`);
  if (!drew[0]?.includes('a request to draw or diagram something is answered with rules')) bad.push('the prompt does not say how a picture is drawn');
  // facts: a first cell in sentences nobody declared does not read and is asked again, the declared one is kept; the prompt says how to declare
  const told: string[] = [], facts = [UNDECLARED, DECLARED, DECLARED];
  const modeller = Object.assign(async (prompt: string) => { told.push(prompt); return { ok: true, text: '```rofl\n' + facts[told.length - 1] + '\n```' }; }, { who: 'the fake model' });
  const m = await bench.translate([{ id: 'n', kind: 'natural', text: 'Services send artifacts.' }], 'n', modeller);
  if (told.length !== 2 || m.code !== 0 || m.cell !== DECLARED) bad.push(`a declared fact cell was not kept after an undeclared one: ${told.length} calls, exit ${m.code}; ${m.said.join(' / ')}`);
  if (!told[0]?.includes('A fact is stated in a sentence the notebook declares first')) bad.push('the prompt does not say how a fact is declared');
  // a cell that only models is kept, its sentences asked; a first try that states nothing the notebook reads is still asked again
  let k = 0;
  const onlyFacts = Object.assign(async () => ({ ok: true, text: '```rofl\n' + FACTS_ONLY + '\n```', n: k++ }), { who: 'the fake model' });
  const f = await bench.translate([{ id: 'n', kind: 'natural', text: 'Services send artifacts.' }], 'n', onlyFacts);
  if (f.code !== 0) bad.push(`a cell that only models was refused: ${f.said.join(' / ')}`);
  else if (f.cell !== FACTS_ONLY) bad.push(`? lines were written into a cell that only models: ${JSON.stringify(f.cell)}`);
  else if (f.added !== 'adds 1 fact in 1 sentence') bad.push(`what a modelling cell adds is not said: ${f.added}; ${f.said.join(' / ')}`);
  // the prompt's example of two sentences that differ in a noun: its row keeps the words, and a cell written that way is kept
  const match = 'Declared as facts:\n\n- <a id="defines_match"></a>A config C defines the match M\n- <a id="lists_stage"></a>A config C lists the stage S\n\nThe configs:\n\n- `c1` defines the match `m1`.\n- `c1` lists the stage `s1`.';
  const mt = await bench.translate([{ id: 'n', kind: 'natural', text: 'A config defines a match and lists stages.' }], 'n', Object.assign(async () => ({ ok: true, text: '```rofl\n' + match + '\n```' }), { who: 'the fake model' }));
  if (mt.code !== 0 || mt.added !== 'adds 2 facts in 2 sentences') bad.push(`the prompt's example of rows under "defines the match M" does not read: ${mt.said.join(' / ')}`);
  if (!f.said.length || !told[0]?.includes('a row keeps those words: "- `c1` defines the match `m1`."')) bad.push('the prompt does not show a row under "defines the match M" keeping its words');
  // every declared fact is given a row: a cell that declares one and lists nothing under it is asked again, naming it
  const thin = 'Declared as facts:\n\n- <a id="defines_match"></a>A config C defines the match M\n- <a id="lists_stage"></a>A config C lists the stage S\n\nThe configs:\n\n- `c1` defines the match `m1`.';
  const tn: string[] = [], thinReplies = [thin, match, match];
  const th = await bench.translate([{ id: 'n', kind: 'natural', text: 'A config defines a match and lists stages.' }], 'n', Object.assign(async (p: string) => { tn.push(p); return { ok: true, text: '```rofl\n' + thinReplies[tn.length - 1] + '\n```' }; }, { who: 'the fake model' }));
  if (tn.length !== 2 || !th.said.some((s: string) => s.includes('declared and never given a row: A config C lists the stage S')) || th.cell !== match) bad.push(`a declared sentence given no row was not refused, naming it: ${tn.length} calls; ${th.said.filter((s: string) => !s.startsWith('  |')).join(' / ')}`);
  if (!asked[0]?.includes('? <sentence>') || /\blist <glob>|\bshow <path>/.test(asked[0] ?? '')) bad.push('the prompt offers the model something other than "?" lines to read with');
  return bad;
}

let red = 0;
const say = (ok: boolean, what: string, detail = '') => { if (!ok) red++; console.log(`${ok ? 'ok  ' : 'RED '} ${what}${ok || !detail ? '' : `\n     ${detail}`}`); };
const t0 = performance.now();
const asBuilt = await problems(built);
say(!asBuilt.length, 'as built: every example of examples/visual says its verdicts in their colours and draws its failing marks, the hint reads and draws, `draw K in F` draws its frame alone, no example is published, and a vacuous translation is asked again', asBuilt.join('\n     '));

// npm run published-diff: the build as published, in the artifact's skeleton, is what the tree builds; a file edited in it is named
const pub = path.join(tmp, 'published'), skeleton = '<!doctype html><html><head><meta charset=utf8></head><body>\n';
cpSync(built, pub, { recursive: true });
writeFileSync(path.join(pub, 'index.html'), skeleton + readFileSync(path.join(built, 'index.html'), 'utf8').replace(/\n$/, '') + '\n\n</body></html>');
const same = publishedDiff(pub, built);
writeFileSync(path.join(pub, 'lib/pic-dialects.js'), readFileSync(path.join(pub, 'lib/pic-dialects.js'), 'utf8').replace("layout: 'ring'", "layout: 'radial'"));
writeFileSync(path.join(pub, 'lib/draw.js'), readFileSync(path.join(pub, 'lib/draw.js'), 'utf8').replace(/\n/g, '\n  '));
const edited = publishedDiff(pub, built).map((d) => `${d.file} ${d.how}`).join(', ');
say(!same.length && edited === 'lib/draw.js whitespace, lib/pic-dialects.js differs', 'published-diff: the build in the artifact\'s skeleton is what the tree builds; a file edited in it is named, and one only re-indented is said to differ in whitespace', `${JSON.stringify(same)}; planted: ${edited}`);

/** A copy of the build with one defect; red, and for the reason `why` names. */
const PLANTS: [string, (dir: string) => void, RegExp][] = [
  ['the vocabularies left out of the build', (d) => rmSync(path.join(d, 'domains/cs/hci/visual'), { recursive: true }), /@graph: not published with the page/],
  ['the verdict classes flattened', (d) => spoil(d, 'lib/kernel.js', "fails: ['fail',", "fails: ['pass',"), /is not drawn as a failing verdict/],
  ['the verdict colours flattened', (d) => spoil(d, 'index.html', '.verdict.fail { color: var(--fail); }', '.verdict.fail { color: var(--fg); }'), /does not colour \.verdict\.fail/],
  ['an example published', (d) => cpSync(path.join(ROOT, 'examples/visual/paint-shop.rofl.md'), path.join(d, 'examples/paint-shop.rofl.md'), { recursive: true }), /examples are published with the page/],
  ['Shift+Enter running in prose', (d) => spoil(d, 'lib/bench.js', "(kind === 'rofl' || kind === 'datalog')", "kind !== 'natural'"), /Shift\+Enter in prose runs/],
  ['Shift+Enter running in natural', (d) => spoil(d, 'lib/bench.js', "(kind === 'rofl' || kind === 'datalog')", "kind !== 'prose'"), /Shift\+Enter in natural runs/],
  ['Cmd/Ctrl+Enter in natural not translating', (d) => spoil(d, 'lib/bench.js', "(kind === 'natural' ? 'translate' : 'run')", "'run'"), /Cmd\/Ctrl\+Enter in natural does not translate/],
  ['the empty-picture gate off', (d) => spoil(d, 'lib/translate.js', '...blank, ', ''), /a first cell that draws nothing was not refused/],
  ['the drawing paragraph out of the prompt', (d) => spoil(d, 'lib/translate.js', 'So a request to draw or diagram something is answered with rules', 'So'), /the prompt does not say how a picture is drawn/],
  ['a head about other things bound to the vocabulary', (d) => spoil(d, 'lib/book.js', '[...unread, ...mis]', 'unread'), /a domain sentence about services drew as the picture's "links to"/],
  ['newest first changing the notebook', (d) => spoil(d, 'lib/bench.js', '[...cells].reverse()', 'cells.reverse()'), /newest first changed the notebook/],
  ['the facts paragraph out of the prompt', (d) => spoil(d, 'lib/translate.js', 'A fact is stated in a sentence the notebook declares first', 'A fact'), /the prompt does not say how a fact is declared/],
  ['the hyphenated anchor let through', (d) => spoil(d, 'lib/read_md.js', "a[2].includes('-') &&", 'false &&'), /a hyphenated anchor is not said as a name/],
  ['the variable-name hint off', (d) => spoil(d, 'lib/api.js', '${v ? `', '${false ? `'), /a capitalised name in a fact is not said as one/],
  ['the twin-sentence note off', (d) => spoil(d, 'lib/book.js', 'b.rel !== a.rel && b.k === a.k', 'false'), /two sentences that differ only in a noun are not said/],
  ['the prompt\'s row example wrong again', (d) => spoil(d, 'lib/translate.js', 'defines the match \\`m1\\`.', 'defines \\`m1\\`.'), /does not show a row under "defines the match M"/],
  ['an empty declaration let through', (d) => spoil(d, 'lib/translate.js', 'if (empty.length)', 'if (false)'), /a declared sentence given no row was not refused/],
  ['a facts-only cell refused', (d) => spoil(d, 'lib/translate.js', 'if (!held.length)', 'if (true)'), /a cell that only models was refused/],
  ['the translator appending ? lines', (d) => spoil(d, 'lib/translate.js', 'return { ...t, errors: [], cell, added', "return { ...attempt(cell + '\\n\\n? ' + asks[0]), errors: [], cell, added"), /\? lines were written into a cell that only models/],
  ['a ? list rendered unfolded', (d) => spoil(d, 'lib/bench.js', "(l.kind === 'answers' || l.verdict === 'fails')", "l.verdict === 'fails'"), /a \? list is rendered unfolded/],
  ['the top add row adding at the end', (d) => spoil(d, 'lib/bench.js', "(row === 'top') !== newest ? 'start' : 'end'", "newest ? 'start' : 'end'"), /the add rows do not add next to where they sit/],
  ['ownership off', (d) => { spoil(d, 'lib/host.js', 'const names = [...own].map(', 'const names = [].map('); spoil(d, 'lib/book.js', 'const id = prefix + name;', 'const id = name;'); }, /does not answer its own one row .*flows_to/],
  ['a kernel row let into a ? answer', (d) => spoil(d, 'lib/host.js', 'this.foreign.has(relOf(a.lit)) && !/^\\w+\\[/.test(a.lit)', 'false'), /a kernel row reaches a \? answer/],
  ['a kernel row let into a picture', (d) => spoil(d, 'lib/host.js', '.find((l) => this.foreign.has(l.rel) && !l.perspExplicit)', '.find(() => false)'), /a kernel row reaches a picture/],
  ['the icons and colours left out of a graph', (d) => spoil(d, 'lib/draw.js', ", ['icon', 2], ['icon_drawing', 2], ['tag_colour', 2]", ''), /the paint shop's scene does not carry its icons and colours/],
  ['`draw K in F` drawing every frame', (d) => spoil(d, 'lib/host.js', 'let view = scoped(picture(kind, f, w, own), only);', 'let view = picture(kind, f, w, own);'), /`draw K in F` drew "draw graph in q1: a b c d/],
  ['a link across frames drawn in the frame of its near end', (d) => spoil(d, 'lib/draw.js', '(!PAIRS.includes(f.rel) || mine(f.args[1]))', 'true'), /`draw K in F` drew "draw graph in q1: a b; links a>b a>d b>c;/],
  ['a mark in its last frame only', (d) => spoil(d, 'lib/draw.js', '(of.get(f.args[0]) ?? of.set(f.args[0], new Set()).get(f.args[0])).add(', 'of.set(f.args[0], new Set()).get(f.args[0]).add('), /`draw K in F` drew "draw graph in q1: a;/],
  ['`draw K in the frame F` not read', (d) => spoil(d, 'lib/host.js', '(?:the frame\\s+)?', ''), /`draw K in F` did not draw "draw graph in the frame `q2`"/],
  ['the screen\'s events not run', (d) => spoil(d, 'lib/bench.js', 'if (events.length)', 'if (false)'), /a press and a typed field do not run the screen again/],
  ['a want\'s capability taken as the notebook\'s own', (d) => spoil(d, 'lib/host.js', '!cl.want && ', ''), /the screen is not drawn from its wants/],
  ['the vacuous-cell gate off', (d) => spoil(d, 'lib/translate.js', ', ...silent, ...vacuous]', ', ...silent]'), /a first cell that checks nothing was not refused/],
];
function spoil(dir: string, file: string, from: string, to: string) {
  const f = path.join(dir, file), text = readFileSync(f, 'utf8');
  if (!text.includes(from)) throw new Error(`${file}: the planted defect did not apply`);
  writeFileSync(f, text.replace(from, to));
}
for (const [name, plant, why] of PLANTS) {
  const dir = path.join(tmp, name.replace(/\W+/g, '-'));
  cpSync(built, dir, { recursive: true });
  plant(dir);
  const p = await problems(dir, name === 'ownership off').catch((e) => [`crashed: ${(e as Error).stack?.split("\n").slice(0, 2).join(" ")}`]);
  say(p.some((x) => why.test(x)), `planted, ${name}: red, because ${why.source.replace(/\\/g, '')}`, p.length ? p.join('\n     ') : 'green');
}

// signing in to GitHub, against a played GitHub (scripts/workbench_auth.ts), on a copy of the build with the worker beside it
const AUTH_PLANTS: [string, string, [string, string], RegExp][] = [
  ['full access taken without the click', 'lib/github.js', ['return said(`${owner} has not installed', 'await elevate(); return said(`${owner} has not installed'], /elevated without a click/],
  ['the full-access token kept in localStorage', 'lib/github.js', ['sessionStorage.setItem(FULL, JSON.stringify(who))', 'localStorage.setItem(FULL, JSON.stringify(who))'], /the token reached localStorage/],
  ['the worker taking the full-access secret for any kind', 'oauth-worker.js', ['Object.hasOwn(APPS, kind) ? APPS[kind] : null', '(APPS[kind] ?? APPS.oauth)'], /a refused request reached GitHub/],
  ['the worker taking a kind that is not a string', 'oauth-worker.js', ["typeof kind === 'string' && Object.hasOwn", 'Object.hasOwn'], /worker, kind \[app\]: answered 200/],
  ['the state not checked', 'lib/github.js', ["saved.state !== q.get('state'))", 'false)'], /a foreign state/],
  ['an expired token retried without end', 'lib/github.js', ['if (r?.status === 401 && who) {', 'if (r?.status === 401 && who) { return call(url, init, auth);'], /expired: \d+ requests, not 1/],
  ['a notebook\'s path pasted into the address raw', 'lib/bench.js', ["return ['', '.', '..'].includes(decodeURIComponent(s)) ? undefined : encodeURIComponent(s);", 'return s;'], /a notebook's paths: asked for .*user\/installations/],
  ['the token sent to any address', 'lib/github.js', ['{}, ours(url))', '{}, true)'], /token scope: the token went to/],
  ['the ref pasted raw', 'lib/bench.js', ['?ref=${encodeURIComponent(ref)}', '?ref=${ref}'], /a ref with & in it/],
  ['a token forgotten before GitHub revokes it', 'lib/github.js', ['.j.revoked !== true)', '.j.revoked === 0)'], /a revoke refused/],
  ['the worker trading a code without its verifier', 'oauth-worker.js', [' || (code && !text(code_verifier))', ''], /a code with no code_verifier: answered 200/],
  ['any GitHub app\'s install page linked', 'lib/github.js', ['html.split(INSTALL).join(`<a href="${INSTALL}">${INSTALL}</a>`)', 'html.replace(/https:\\/\\/github\\.com\\/apps\\/[\\w-]+\\/installations\\/new/g, (u) => `<a href="${u}">${u}</a>`)'], /the install link/],
  ['the full-access token used past its two hours', 'lib/github.js', ['Date.now() - (w.at ?? 0) < FULL_FOR', 'true'], /at two hours the full-access token is not revoked before use/],
  ['a link outside GitHub opened', 'lib/bench.js', ["u.protocol !== 'https:' || !['github.com', 'raw.githubusercontent.com', 'api.github.com'].includes(u.hostname)", 'false'], /a link outside GitHub/],
  ['a 404 taken as revoked', 'oauth-worker.js', ['revoked: r.status === 204 }', 'revoked: r.status === 204 || r.status === 404 }'], /a revoke GitHub answered 404 was said to be revoked/],
  ['ELK loaded without its hash', 'lib/pictures.js', ['s.integrity = CDN[src];', ''], /ELK is loaded without its hash/],
  ['the policy left out of the page', 'index.html', ['<meta http-equiv="Content-Security-Policy"', '<meta http-equiv="x-none"'], /the page.s Content-Security-Policy is/],
];
const signing = (['', ...AUTH_PLANTS] as const).map((plant) => {
  const dir = path.join(tmp, `auth-${plant ? plant[0].replace(/\W+/g, '-') : 'as-built'}`);
  cpSync(built, dir, { recursive: true });
  cpSync(path.join(ROOT, 'workbench/oauth-worker.js'), path.join(dir, 'oauth-worker.js'));
  if (plant) spoil(dir, plant[1], ...plant[2]);
  writeFileSync(path.join(dir, 'lib/package.json'), '{"type":"module"}');
  const r = spawnSync(process.execPath, ['--experimental-strip-types', path.join(ROOT, 'scripts/workbench_auth.ts'), path.join(dir, 'lib/github.js'), path.join(dir, 'oauth-worker.js')], { encoding: 'utf8', timeout: 60_000 });
  try { return JSON.parse(r.stdout) as string[]; } catch { return [`crashed: ${r.stderr.split('\n').slice(0, 3).join(' ')}`]; }
});
say(!signing[0].length, 'signing in: with no worker a pasted token; the app signs in with PKCE and reads the own private repository with its token, which goes to that repository alone; a repository the app is not on says why, links only its install page and offers full access only on a click; full access lives in this tab alone, through a reload, until sign out or two hours, checked before each use; both tokens are revoked before sign out forgets them, and only a 204 counts as revoked; a link outside GitHub is refused; a foreign state is refused; an expired token signs out after one request; the worker asks GitHub nothing for any other kind or a partial request; the page runs only its own scripts and ELK by its hash', signing[0].join('\n     '));
AUTH_PLANTS.forEach(([name, , , why], k) => say(signing[k + 1].some((x) => why.test(x)), `planted, ${name}: red, because ${why.source.replace(/\\/g, '')}`, signing[k + 1].join('\n     ') || 'green'));
(await browsed)();
rmSync(tmp, { recursive: true, force: true });
console.log(`${red ? `${red} red` : 'all green'} in ${((performance.now() - t0) / 1000).toFixed(1)} s`);
process.exit(red ? 1 : 0);
