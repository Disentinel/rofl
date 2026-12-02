// npm run course -- [--out DIR]   the course as static files (course/dist by default): each lesson of examples/course/ a notebook, read
// by workbench/course.ts and run in the page; the vocabularies they read beside them. Serve the directory with any web server.
import { copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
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
writeFileSync(`${OUT}/lessons/index.json`, JSON.stringify(lessons));
const page = readFileSync(`${ROOT}workbench/course.html`, 'utf8');
writeFileSync(`${OUT}/index.html`, argv.includes('--standalone') ? `<!doctype html>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">\n${page}` : page);
console.log(`${OUT}: ${lessons.length} lessons`);
