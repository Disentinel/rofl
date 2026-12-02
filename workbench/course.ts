// The course: each lesson a notebook (examples/course/*.rofl.md). Its prose is read here, its pictures and tours are the notebook run
// in the page (embed.ts), and its cell marked `<!-- try -->` is the learner's to edit: the lesson is done when every `never` of the
// notebook holds, as the engine says, not as this page guesses.
import { esc, split } from './bench.ts';
import { mount, type Embed } from './embed.ts';

type Lesson = { file: string; title: string; part: string };
const $ = (id: string) => document.getElementById(id)!;
const lessons = await fetch('lessons/index.json').then((r) => r.json()) as Lesson[];
const done = new Set<string>((() => { try { return JSON.parse(localStorage.getItem('rofl-course-done') ?? '[]') as string[]; } catch { return []; } })());
const save = () => { try { localStorage.setItem('rofl-course-done', JSON.stringify([...done])); } catch { /* a private window keeps nothing */ } };

function navigation(at: string) {
  let part = '';
  $('nav').innerHTML = '<h1>ROFL · курс</h1>' + lessons.map((l) => (l.part !== part ? `<h2>${esc(part = l.part)}</h2>` : '')
    + `<a href="#${esc(l.file)}" class="${l.file === at ? 'on' : ''} ${done.has(l.file) ? 'done' : ''}">${esc(l.title)}</a>`).join('');
}

/** A small Markdown: headings, quotes and paragraphs, lists, inline code, bold, italics and links. */
function md(text: string): string {
  const inline = (s: string) => esc(s).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\*\*([^*]+)\*\*/g, '<b>$1</b>').replace(/\*([^*]+)\*/g, '<i>$1</i>')
    .replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, t, u) => /^(https?:|#)/.test(u) ? `<a href="${u}">${t}</a>` : t);
  return text.replace(/^> ?/gm, '').split(/\n{2,}/).map((b) => {
    const h = /^(#{1,3}) (.*)$/.exec(b.trim()); if (h) return `<h${h[1].length}>${inline(h[2])}</h${h[1].length}>`;
    if (/^\s*[-*] /.test(b)) return `<ul>${b.split(/\n(?=\s*[-*] )/).map((li) => `<li>${inline(li.replace(/^\s*[-*] /, ''))}</li>`).join('')}</ul>`;
    return b.trim() && !/^<!--/.test(b.trim()) ? `<p>${inline(b.replace(/\n/g, ' '))}</p>` : '';
  }).join('');
}

let embed: Embed | undefined;
async function open(file: string) {
  const l = lessons.find((x) => x.file === file) ?? lessons[0]; navigation(l.file);
  const text = await fetch(`lessons/${l.file}`).then((r) => r.text());
  const body = text.replace(/^---\n[\s\S]*?\n---\n/, '');
  const fences = [...body.matchAll(/(<!-- try -->\n)?```(\w+)\n([\s\S]*?)\n```/g)];
  const parts = split(body); let fence = 0, html = '';
  for (const c of parts) {
    if (c.kind === 'prose') { html += md(c.text); continue; }
    const f = fences[fence++];
    html += f?.[1] ? `<div class="try"><textarea id="try" spellcheck="false">${esc(c.text)}</textarea><div class="row"><span id="verdict"></span><button id="reset">Сначала</button><button class="go" id="run">Запустить</button></div><div id="said"></div></div>`
      : `<details class="code"><summary>${c.kind === 'rofl' ? 'вопросы и картинки' : 'факты и правила'} · ${c.text.split('\n').length} строк</summary><pre>${esc(c.text)}</pre></details>`;
  }
  const k = lessons.indexOf(l), next = lessons[k + 1];
  $('lesson').innerHTML = html + (next ? `<p class="next"><a href="#${esc(next.file)}">Дальше: ${esc(next.title)} →</a></p>` : '');
  $('lesson').scrollTop = 0;
  const host = document.createElement('div'); $('stage').replaceChildren(host);
  const withTry = (t: string) => { const f = fences.find((x) => x[1]); return f ? text.replace(f[0], `${f[1]}\`\`\`${f[2]}\n${t}\n\`\`\``) : text; };
  embed = await mount(host, text, { base: new URL('./', location.href).href });
  const tour = /^tour\((\w+),/m.exec(text);
  if (tour) await embed.go([tour[1], 1]);
  const verdict = async () => {
    const ran = embed!.ran!, fails = [...ran.byCell.values()].flatMap((c) => c.lines.filter((x) => x.verdict === 'fails'));
    const errors = [...ran.byCell.values()].flatMap((c) => c.errors);
    said(ran);
    const v = document.getElementById('verdict'); if (!v) return;
    if (errors.length) { v.className = 'no'; v.textContent = errors[0]; return; }
    if (fails.length) { v.className = 'no'; v.textContent = `Ещё не всё: ${fails.flatMap((x) => x.answers.map((a) => a.sentence)).slice(0, 3).join('; ')}`; return; }
    v.className = 'ok'; v.textContent = 'Готово: все проверки урока держатся.'; done.add(l.file); save(); navigation(l.file);
  };
  const box = document.getElementById('try') as HTMLTextAreaElement | null;
  if (box) {
    const first = box.value;
    $('run').onclick = async () => { await embed!.update(withTry(box.value)); await verdict(); };
    $('reset').onclick = async () => { box.value = first; await embed!.update(withTry(first)); await verdict(); };
    box.onkeydown = (e) => { if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) { e.preventDefault(); $('run').click(); } };
    await verdict();
  }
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
