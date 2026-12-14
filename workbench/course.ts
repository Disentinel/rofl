// The course: each lesson a notebook (examples/course/*.rofl.md). Its prose is read here, its pictures and tours are the notebook run
// in the page (embed.ts), and its cell marked `<!-- try -->` is the learner's to edit: the lesson is done when every `never` of the
// notebook holds, as the engine says, not as this page guesses.
import { esc, split } from './bench.ts';
import { mount, type Embed } from './embed.ts';
import { loadWasm } from '../domains/cs/software/code/js/scanner/oxc_wasm.ts';

type Lesson = { file: string; path: string; title: string; part: string; label?: string; chapter?: string };
const $ = (id: string) => document.getElementById(id)!;
const lessons = await fetch('lessons/index.json').then((r) => r.json()) as Lesson[];
const done = new Set<string>((() => { try { return JSON.parse(localStorage.getItem('rofl-course-done') ?? '[]') as string[]; } catch { return []; } })());
/** The course draws every picture in its own theme, `grafema` of the style library: a lesson reads `@style` and its pictures look like it, unless
 * the lesson gives its picture a theme of its own: two themes on one picture would each set half of its colours. */
function dress(text: string) {
  const front = /^---\n([\s\S]*?)\n---\n/.exec(text);
  const reads = !front ? `---\nreads:\n  - "@style"\n---\n${text}`
    : front[1].includes('"@style"') ? text
    : /^reads:$/m.test(front[1]) ? text.replace(/^reads:$/m, 'reads:\n  - "@style"')
    : text.replace(/^---\n/, '---\nreads:\n  - "@style"\n');
  return /\blooks_like\(all,/.test(text) ? reads : `${reads}\n\n\`\`\`datalog\nlooks_like(all, grafema).\n\`\`\`\n`;
}

/** On a narrow screen the picture stands in the text, before the exercise, instead of in a column of its own. */
const narrow = matchMedia('(max-width: 1000px)');
function place() {
  const stage = $('stage'), lesson = $('lesson');
  if (!narrow.matches) { if (stage.parentElement !== $('shell')) $('shell').append(stage); return; }
  const at = [...lesson.querySelectorAll('h2')].find((h) => /Попробуй/.test(h.textContent ?? '')) ?? lesson.querySelector('.try, details.whole');
  if (at) at.before(stage); else lesson.append(stage);
}
narrow.addEventListener('change', place);

// a lesson is numbered by its part and place in it; a chapter of the book keeps its own number
const number = new Map<string, string>(), heading = $('nav').querySelector('h1')!.outerHTML;
lessons.filter((l) => !l.chapter && !l.label).reduce((n, l, i, ls) => { n = i && ls[i - 1].part === l.part ? n + 1 : 1; number.set(l.file, `${l.file.split('-')[0]}.${n}`); return n; }, 0);
for (const l of lessons) if (l.chapter || l.label) number.set(l.file, l.label ?? `гл. ${l.chapter}`);
const save = () => { try { localStorage.setItem('rofl-course-done', JSON.stringify([...done])); } catch { /* a private window keeps nothing */ } };

function navigation(at: string) {
  let part = '';
  $('nav').innerHTML = heading + lessons.map((l) => (l.part !== part ? `<h2>${esc(part = l.part)}</h2>` : '')
    + `<a href="#${esc(l.file)}" class="${l.file === at ? 'on' : ''} ${done.has(l.file) ? 'done' : ''} ${l.chapter ? 'chapter' : ''}"><b>${number.get(l.file)}</b> ${esc(l.title)}</a>`).join('');
}

/** A small Markdown: headings, quotes and paragraphs, lists, inline code, bold, italics and links. A quote is the lesson talking; a paragraph
 *  or a list outside a quote is the model itself, sentences the engine reads, and is set apart as such. */
const inline = (s: string) => esc(s).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\*\*([^*]+)\*\*/g, '<b>$1</b>').replace(/\*([^*]+)\*/g, '<i>$1</i>')
  .replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, t, u) => /^(https?:|#)/.test(u) ? `<a href="${u}">${t}</a>` : t);
function md(text: string, sink?: string[]): string {
  return text.replace(/^>\s*$/gm, '').replace(/^(\s*[-*] )?<a id="[^"]*"><\/a>/gm, '$1').split(/\n{2,}/).map((raw) => {
    const said = /^>/.test(raw.trim()), b = raw.replace(/^> ?/gm, ''), cls = said ? '' : ' class="model"';
    const h = /^(#{1,3}) (.*)$/.exec(b.trim()); if (h) return `<h${h[1].length}>${inline(h[2])}</h${h[1].length}>`;
    if (said && /^\|/.test(b.trim())) return `<table>${b.trim().split('\n').filter((r) => !/^\|[-:\s|]+\|$/.test(r)).map((r, i) => `<tr>${r.replace(/^\||\|$/g, '').split('|').map((c) => i ? `<td>${inline(c.trim())}</td>` : `<th>${inline(c.trim())}</th>`).join('')}</tr>`).join('')}</table>`;
    if (!said && sink && b.trim() && !/^<!--/.test(b.trim())) { sink.push(/^\s*[-*] /.test(b) ? `<ul${cls}>${b.split(/\n(?=\s*[-*] )/).map((li) => `<li>${inline(li.replace(/^\s*[-*] /, ''))}</li>`).join('')}</ul>` : `<p${cls}>${inline(b.replace(/\n/g, ' '))}</p>`); return ''; }
    if (/^\s*[-*] /.test(b)) return `<ul${cls}>${b.split(/\n(?=\s*[-*] )/).map((li) => `<li>${inline(li.replace(/^\s*[-*] /, ''))}</li>`).join('')}</ul>`;
    return b.trim() && !/^<!--/.test(b.trim()) ? `<p${cls}>${inline(b.replace(/\n/g, ' '))}</p>` : '';
  }).join('');
}

/** A chapter of the book as it is written: headings, paragraphs, lists, indented passages and the book's own code, nothing run. */
function chapter(text: string, dir: string): string {
  // a picture is a paragraph of its own, `![caption](img/x.png)`, its path relative to the chapter and never leaving it
  const figure = (b: string) => { const m = /^!\[([^\]]*)\]\(((?!.*\.\.)[\w-][\w./-]*)\)$/.exec(b.trim());
    return m && `<figure class="book"><img src="${esc(dir + m[2])}" alt="${esc(m[1])}" loading="lazy">${m[1] ? `<figcaption>${inline(m[1])}</figcaption>` : ''}</figure>`; };
  return text.replace(/^---\n[\s\S]*?\n---\n/, '').trim().split(/(```\n[\s\S]*?\n```)/).flatMap((part) => /^```\n/.test(part) ? [`<pre class="book">${esc(part.slice(4, -4))}</pre>`]
      : part.split(/\n{2,}/).filter((b) => b.trim()).map((b) => {
        const h = /^(#{1,2}) (.*)$/.exec(b.trim()); if (h) return `<h${h[1].length}>${inline(h[2])}</h${h[1].length}>`;
        if (/^- /.test(b)) return `<ul>${b.split(/\n(?=- )/).map((li) => `<li>${inline(li.slice(2))}</li>`).join('')}</ul>`;
        const f = figure(b); if (f) return f;
        if (/^> /.test(b)) return `<blockquote>${b.split('\n').map((x) => inline(x.replace(/^> ?/, ''))).join('<br>')}</blockquote>`;
        return `<p>${b.split('\n').map(inline).join('<br>')}</p>`;
      })).join('');
}

let embed: Embed | undefined, scanner: Promise<void> | undefined;   // the JS scanner, oxc in wasm, loaded by the first lesson over code
async function open(file: string) {
  const l = lessons.find((x) => x.file === file) ?? lessons[0]; navigation(l.file);
  document.querySelectorAll('.kit-pane, .kit-links').forEach((e) => e.remove()); // the last lesson's tour panes
  const after = () => { const next = lessons[lessons.indexOf(l) + 1]; return next ? `<p class="next"><a href="#${esc(next.file)}">Дальше: ${number.get(next.file)} ${esc(next.title)} →</a></p>` : ''; };
  $('shell').classList.toggle('book', !!l.chapter);
  if (l.chapter) {
    embed = undefined; $('shell').append($('stage')); $('stage').replaceChildren();
    $('lesson').innerHTML = `<p class="kicker">Executable Knowledge · глава ${esc(l.chapter)}</p>` + chapter(await fetch(`lessons/${l.path}`).then((r) => r.text()), `lessons/${l.path.replace(/[^/]*$/, '')}`) + after();
    $('lesson').scrollTop = 0; window.scrollTo(0, 0); return;
  }
  const text = await fetch(`lessons/${l.path}`).then((r) => r.text()), dressed = dress(text);
  const body = text.replace(/^---\n[\s\S]*?\n---\n/, '');
  const fences = [...body.matchAll(/(<!-- (?:try|agent: ([^\n]*?)) -->\n)?```(\w+)\n([\s\S]*?)\n```/g)];
  const code = await fetch(`lessons/${l.path.replace(/\.rofl\.md$/, '.code.rofl')}`).then((r) => r.ok ? r.text() : '');
  const asCode = `<details class="code"><summary>Как это выглядит в коде</summary><pre>${esc(code.trim())}</pre></details>`;
  const parts = split(body), model: string[] = []; let fence = 0, html = '';
  for (const c of parts) {
    if (c.kind === 'prose') { html += md(c.text, model); continue; }
    const f = fences[fence++];
    html += f?.[2] ? `<div class="agent"><p><b>Спросить агента:</b> «${esc(f[2])}»</p><div class="row"><span id="agent-said">Агент получит этот вопрос и всё, что видишь ты.</span><button class="go" id="ask" disabled>Спросить агента</button></div></div>`
      : f?.[1] ? `<div class="try"><textarea id="try" spellcheck="false">${esc(c.text)}</textarea><div class="row"><span id="verdict"></span><button id="reset">Сначала</button><button class="go" id="run">Запустить</button></div><div id="cost"></div><div id="said"></div></div>`
      : (model.push(`<details class="code"><summary>${c.kind === 'rofl' ? 'вопросы и картинки' : 'факты и правила'} · ${c.text.split('\n').length} строк</summary><pre>${esc(c.text)}</pre></details>`), '');
  }
  html += `<details class="whole"><summary>Модель урока целиком: ${model.length} блоков, предложениями и кодом</summary>${model.join('')}${code.trim() ? asCode : ''}</details>`;
  $('shell').append($('stage'));
  $('lesson').innerHTML = html + after();
  $('lesson').scrollTop = 0; window.scrollTo(0, 0);
  place();
  const host = document.createElement('div'); host.dataset.grow = ''; $('stage').replaceChildren(host);
  const tryCell = fences.find((x) => x[1] && !x[2]), agentCell = fences.find((x) => x[2]);
  let tried = tryCell?.[4] ?? '', answer = agentCell?.[4] ?? '';
  const cell = (f: RegExpMatchArray | undefined, t: string, s: string) => f ? s.replace(f[0], `${f[1]}\`\`\`${f[3]}\n${t}\n\`\`\``) : s;
  const withTry = (t: string) => { tried = t; return cell(agentCell, answer, cell(tryCell, t, dressed)); };
  const read = (p: string) => fetch(p).then((r) => r.ok ? r.text() : undefined, () => undefined);
  // a notebook reads the files beside it (`reads:`, `code:`) as the command line does; one over code needs the scanner first
  const near = { path: `lessons/${l.path}`, read, list: async (g: string) => await read(g) === undefined ? [] : [g] };
  if (/^---\n[\s\S]*?^code:/m.test(text)) await (scanner ??= fetch('oxc_scan.wasm').then((r) => r.arrayBuffer()).then(loadWasm));
  embed = await mount(host, dressed, { base: new URL('./', location.href).href, near });
  const tour = /^tour\((\w+),/m.exec(code);
  if (tour) await embed.go([tour[1], 1]);
  let took = '';
  const verdict = async () => {
    const ran = embed!.ran!, fails = [...ran.byCell.values()].flatMap((c) => c.lines.filter((x) => x.verdict === 'fails'));
    const errors = [...ran.byCell.values()].flatMap((c) => c.errors);
    said(ran);
    const c = ran.result.cost, m = document.getElementById('cost');
    if (m) m.textContent = c ? `Работа движка: ${c.steps.toLocaleString('ru')} шагов, в пике ${c.peakRows.toLocaleString('ru')} строк${took}` : '';
    const v = document.getElementById('verdict'); if (!v) return;
    if (errors.length) { v.className = 'no'; v.textContent = errors[0]; return; }
    if (fails.length) { v.className = 'no'; v.textContent = `Ещё не всё: ${fails.flatMap((x) => x.answers.map((a) => a.sentence)).slice(0, 3).join('; ')}`; return; }
    v.className = 'ok'; v.textContent = 'Готово: все проверки урока держатся.'; done.add(l.file); save(); navigation(l.file);
  };
  const box = document.getElementById('try') as HTMLTextAreaElement | null;
  if (box) {
    const first = box.value;
    // the engine runs on the page's own thread: say so and let it paint before the run takes the thread
    const run = async (t: string) => {
      const b = $('run') as HTMLButtonElement, v = document.getElementById('verdict');
      b.disabled = true; if (v) { v.className = ''; v.textContent = 'Считаю…'; }
      await new Promise((r) => requestAnimationFrame(() => setTimeout(r)));
      const t0 = performance.now();
      try { await embed!.update(withTry(t)); } catch (e) { if (v) { v.className = 'no'; v.textContent = String(e); } return; } finally { b.disabled = false; }
      took = ` · ${Math.round(performance.now() - t0).toLocaleString('ru')} мс`; await verdict();
    };
    $('run').onclick = () => run(box.value);
    $('reset').onclick = () => { box.value = first; return run(first); };
    box.onkeydown = (e) => { if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) { e.preventDefault(); $('run').click(); } };
    await verdict();
  }
  if (agentCell) void agent(agentCell[2], body, () => tried, async (a) => { answer = a; await embed!.update(withTry(tried)); await verdict(); });
}
addEventListener('hashchange', () => void open(decodeURIComponent(location.hash.slice(1))));
await open(decodeURIComponent(location.hash.slice(1)) || lessons[0].file);
(window as unknown as { course: unknown }).course = { ready: true, open, get embed() { return embed; } };

/** What the lesson's questions answered, under the exercise: the reader sees a `why` or a `whynot` without opening a cell. */
function said(ran: NonNullable<Embed['ran']>): void {
  const host = document.getElementById('said'); if (!host) return;
  const lines = [...ran.byCell.values()].flatMap((c) => c.lines).filter((x) => x.kind !== 'draw' && x.kind !== 'never');
  host.replaceChildren(...lines.map((x) => {
    const d = document.createElement('details'); d.open = true;
    const h = document.createElement('summary'); h.textContent = x.text;
    const b = document.createElement('pre');
    b.textContent = x.why ?? (x.answers.length ? x.answers.map((a) => a.sentence).join('\n') : 'нет ответов');
    d.append(h, b); return d;
  }));
}

/** The reader's first idea, run for real: the lesson's question and everything the reader sees go to Claude, its answer comes back as
 *  facts `X is named by the agent`, and the lesson's own rules say what it missed and what it claims without ground. */
async function agent(question: string, body: string, tried: () => string, apply: (facts: string) => Promise<void>): Promise<void> {
  const button = document.getElementById('ask') as HTMLButtonElement | null, out = document.getElementById('agent-said');
  if (!button || !out) return;
  const use = (window as unknown as { claude?: { use(n: string): Promise<unknown> } }).claude?.use;
  type Sample = (input: string) => Promise<{ text: string }>;
  const sample = use ? await use('sample').catch(() => null) as Sample | null : null;
  if (!sample) { out.textContent = 'Агент недоступен на этой странице: открой курс на claude.ai.'; return; }
  button.disabled = false;
  const names = new Set([...body.matchAll(/`([a-z_][a-z0-9_]*)`/g)].map((m) => m[1]));
  const known = body.replace(/```\w*\n[\s\S]*?\n```/g, '').split('\n')
    .filter((l) => l.trim() && !/^\s*>|^#|^---|^\s+- "|^reads:|agent|^A mark|^- The tour|^- `\w+` is titled|^`\w+` is coloured|^<!--/.test(l)).join('\n');
  button.onclick = async () => {
    button.disabled = true; out.textContent = 'Агент думает…';
    const prompt = `Ты ассистент инженера в компании Shopline. Вот всё, что известно о системе, на языке модели (английские предложения, имена в обратных кавычках):\n\n${known}\n\nТекущее состояние:\n${tried()}\n\nВопрос: ${question}\n\nОтветь только JSON без пояснений вокруг: {"names": [имена из текста выше, которые и есть ответ], "reason": "одно-два предложения по-русски"}`;
    try {
      const r = await sample(prompt), m = /\{[\s\S]*\}/.exec(r.text), v = m ? JSON.parse(m[0]) as { names?: unknown; reason?: unknown } : {};
      const said = (Array.isArray(v.names) ? v.names : []).map(String).map((x) => x.replace(/`/g, '').trim()).filter((x) => names.has(x));
      out.textContent = `Агент: ${said.length ? said.join(', ') : 'ничего'}. ${typeof v.reason === 'string' ? v.reason : ''}`;
      await apply(['`asked` was put to the agent.', ...said.map((x) => `\`${x}\` is named by the agent.`)].join('\n'));
    } catch (e) { out.textContent = `Агент не ответил: ${(e as { message?: string }).message ?? e}`; }
    button.disabled = false;
  };
}
