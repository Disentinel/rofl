// npm run site -- [--out DIR]   the whole site of disentinel.github.io/rofl in one directory (_site by default), what the Pages workflow
// publishes. Its catalog is the notebook site/site.rofl.md: each page a fact, built by the script it names into the folder it names. After
// the builds the notebook is told which pages were built and which have a snapshot (site/shots/), its `never` checks must hold, and the main
// page is written from its answers: the doors, and between them the notebooks of site/land/ drawn live by the workbench's embed. A snapshot missing from site/shots/ is taken with Playwright when it is installed; delete one to retake it.
// A link to the old root (`?gh=`, `?url=`, the GitHub sign-in's return) is sent on to the workbench with its query.
import { createRequire } from 'node:module';
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import * as path from 'node:path';
import { runFile } from '../notebook/cli.ts';

const ROOT = new URL('..', import.meta.url).pathname, MODEL = `${ROOT}site/site.rofl.md`, SHOTS = `${ROOT}site/shots/`, LAND = `${ROOT}site/land/`;
const argv = process.argv.slice(2), oi = argv.indexOf('--out');
const OUT = path.resolve(oi >= 0 ? argv[oi + 1] : `${ROOT}_site`);

/** the words of the main page outside its notebooks, each in English and in Russian */
const WORDS: Record<string, [string, string]> = {
  title: ['ROFL: a database for mental models', 'ROFL: ментальные модели, которые можно проверить'],
  about: ['ROFL is a database for mental models: a toolchain to externalize a model, query it, explain it and keep it up to date with reality.', 'ROFL: инструменты, чтобы вынести модель из головы, задавать ей вопросы, получать объяснения и держать её в согласии с реальностью.'],
  other: ['RU', 'EN'],
  try: ['Try it →', 'Попробовать →'],
  h1: ['A database for <em>mental models</em>.', 'Ментальные модели, которые <em>можно проверить</em>.'],
  lead: ['A toolchain to externalize a model, query it, explain it and keep it up to date with reality.', 'Набор инструментов, чтобы вынести модель из головы, задавать ей вопросы, получать объяснения и держать её в согласии с реальностью.'],
  tryNow: ['Try it now →', 'Попробовать →'],
  loop: ['// the loop · drawn by ROFL', '// цикл · нарисован самим ROFL'],
  runK: ['A first run', 'Первый запуск'],
  runH: ['Say it. Read it back. <em>See it.</em>', 'Расскажи. Перечитай. <em>Посмотри.</em>'],
  runL: ['You explain the system in your own words. An agent writes it down in sentences the engine reads as they stand, and ROFL draws it back. Then the scan of the code has its say.', 'Объясняешь агенту систему своими словами. Агент переводит это на формальный язык и дописывает сканеры для фактов. Затем факты можно визуализировать и увидеть, что не так.'],
  r1: ['// 01 · what you said', '// 01 · что ты сказал'],
  r2: ['// 02 · the model, in sentences', '// 02 · модель, предложениями'],
  r3: ['// 02 · the same model, in datalog', '// 02 · та же модель на datalog'],
  r4: ['// 03 · the live picture · press next', '// 03 · живая картинка · жми next'],
  noteK: ['A note from the author', 'От автора'],
  doorsK: ['Six doors', 'Шесть дверей'],
  doorsH: ['What you do with a model', 'Что делают с моделью'],
  rangeK: ['Range', 'Размах'],
  rangeH: ['From a single diagram to a <em>whole company</em>', 'От одной диаграммы до <em>целой компании</em>'],
  rangeL: ['From a single architecture diagram to a federation of ontologies across a company: its code, infrastructure and business rules. Each picture below is a notebook: facts, a few rules, and checks that keep the picture true.', 'От одной архитектурной диаграммы до федерации онтологий на всю компанию: код, инфраструктура и бизнес-правила. Каждая картинка ниже это ноутбук: факты, несколько правил и проверки, которые держат картинку правдивой.'],
  s1: ['// one thing · the states of a payment', '// одна вещь · состояния платежа'],
  s2: ['// a product · latency across two datacentres, from 100 traces', '// продукт · задержки между двумя датацентрами, по 100 трассам'],
  s3: ['// a company · two products on one platform, in five layers · drag to turn', '// компания · два продукта на одной платформе, пять слоёв · крути мышью'],
  soon: ['Next on this line: many such models federated across a company. In progress.', 'Дальше по этой линии: много таких моделей, связанных в федерацию на всю компанию. В работе.'],
  endK: ['Your move', 'Твой ход'],
  endH: ['Write your system down. <em>ROFL at what it really does.</em>', 'Запиши, как устроена твоя система.<br><em>И порофли над тем, что она делает на самом деле.</em>'],
  e1: ['// in the browser · nothing to install', '// в браузере · ничего не ставить'],
  e1s: ['Open the workbench, pick an example and change a fact. The picture and the checks follow.', 'Открой воркбенч, выбери пример и поменяй факт. Картинка и проверки пойдут следом.'],
  e2: ['// with your agent · one line', '// с агентом · одна строка'],
  e2b: ['What to tell your agent →', 'Что сказать агенту →'],
  course: ['Course', 'Курс'],
  from: ['Built from site/site.rofl.md', 'Собрано из site/site.rofl.md'],
  e1b: ['Open the workbench →', 'Открыть воркбенч →'],
};

/** the rows of a question of the notebook, each as its terms: a name bare, a string unquoted; `held`: its checks must hold (not before the snapshots are taken) */
function ask(question: string, held = true): string[][] {
  const r = runFile(MODEL);
  const line = r.cells.flatMap((c) => c.lines).find((l) => l.text.trim() === `? ${question}`);
  if (!line) throw new Error(`${MODEL}: no question ? ${question}`);
  const broken = r.cells.flatMap((c) => c.lines).filter((l) => l.kind === 'never' && l.verdict !== 'holds');
  if (held && broken.length) throw new Error(`${MODEL}: ${broken.map((l) => l.text).join(', ')} fails: see npm run nb -- site/site.rofl.md`);
  return line.answers.map((a) => [...a.literal.slice(a.literal.indexOf('(') + 1, -1).matchAll(/"((?:[^"\\]|\\.)*)"|([^,\s][^,]*)/g)].map((m) => m[1] ?? m[2].trim()));
}

/** the observed cell of the notebook rewritten: the pages built and the pages with a snapshot */
function observe(built: string[], shot: string[]) {
  const text = readFileSync(MODEL, 'utf8'), at = text.indexOf('<!-- observed -->'), from = text.indexOf('```rofl', at), to = text.indexOf('```', from + 7);
  const facts = [...built.map((p) => `\`${p}\` was built.`), ...shot.map((p) => `\`${p}\` has a snapshot.`)].join('\n');
  writeFileSync(MODEL, `${text.slice(0, from)}\`\`\`rofl\n${facts}\n${text.slice(to)}`);
}

const pages = ask('build(P, S, D)', false);
const built: string[] = [];
for (const [page, script, dir] of pages) {
  const r = spawnSync(process.execPath, [...process.execArgv, `${ROOT}${script}`, '--out', `${OUT}/${dir}`, '--standalone'], { stdio: 'inherit' });
  if (r.status === 0 && existsSync(`${OUT}/${dir}/index.html`)) built.push(page); else console.error(`site: ${page} (${script}) was not built`);
}

await snapshots(ask('snap(P, D, A)', false).filter(([p]) => built.includes(p) && !existsSync(`${SHOTS}${p}.jpg`)));
const shot = pages.map(([p]) => p).filter((p) => existsSync(`${SHOTS}${p}.jpg`));
observe(built, shot);

const doors = ask('door_card(N, W, S, R, V, P, D)').sort((a, b) => Number(a[0]) - Number(b[0]));
const bottom = ask('bottom(P, D, T)');
mkdirSync(`${OUT}/shots`, { recursive: true });
for (const [, w, , , , p] of doors) if (!existsSync(`${LAND}door-${w}.txt`)) cpSync(`${SHOTS}${p}.jpg`, `${OUT}/shots/${p}.jpg`);
cpSync(LAND, `${OUT}/land`, { recursive: true });
writeFileSync(`${OUT}/index.html`, page(doors, bottom, 'en'));
mkdirSync(`${OUT}/ru`, { recursive: true });
writeFileSync(`${OUT}/ru/index.html`, page(doors, bottom, 'ru'));
writeFileSync(`${OUT}/.nojekyll`, '');
console.log(`${OUT}: ${built.length} pages, ${doors.length} doors`);

/** a snapshot of each page's first screen, for its card */
async function snapshots(todo: string[][]) {
  if (!todo.length) return;
  let chromium: { launch(): Promise<any> };
  try { ({ chromium } = createRequire(import.meta.url)('playwright')); } catch { console.log(`site: no Playwright, no snapshot of ${todo.map(([p]) => p).join(', ')}`); return; }
  const { createServer } = await import('node:http');
  const TYPES: Record<string, string> = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.json': 'application/json', '.wasm': 'application/wasm', '.css': 'text/css', '.svg': 'image/svg+xml' };
  const server = createServer((q, s) => {
    let f = path.join(OUT, decodeURIComponent(new URL(q.url!, 'http://x').pathname));
    if (f.endsWith('/')) f += 'index.html';
    if (!existsSync(f)) { s.writeHead(404).end(); return; }
    s.writeHead(200, { 'content-type': TYPES[path.extname(f)] ?? 'application/octet-stream' }).end(readFileSync(f));
  }).listen(0);
  const port = (server.address() as { port: number }).port, browser = await chromium.launch();
  mkdirSync(SHOTS, { recursive: true });
  for (const [p, dir, at] of todo) {
    const tab = await browser.newPage({ viewport: { width: 1280, height: 800 } });
    await tab.goto(`http://localhost:${port}/${dir}/${at}`, { waitUntil: 'networkidle' }).catch(() => {});
    await tab.waitForTimeout(6000);
    await tab.screenshot({ path: `${SHOTS}${p}.jpg`, type: 'jpeg', quality: 70 });
    await tab.close();
  }
  await browser.close(); server.close();
}

/** the part of a land notebook between `<!-- NAME -->` and `<!-- /NAME -->`, as a person reads it */
function part(file: string, name: string): string {
  const t = readFileSync(`${LAND}${file}`, 'utf8'), from = t.indexOf(`<!-- ${name} -->`), to = t.indexOf(`<!-- /${name} -->`);
  if (from < 0 || to < 0) throw new Error(`${file}: no <!-- ${name} --> part`);
  return t.slice(from + name.length + 9, to).replace(/<a id="[^"]*"><\/a>/g, '').replace(/^> ?/gm, '').replace(/^```\w*$/gm, '').trim();
}

/** the main page in a language; the Russian one lies in ru/ over the same files (`<base>`), with its notebooks told `shown_in(ru)` */
function page(doors: string[][], bottom: string[][], lang: 'en' | 'ru'): string {
  const ru = lang === 'ru', say = (k: string) => WORDS[k][ru ? 1 : 0];
  /** a file of site/land, its `.ru.` twin on the Russian page where there is one */
  const land = (name: string) => { const twin = `${LAND}${name.replace(/\.(\w+)$/, '.ru.$1')}`; return ru && existsSync(twin) ? twin : `${LAND}${name}`; };
  const esc = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;');
  /** a door's text (site/land/door-VERB.txt) as a terminal: `$` a command, `#` a comment, `!` and FAILS red, `~` struck out */
  const term = (w: string) => `<pre class="term">${readFileSync(land(`door-${w}.txt`), 'utf8').trimEnd().split('\n').map((l) =>
    `<span class="${l.startsWith('$') ? 'cmd' : l.startsWith('#') ? 'rem' : l.startsWith('!') || /FAILS|exit 1/.test(l) ? 'bad' : l.startsWith('~') ? 'gone' : ''}">${esc(l.replace(/^[!~] /, ''))}</span>`).join('\n')}</pre>`;
  const door = ([n, verb, says, saysRu, verbRu, p, dir]: string[]) => `<a class="card" href="${esc(dir)}/"><span class="eye">// 0${esc(n)} · ${esc(dir)}</span>${existsSync(`${LAND}door-${verb}.txt`) ? term(verb) : `<img src="shots/${esc(p)}.jpg" alt="" loading="lazy">`}<span class="t">${ru ? `<i>${esc(verbRu[0])}</i>${esc(verbRu.slice(1))}` : esc(verb)} <i>→</i></span><span class="b">${esc(ru ? saysRu : says)}</span></a>`;
  const code = (name: string) => esc(part('first-run.rofl.md', name)).replace(/`([^`]+)`/g, '<b>$1</b>').replace(/\b(if|unless|not)\b|:-/g, '<s>$&</s>').replace(/^([A-Z][^\n]*:)$/gm, '<u>$1</u>');
  const nb = (file: string, cls = '', tour = '') => `<div class="nb ${cls}" data-nb="land/${file}" data-tour="${tour}"></div>`;
  return `<!doctype html>
<html lang="${lang}">${ru ? '\n<base href="../">' : ''}
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${say('title')}</title>
<meta name="description" content="${say('about')}">
<script>if (location.search) location.replace('workbench/' + location.search + location.hash);</script>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Rajdhani:wght@500;600;700&family=JetBrains+Mono:wght@400;500;600&family=Inter:wght@400;500&display=swap" rel="stylesheet">
<style>
${readFileSync(`${ROOT}playground/tokens.css`, 'utf8')}
:root { --bg-0: #02050a; --bg-2: #07101a; --fg-0: #e6f0fa; --fg-1: #a8bccc; --fg-2: #6b8093; --fg-4: #1f2a36;
  --base-bright: #2ee7c5; --focus: #00e5ff; --focus-dim: rgba(0, 229, 255, .1); --glow: rgba(0, 229, 255, .55);
  --display: 'Rajdhani', 'JetBrains Mono', sans-serif;
  --clip: polygon(0 0, calc(100% - 14px) 0, 100% 14px, 100% 100%, 14px 100%, 0 calc(100% - 14px)); }
* { box-sizing: border-box; }
body { margin: 0; color: var(--fg-1); font: 15px/1.6 var(--mono); background: var(--bg-0);
  background-image: linear-gradient(rgba(20, 184, 166, .04) 1px, transparent 1px), linear-gradient(90deg, rgba(20, 184, 166, .04) 1px, transparent 1px); background-size: 40px 40px; }
header { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 14px 32px; border-bottom: 1px solid var(--fg-4); background: rgba(2, 5, 10, .85); position: sticky; top: 0; z-index: 5; }
.logo { font: 700 20px var(--display); color: var(--fg-0); letter-spacing: .04em; text-decoration: none; }
.logo small { display: block; font: 500 10px var(--mono); color: var(--base-bright); letter-spacing: .12em; }
nav { display: flex; gap: 24px; align-items: center; }
nav a, footer a { font: 500 12px var(--mono); letter-spacing: .14em; text-transform: uppercase; color: var(--fg-2); text-decoration: none; }
nav a:hover, footer a:hover { color: var(--focus); }
a.cta { display: inline-block; white-space: nowrap; background: var(--focus); color: #001a22; padding: 8px 16px; font: 600 12px var(--mono); letter-spacing: .14em; text-transform: uppercase; text-decoration: none; clip-path: polygon(0 0, calc(100% - 8px) 0, 100% 8px, 100% 100%, 0 100%); }
main { max-width: 1200px; margin: 0 auto; padding: 0 32px 64px; }
section { padding: 72px 0 0; }
.kicker { font: 500 11px var(--mono); letter-spacing: .22em; text-transform: uppercase; color: var(--base-bright); margin: 0 0 18px; }
.kicker::before { content: ''; display: inline-block; width: 24px; height: 1px; background: var(--base-bright); vertical-align: middle; margin-right: 12px; }
h1 { font: 600 clamp(34px, 5.4vw, 68px)/1.02 var(--display); color: var(--fg-0); margin: 0 0 20px; letter-spacing: -.01em; }
h1 em, h2 em { font-style: normal; color: var(--focus); text-shadow: 0 0 24px var(--glow); }
h2 { font: 600 clamp(26px, 3.4vw, 40px)/1.1 var(--display); color: var(--fg-0); margin: 0 0 12px; }
.lead { font-size: 16px; max-width: 640px; margin: 0 0 16px; }
.hero { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.1fr); gap: 40px; align-items: center; }
.panel { background: rgba(7, 16, 26, .9); border: 1px solid var(--fg-4); clip-path: var(--clip); }
.panel > .eye { display: block; }
.eye { font: 500 10px var(--mono); letter-spacing: .2em; text-transform: uppercase; color: var(--base-bright); padding: 10px 16px; border-bottom: 1px solid var(--fg-4); }
.nb { min-height: 220px; overflow: hidden; }
.nb.bare .pbar, .nb .as, .nb.bare .detail { display: none; }
.nb .rofl-embed, .nb .rofl-pic { border: 0; margin: 0; background: transparent; }
.nb .rofl-pic .scene3d { height: 720px; }
.panel:has(.rofl-pic.full) { clip-path: none; } .nb:has(.rofl-pic.full) { overflow: visible; }
.nb .rofl-pic.full { background: var(--bg-0); } .nb .rofl-pic.full .scene3d { height: calc(100vh - 60px); }
.nb .sch .elab { stroke-width: 7px; fill: var(--fg-1); }
.run { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 24px; margin-top: 28px; }
.run .wide { grid-column: 1 / -1; }
.said { margin: 0; padding: 16px; color: var(--fg-0); font: 16px/1.6 var(--sans); }
pre.model { margin: 0; padding: 16px; font: 12.5px/1.65 var(--mono); white-space: pre-wrap; color: var(--fg-1); }
pre.model b { color: var(--focus); font-weight: 500; } pre.model s { color: var(--kw); text-decoration: none; } pre.model u { color: var(--fg-2); text-decoration: none; }
.note { max-width: 760px; font: 17px/1.7 var(--sans); color: var(--fg-1); border-left: 2px solid var(--base-bright); padding-left: 28px; }
.note p { margin: 0 0 18px; } .note p:first-of-type { color: var(--fg-0); font: 600 28px var(--display); }
.note em { font-style: normal; color: var(--focus); } .note mark { background: none; color: var(--fail); font-weight: 600; } .note a { color: var(--focus); text-decoration: underline; text-underline-offset: 3px; }
.note .sig { font: 500 12px var(--mono); letter-spacing: .14em; text-transform: uppercase; color: var(--fg-2); }
.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 320px), 1fr)); gap: 24px; margin-top: 28px; }
.card { position: relative; display: flex; flex-direction: column; background: rgba(7, 16, 26, .9); border: 1px solid var(--fg-4); clip-path: var(--clip); color: inherit; text-decoration: none; transition: border-color .15s, box-shadow .15s; }
.card:hover { border-color: var(--focus); box-shadow: inset 0 0 0 1px var(--focus), 0 0 32px rgba(0, 229, 255, .15); }
.card img { width: 100%; aspect-ratio: 16 / 10; object-fit: cover; object-position: top left; border-bottom: 1px solid var(--fg-4); background: var(--bg-2); opacity: .9; }
.card:hover img { opacity: 1; }
pre.term { margin: 0; aspect-ratio: 16 / 10; overflow: hidden; padding: 16px; font: 11.5px/1.7 var(--mono); white-space: pre-wrap; color: var(--fg-1); background: var(--bg-0); border-bottom: 1px solid var(--fg-4); }
pre.term .cmd { color: var(--fg-0); } pre.term .rem { color: var(--fg-2); } pre.term .bad { color: var(--fail); } pre.term .gone { color: var(--fg-2); text-decoration: line-through; text-decoration-color: var(--fail); font-size: 14px; line-height: 2.2; }
.t { font: 600 28px var(--display); color: var(--fg-0); padding: 14px 16px 2px; text-transform: capitalize; }
.t i { font-style: normal; color: var(--focus); }
.b { color: var(--fg-2); font-size: 13px; padding: 0 16px 18px; }
.scale { display: grid; gap: 24px; margin-top: 28px; }
.soon { margin-top: 24px; color: var(--fg-2); font-size: 13px; }
.end h2 { font-size: clamp(30px, 4.4vw, 56px); } .go { margin: 0; padding: 0 16px 20px; } a.cta.ghost { background: none; color: var(--focus); box-shadow: inset 0 0 0 1px var(--focus); }
footer { max-width: 1200px; margin: 0 auto; padding: 24px 32px 48px; border-top: 1px solid var(--fg-4); display: flex; flex-wrap: wrap; gap: 24px; }
@media (max-width: 860px) { .hero, .run { grid-template-columns: minmax(0, 1fr); } }
@media (max-width: 640px) { header { padding: 12px 16px; } nav a:not(.cta) { display: none; } main { padding: 0 16px 40px; } section { padding-top: 48px; } footer { padding: 24px 16px 40px; } .note { padding-left: 16px; } }
</style>
<header><a class="logo" href="${ru ? 'ru/' : './'}">ROFL<small>RELATION-ORIENTED FIXPOINT LANGUAGE</small></a>
<nav><a href="https://github.com/Disentinel/rofl">GitHub</a><a href="https://www.npmjs.com/package/@grafema/rofl">npm</a><a href="${ru ? './' : 'ru/'}">${say('other')}</a><a class="cta" href="${esc(doors[0][6])}/">${say('try')}</a></nav></header>
<main>
<section class="hero">
<div>
<p class="kicker">Reality → Ontology → Facts → Logic</p>
<h1>${say('h1')}</h1>
<p class="lead">${say('lead')}</p>
<a class="cta" href="${esc(doors[0][6])}/">${say('tryNow')}</a>
</div>
<div class="panel"><span class="eye">${say('loop')}</span>${nb('loop.rofl.md', 'bare')}</div>
</section>
<section>
<p class="kicker">${say('runK')}</p>
<h2>${say('runH')}</h2>
<p class="lead">${say('runL')}</p>
<div class="run">
<div class="panel wide"><span class="eye">${say('r1')}</span><p class="said">${esc(part('first-run.rofl.md', ru ? 'said-ru' : 'said')).replace(/\n/g, ' ')}</p></div>
<div class="panel"><span class="eye">${say('r2')}</span><pre class="model">${code('model')}</pre></div>
<div class="panel"><span class="eye">${say('r3')}</span><pre class="model">${code('datalog')}</pre></div>
<div class="panel wide"><span class="eye">${say('r4')}</span>${nb('first-run.rofl.md', '', 'run')}</div>
</div>
</section>
<section>
<p class="kicker">${say('noteK')}</p>
<div class="note">
${readFileSync(`${LAND}note.${lang}.html`, 'utf8').trim()}
</div>
</section>
<section>
<p class="kicker">${say('doorsK')}</p>
<h2>${say('doorsH')}</h2>
<div class="grid">${doors.map(door).join('')}</div>
</section>
<section>
<p class="kicker">${say('rangeK')}</p>
<h2>${say('rangeH')}</h2>
<p class="lead">${say('rangeL')}</p>
<div class="scale">
<div class="panel"><span class="eye">${say('s1')}</span>${nb('scale-states.rofl.md', 'bare')}</div>
<div class="panel"><span class="eye">${say('s2')}</span>${nb('scale-latency.rofl.md', '', 'profile')}</div>
<div class="panel"><span class="eye">${say('s3')}</span>${nb('scale-platform.rofl.md', '', 'borders')}</div>
</div>
<p class="soon">${say('soon')}</p>
</section>
<section class="end">
<p class="kicker">${say('endK')}</p>
<h2>${say('endH')}</h2>
<div class="run">
<div class="panel"><span class="eye">${say('e1')}</span><p class="said">${say('e1s')}</p><p class="go"><a class="cta" href="${esc(doors[0][6])}/">${say('e1b')}</a></p></div>
<div class="panel"><span class="eye">${say('e2')}</span><pre class="model"><b>$</b> npm install -g @grafema/rofl
<b>$</b> rofl-nb model.rofl.md</pre><p class="go"><a class="cta ghost" href="guide/AGENTS.html">${say('e2b')}</a></p></div>
</div>
</section>
</main>
<footer>${bottom.map(([, dir, title]) => `<a href="${esc(dir)}/">${esc(title)}</a>`).join('')}<a href="https://github.com/Disentinel/rofl">GitHub</a><a href="https://www.npmjs.com/package/@grafema/rofl">npm</a><a href="https://marketplace.visualstudio.com/items?itemName=GrafemaLabs.rofl">VS Code</a><a href="course/">${say('course')}</a><a href="https://github.com/Disentinel/rofl/blob/main/site/site.rofl.md">${say('from')}</a></footer>
<script type="module">
import { mount } from './workbench/lib/embed.js';
for (const el of document.querySelectorAll('[data-nb]')) fetch(el.dataset.nb).then((r) => r.text()).then((t) => mount(el, ${ru ? "t.replace('shown_in(en).', 'shown_in(ru).')" : 't'})).then((m) => el.dataset.tour && m.go([el.dataset.tour, 1])).catch((e) => { el.textContent = String(e); });
</script>
</html>
`;
}
