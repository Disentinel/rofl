// npm run site -- [--out DIR]   the whole site of disentinel.github.io/rofl in one directory (_site by default), what the Pages workflow
// publishes. Its catalog is the notebook site/site.rofl.md: each page a fact, built by the script it names into the folder it names. After
// the builds the notebook is told which pages were built and which have a snapshot (site/shots/), its `never` checks must hold, and the main
// page is written from its answers. A snapshot missing from site/shots/ is taken with Playwright when it is installed; delete one to retake it.
// A link to the old root (`?gh=`, `?url=`, the GitHub sign-in's return) is sent on to the workbench with its query.
import { createRequire } from 'node:module';
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import * as path from 'node:path';
import { runFile } from '../notebook/cli.ts';

const ROOT = new URL('..', import.meta.url).pathname, MODEL = `${ROOT}site/site.rofl.md`, SHOTS = `${ROOT}site/shots/`;
const argv = process.argv.slice(2), oi = argv.indexOf('--out');
const OUT = path.resolve(oi >= 0 ? argv[oi + 1] : `${ROOT}_site`);

/** the rows of a question of the notebook, each as its terms: a name bare, a string unquoted */
function ask(question: string): string[][] {
  const r = runFile(MODEL);
  const line = r.cells.flatMap((c) => c.lines).find((l) => l.text.trim() === `? ${question}`);
  if (!line) throw new Error(`${MODEL}: no question ? ${question}`);
  const broken = r.cells.flatMap((c) => c.lines).filter((l) => l.kind === 'never' && l.verdict !== 'holds');
  if (broken.length) throw new Error(`${MODEL}: ${broken.map((l) => l.text).join(', ')} fails: see npm run nb -- site/site.rofl.md`);
  return line.answers.map((a) => [...a.literal.slice(a.literal.indexOf('(') + 1, -1).matchAll(/"((?:[^"\\]|\\.)*)"|([^,\s][^,]*)/g)].map((m) => m[1] ?? m[2].trim()));
}

/** the observed cell of the notebook rewritten: the pages built and the pages with a snapshot */
function observe(built: string[], shot: string[]) {
  const text = readFileSync(MODEL, 'utf8'), at = text.indexOf('<!-- observed -->'), from = text.indexOf('```rofl', at), to = text.indexOf('```', from + 7);
  const facts = [...built.map((p) => `\`${p}\` was built.`), ...shot.map((p) => `\`${p}\` has a snapshot.`)].join('\n');
  writeFileSync(MODEL, `${text.slice(0, from)}\`\`\`rofl\n${facts}\n${text.slice(to)}`);
}

const pages = ask('build(P, S, D)');
const built: string[] = [];
for (const [page, script, dir] of pages) {
  const r = spawnSync(process.execPath, [...process.execArgv, `${ROOT}${script}`, '--out', `${OUT}/${dir}`, '--standalone'], { stdio: 'inherit' });
  if (r.status === 0 && existsSync(`${OUT}/${dir}/index.html`)) built.push(page); else console.error(`site: ${page} (${script}) was not built`);
}

await snapshots(ask('snap(P, D, A)').filter(([p]) => built.includes(p) && !existsSync(`${SHOTS}${p}.jpg`)));
const shot = pages.map(([p]) => p).filter((p) => existsSync(`${SHOTS}${p}.jpg`));
observe(built, shot);

const cards = ask('card(N, P, T, D, B)').sort((a, b) => Number(a[0]) - Number(b[0]));
const quick = ask('quick(L, D, A, T)').sort((a, b) => a[0].localeCompare(b[0])), bottom = ask('bottom(P, D, T)');
mkdirSync(`${OUT}/shots`, { recursive: true });
for (const [, p] of cards) cpSync(`${SHOTS}${p}.jpg`, `${OUT}/shots/${p}.jpg`);
writeFileSync(`${OUT}/index.html`, page(cards, quick, bottom));
writeFileSync(`${OUT}/.nojekyll`, '');
console.log(`${OUT}: ${built.length} pages, ${quick.length} quick links`);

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

function page(cards: string[][], quick: string[][], bottom: string[][]): string {
  const esc = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;');
  const card = ([n, p, title, dir, blurb]: string[]) => `<a class="card" href="${esc(dir)}/"><span class="eye">// 0${esc(n)} · ${esc(dir)}</span><img src="shots/${esc(p)}.jpg" alt="" loading="lazy"><span class="t">${esc(title)} <i>→</i></span><span class="b">${esc(blurb)}</span></a>`;
  const chip = ([, dir, at, title]: string[]) => `<a class="chip" href="${esc(dir)}/${esc(at)}">${esc(title)}</a>`;
  return `<!doctype html>
<html lang="ru">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ROFL</title>
<meta name="description" content="ROFL: модель большой кодовой базы, которая отвечает на вопросы с доказательством.">
<script>if (location.search) location.replace('workbench/' + location.search + location.hash);</script>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=Rajdhani:wght@500;600;700&family=JetBrains+Mono:wght@400;500;600&family=Inter:wght@400;500&display=swap" rel="stylesheet">
<style>
:root { --bg-0: #02050a; --bg-1: #050a13; --bg-2: #07101a; --fg-0: #e6f0fa; --fg-1: #a8bccc; --fg-2: #6b8093; --fg-4: #1f2a36;
  --base: #14b8a6; --base-bright: #2ee7c5; --focus: #00e5ff; --focus-dim: rgba(0, 229, 255, .1); --glow: rgba(0, 229, 255, .55);
  --display: 'Rajdhani', 'JetBrains Mono', sans-serif; --mono: 'JetBrains Mono', ui-monospace, monospace; --ui: 'Inter', system-ui, sans-serif;
  --clip: polygon(0 0, calc(100% - 14px) 0, 100% 14px, 100% 100%, 14px 100%, 0 calc(100% - 14px)); }
* { box-sizing: border-box; }
body { margin: 0; color: var(--fg-1); font: 15px/1.6 var(--mono); background: var(--bg-0);
  background-image: linear-gradient(rgba(20, 184, 166, .04) 1px, transparent 1px), linear-gradient(90deg, rgba(20, 184, 166, .04) 1px, transparent 1px); background-size: 40px 40px; }
header { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 14px 32px; border-bottom: 1px solid var(--fg-4); background: rgba(2, 5, 10, .85); position: sticky; top: 0; z-index: 2; }
.logo { font: 700 20px var(--display); color: var(--fg-0); letter-spacing: .04em; text-decoration: none; }
.logo small { display: block; font: 500 10px var(--mono); color: var(--base-bright); letter-spacing: .2em; }
nav { display: flex; gap: 24px; align-items: center; }
nav a { font: 500 12px var(--mono); letter-spacing: .14em; text-transform: uppercase; color: var(--fg-2); text-decoration: none; }
nav a:hover { color: var(--focus); }
nav a.cta { white-space: nowrap; background: var(--focus); color: #001a22; padding: 8px 16px; font-weight: 600; clip-path: polygon(0 0, calc(100% - 8px) 0, 100% 8px, 100% 100%, 0 100%); }
main { max-width: 1200px; margin: 0 auto; padding: 72px 32px 64px; }
.kicker { font: 500 11px var(--mono); letter-spacing: .22em; text-transform: uppercase; color: var(--base-bright); margin: 0 0 18px; }
.kicker::before { content: ''; display: inline-block; width: 24px; height: 1px; background: var(--base-bright); vertical-align: middle; margin-right: 12px; }
h1 { font: 600 clamp(32px, 7.5vw, 80px)/1.02 var(--display); overflow-wrap: anywhere; color: var(--fg-0); margin: 0 0 20px; letter-spacing: -.01em; }
h1 em { font-style: normal; color: var(--focus); text-shadow: 0 0 24px var(--glow); }
.lead { font-size: 16px; color: var(--fg-1); max-width: 640px; margin: 0 0 32px; }
.lead b { color: var(--fg-0); font-weight: 600; } .lead s { text-decoration: none; color: var(--focus); }
.chips { display: flex; flex-wrap: wrap; gap: 10px; margin: 0 0 56px; }
.chip { border: 1px solid rgba(0, 229, 255, .35); color: var(--focus); background: var(--focus-dim); text-decoration: none; padding: 7px 14px; font: 500 12px var(--mono); letter-spacing: .06em; clip-path: polygon(0 0, calc(100% - 6px) 0, 100% 6px, 100% 100%, 6px 100%, 0 calc(100% - 6px)); }
.chip:hover { background: var(--focus); color: #001a22; }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 480px), 1fr)); gap: 24px; }
.card { position: relative; display: flex; flex-direction: column; background: rgba(7, 16, 26, .9); border: 1px solid var(--fg-4); clip-path: var(--clip); color: inherit; text-decoration: none; transition: border-color .15s, box-shadow .15s; }
.card:hover { border-color: var(--focus); box-shadow: inset 0 0 0 1px var(--focus), 0 0 32px rgba(0, 229, 255, .15); }
.eye { font: 500 10px var(--mono); letter-spacing: .2em; text-transform: uppercase; color: var(--base-bright); padding: 10px 16px; border-bottom: 1px solid var(--fg-4); }
.card img { width: 100%; aspect-ratio: 16 / 10; object-fit: cover; object-position: top left; border-bottom: 1px solid var(--fg-4); background: var(--bg-2); opacity: .9; }
.card:hover img { opacity: 1; }
.t { font: 600 26px var(--display); color: var(--fg-0); padding: 14px 16px 2px; }
.t i { font-style: normal; color: var(--focus); }
.b { color: var(--fg-2); font-size: 13px; padding: 0 16px 18px; }
footer { max-width: 1200px; margin: 0 auto; padding: 24px 32px 48px; border-top: 1px solid var(--fg-4); display: flex; flex-wrap: wrap; gap: 24px; }
footer a { font: 500 11px var(--mono); letter-spacing: .14em; text-transform: uppercase; color: var(--fg-2); text-decoration: none; }
footer a:hover { color: var(--focus); }
@media (max-width: 640px) { header { padding: 12px 16px; } nav a:not(.cta) { display: none; } main { padding: 40px 16px; } footer { padding: 24px 16px 40px; } }
</style>
<header><a class="logo" href="./">ROFL<small>RELATION-ORIENTED FIXPOINT LANGUAGE</small></a>
<nav><a href="https://github.com/Disentinel/rofl">GitHub</a><a href="https://grafema.dev">Grafema</a><a class="cta" href="${esc(cards[0][3])}/">Открыть →</a></nav></header>
<main>
<p class="kicker">ROFL · движок Grafema · модели на Datalog</p>
<h1>Код как модель, <em>ответ с доказательством.</em></h1>
<p class="lead"><b>Почему так, почему нет, что сломается, если убрать.</b> ROFL держит модель большой кодовой базы и отвечает на вопросы с доказательством, а где данных не хватает, честно говорит «неизвестно, и вот почему». <s>//</s> Правила пишутся почти предложениями, картинки выводятся из ответов.</p>
<div class="chips">${quick.map(chip).join('')}</div>
<div class="grid">${cards.map(card).join('')}</div>
</main>
<footer>${bottom.map(([, dir, title]) => `<a href="${esc(dir)}/">${esc(title)}</a>`).join('')}<a href="https://github.com/Disentinel/rofl">GitHub</a><a href="https://www.npmjs.com/package/@grafema/rofl">npm</a><a href="https://marketplace.visualstudio.com/items?itemName=GrafemaLabs.rofl">VS Code</a><a href="https://github.com/Disentinel/rofl/blob/main/site/site.rofl.md">// собрано ноутбуком site/site.rofl.md</a></footer>
</html>
`;
}
