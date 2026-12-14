// npm run course -- [--out DIR]   the course as static files (course/dist by default): each lesson of examples/course/ a notebook, read
// by workbench/course.ts and run in the page; the vocabularies they read beside them. Serve the directory with any web server.
// `-- --serve [PORT]` serves it (8080) and builds it again on every save in examples/course/ or workbench/; the open page reloads.
import { spawnSync } from 'node:child_process';
import { createServer, type ServerResponse } from 'node:http';
import { watch } from 'node:fs';
import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import * as path from 'node:path';
import { emitAll, wasmScanner } from './emit.ts';
import { FILES } from '../workbench/bench.ts';
import { readWorldMd } from './sentences.ts';
import { parseFront } from '../notebook/front.ts';

const ROOT = new URL('..', import.meta.url).pathname, SRC = `${ROOT}examples/course/`;
const argv = process.argv.slice(2), oi = argv.indexOf('--out');
const OUT = path.resolve(oi >= 0 ? argv[oi + 1] : `${ROOT}course/dist`);
// the parts, by the first number of a lesson's file name
const PARTS: Record<string, string> = { 0: 'Зачем', 1: 'На чём стоит', 2: 'Язык', 3: 'Правильные правила', 4: 'Движок', 5: 'Применения', 6: 'Перспективы' };
/** A page of notebooks in the course's shell, built into `out`: each entry a notebook of `src` under its part, numbered by `label` if it has one
 *  (else by the part's place, P.N), the page named `title`. The course is one such page, the gallery of pictures (scripts/showcase.ts) another. */
export type Entry = { file: string; part: string; label?: string };
export function site(src: string, out: string, entries: Entry[], title?: string) {
  rmSync(out, { recursive: true, force: true });
  mkdirSync(`${out}/lib`, { recursive: true }); mkdirSync(`${out}/lessons`, { recursive: true }); mkdirSync(`${out}/vscode`, { recursive: true });
  emitAll(ROOT, `${out}/lib`, ['workbench/course.ts']);
  for (const f of FILES) { mkdirSync(path.dirname(`${out}/${f}`), { recursive: true }); copyFileSync(`${ROOT}${f}`, `${out}/${f}`); }
  copyFileSync(`${ROOT}vscode/rofl.tmLanguage.json`, `${out}/vscode/rofl.tmLanguage.json`);
  copyFileSync(wasmScanner(ROOT), `${out}/oxc_scan.wasm`);
  // a notebook is served where it lies in the tree, so that the files it reads beside it (`reads:`, `code:`) are where it says they are
  const at = (f: string) => path.relative(ROOT, f), put = (f: string) => { const to = `${out}/lessons/${at(f)}`; mkdirSync(path.dirname(to), { recursive: true }); copyFileSync(f, to); };
  const beside = (f: string, seen = new Set<string>()): void => {
    if (seen.has(f) || !existsSync(f)) return; seen.add(f); put(f);
    if (f.endsWith('.rofl.md')) { const front = parseFront(readFileSync(f, 'utf8')); for (const r of [...front.code, ...front.reads]) if (!/^@|^"?@|^rofl:/.test(r)) beside(path.resolve(path.dirname(f), r), seen); }
  };
  const lessons = entries.map(({ file, part, label }) => {
    const text = readFileSync(`${src}${file}`, 'utf8'); beside(`${src}${file}`);
    // the files a tour step shows in a pane, read from the page's root as their path in the tree says
    for (const [, f] of text.matchAll(/step_code\(\w+, \d+, "([^"]+)"/g)) if (existsSync(ROOT + f)) { mkdirSync(path.dirname(`${out}/${f}`), { recursive: true }); copyFileSync(ROOT + f, `${out}/${f}`); }
    // the lesson's sentences as the engine reads them, for the reader who asks what the code looks like
    copyFileSync(readWorldMd(`${src}${file}`).rofl, `${out}/lessons/${at(src + file).replace(/\.rofl\.md$/, '.code.rofl')}`);
    return { file, path: at(src + file), title: /^# (.*)$/m.exec(text)?.[1] ?? file, part, ...(label && { label }) };
  });
  // the chapters of the book Executable Knowledge, word for word, each before the lesson its front matter names (`before:`)
  const BOOK = `${src}book/`, chapters = existsSync(BOOK) ? readdirSync(BOOK).filter((f) => f.endsWith('.md')).sort() : [];
  const items: { file: string; path: string; title: string; part: string; label?: string; chapter?: string }[] = [...lessons];
  for (const f of chapters) {
    const text = readFileSync(`${BOOK}${f}`, 'utf8'), k = items.findIndex((l) => l.file === /^before: (.*)$/m.exec(text)?.[1]);
    const [, n, name] = /^# (\d+)\. (.*)$/m.exec(text) ?? ['', f, f];
    put(`${BOOK}${f}`);
    items.splice(k < 0 ? items.length : k, 0, { file: `book/${f}`, path: at(`${BOOK}${f}`), title: name, part: k < 0 ? items[items.length - 1].part : items[k].part, chapter: n });
  }
  if (existsSync(`${BOOK}img`)) cpSync(`${BOOK}img`, `${out}/lessons/${at(BOOK)}img`, { recursive: true });   // the chapters' pictures, `![..](img/x.png)`
  writeFileSync(`${out}/lessons/index.json`, JSON.stringify(items));
  const course = readFileSync(`${ROOT}workbench/course.html`, 'utf8'), page = title ? course.replace(/<title>[^<]*<\/title>/, `<title>${title}</title>`).replace('ROFL · курс', title) : course;
  writeFileSync(`${out}/index.html`, argv.includes('--standalone') ? `<!doctype html>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">\n${page}` : page);
  console.log(`${out}: ${lessons.length} notebooks${chapters.length ? `, ${chapters.length} chapters of the book` : ''}`);
}

if (process.argv[1] === new URL(import.meta.url).pathname) {
  const si = argv.indexOf('--serve');
  if (si >= 0) serve(Number(/^\d+$/.test(argv[si + 1] ?? '') ? argv[si + 1] : 8080));
  else site(SRC, OUT, readdirSync(SRC).filter((f) => f.endsWith('.rofl.md')).sort().map((file) => ({ file, part: PARTS[file.split('-')[0]] ?? file.split('-')[0] })));
}

function serve(port: number) {
  const again = () => spawnSync(process.execPath, [...process.execArgv, new URL(import.meta.url).pathname, '--standalone', '--out', OUT], { stdio: 'inherit' }).status === 0;
  again();
  const pages = new Set<ServerResponse>();
  const TYPES: Record<string, string> = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.json': 'application/json', '.wasm': 'application/wasm', '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.webp': 'image/webp', '.gif': 'image/gif', '.svg': 'image/svg+xml' };
  createServer((req, res) => {
    const url = new URL(req.url ?? '/', 'http://x').pathname;
    if (url === '/reload') { res.writeHead(200, { 'content-type': 'text/event-stream' }); pages.add(res); req.on('close', () => pages.delete(res)); return; }
    const file = path.join(OUT, decodeURIComponent(url === '/' ? '/index.html' : url));
    if (!file.startsWith(OUT)) { res.writeHead(403).end(); return; }
    let body: Buffer;
    try { body = readFileSync(file); } catch { res.writeHead(404).end(); return; }
    if (file.endsWith('index.html')) body = Buffer.concat([body, Buffer.from(`<script>new EventSource('/reload').onmessage = () => location.reload();</script>`)]);
    res.writeHead(200, { 'content-type': TYPES[path.extname(file)] ?? 'text/plain; charset=utf-8', 'cache-control': 'no-store' }).end(body);
  }).listen(port, () => console.log(`http://localhost:${port}/  (saves in examples/course/ and workbench/ rebuild it)`));
  let timer: NodeJS.Timeout | undefined;
  const changed = () => { clearTimeout(timer); timer = setTimeout(() => { if (again()) for (const p of pages) p.write('data: reload\n\n'); }, 200); };
  for (const dir of [SRC, `${ROOT}workbench/`]) watch(dir, { recursive: true }, (_, f) => { if (f && !f.includes('dist')) changed(); });
}
