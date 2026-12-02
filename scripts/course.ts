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
const si = argv.indexOf('--serve');
if (si >= 0) serve(Number(/^\d+$/.test(argv[si + 1] ?? '') ? argv[si + 1] : 8080));
else build();

function build() {
  rmSync(OUT, { recursive: true, force: true });
  mkdirSync(`${OUT}/lib`, { recursive: true }); mkdirSync(`${OUT}/lessons`, { recursive: true }); mkdirSync(`${OUT}/vscode`, { recursive: true });
  emitAll(ROOT, `${OUT}/lib`, ['workbench/course.ts']);
  for (const f of FILES) { mkdirSync(path.dirname(`${OUT}/${f}`), { recursive: true }); copyFileSync(`${ROOT}${f}`, `${OUT}/${f}`); }
  copyFileSync(`${ROOT}vscode/rofl.tmLanguage.json`, `${OUT}/vscode/rofl.tmLanguage.json`);
  copyFileSync(wasmScanner(ROOT), `${OUT}/oxc_scan.wasm`);
  const lessons = readdirSync(SRC).filter((f) => f.endsWith('.rofl.md')).sort().map((file) => {
    const text = readFileSync(`${SRC}${file}`, 'utf8'); copyFileSync(`${SRC}${file}`, `${OUT}/lessons/${file}`);
    for (const c of parseFront(text).code) { mkdirSync(path.dirname(`${OUT}/lessons/${c}`), { recursive: true }); copyFileSync(`${SRC}${c}`, `${OUT}/lessons/${c}`); }
    // the lesson's sentences as the engine reads them, for the reader who asks what the code looks like
    copyFileSync(readWorldMd(`${SRC}${file}`).rofl, `${OUT}/lessons/${file.replace(/\.rofl\.md$/, '.code.rofl')}`);
    return { file, title: /^# (.*)$/m.exec(text)?.[1] ?? file, part: PARTS[file.split('-')[0]] ?? file.split('-')[0] };
  });
  // the chapters of the book Executable Knowledge, word for word, each before the lesson its front matter names (`before:`)
  const BOOK = `${SRC}book/`, chapters = existsSync(BOOK) ? readdirSync(BOOK).filter((f) => f.endsWith('.md')).sort() : [];
  if (chapters.length) mkdirSync(`${OUT}/lessons/book`, { recursive: true });
  const items: { file: string; title: string; part: string; chapter?: string }[] = [...lessons];
  for (const f of chapters) {
    const text = readFileSync(`${BOOK}${f}`, 'utf8'), at = items.findIndex((l) => l.file === /^before: (.*)$/m.exec(text)?.[1]);
    const [, n, title] = /^# (\d+)\. (.*)$/m.exec(text) ?? ['', f, f];
    copyFileSync(`${BOOK}${f}`, `${OUT}/lessons/book/${f}`);
    items.splice(at < 0 ? items.length : at, 0, { file: `book/${f}`, title, part: at < 0 ? items[items.length - 1].part : items[at].part, chapter: n });
  }
  if (existsSync(`${BOOK}img`)) cpSync(`${BOOK}img`, `${OUT}/lessons/book/img`, { recursive: true });   // the chapters' pictures, `![..](img/x.png)`
  writeFileSync(`${OUT}/lessons/index.json`, JSON.stringify(items));
  const page = readFileSync(`${ROOT}workbench/course.html`, 'utf8');
  writeFileSync(`${OUT}/index.html`, argv.includes('--standalone') ? `<!doctype html>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">\n${page}` : page);
  console.log(`${OUT}: ${lessons.length} lessons, ${chapters.length} chapters of the book`);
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
