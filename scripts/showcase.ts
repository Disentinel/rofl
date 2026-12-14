// npm run showcase -- [--out DIR] [--standalone]   every picture kind of the library, each drawn by its own example of examples/visual/, in the
// course's shell (showcase/dist); first the notebook examples/visual/genui.rofl.md, what the kinds can do. Before the page is built every
// example is opened in Chromium and what it did is written into that notebook as facts (its `<!-- observed -->` cell): drawn or broken, the
// marks a tour can light, the share of its cell it fills, whether it spills at phone width, the texts it writes. Without Playwright the
// facts already in the notebook stay and the run says so.
import { createRequire } from 'node:module';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import * as path from 'node:path';
import { site, type Entry } from './course.ts';
import { FAMILY } from '../notebook/draw.ts';

const ROOT = new URL('..', import.meta.url).pathname, SRC = `${ROOT}examples/visual/`, MODEL = 'genui.rofl.md';
const argv = process.argv.slice(2), oi = argv.indexOf('--out');
const OUT = path.resolve(oi >= 0 ? argv[oi + 1] : `${ROOT}showcase/dist`);
const PART: Record<string, string> = { blocks: 'Объём', scene: 'Объём', terrain: 'Объём', lesson: 'Уроки и сцены', stage: 'Уроки и сцены', space: 'Пространство', time: 'Время',
  table: 'Таблицы и графики', notation: 'Нотация', graph: 'Графы', argument: 'Графы', flowchart: 'Графы' };

const kindOf = (text: string) => /^draw (\w+)/m.exec(text)?.[1] ?? 'graph';
const name = (file: string) => '`' + file.replace(/\.rofl\.md$/, '').replace(/-/g, '_') + '`';
// the atlas is a page of its own (npm run atlas), not a picture a notebook draws
const files = readdirSync(SRC).filter((f) => f.endsWith('.rofl.md') && f !== MODEL && f !== 'atlas-tour.rofl.md').map((file) => ({ file, text: readFileSync(`${SRC}${file}`, 'utf8') }))
  .map((x) => ({ ...x, kind: kindOf(x.text) })).sort((a, b) => order(a.kind) - order(b.kind) || a.file.localeCompare(b.file));
function order(kind: string) { const fams = Object.keys(PART); return fams.indexOf((FAMILY as Record<string, string>)[kind] ?? kind) * 100 + Object.keys(FAMILY).indexOf(kind); }
const entries: Entry[] = [{ file: MODEL, part: 'Что умеет', label: '∑' }, ...files.map(({ file, kind }) => ({ file, part: PART[(FAMILY as Record<string, string>)[kind] ?? kind] ?? kind, label: kind }))];

site(SRC, OUT, entries, 'ROFL · витрина');
const seen = await observe();
if (seen) {
  const facts = [
    ...Object.entries(FAMILY).map(([k, f]) => `\`${k}\` is of the family \`${f}\`.`),
    ...files.flatMap(({ file, text, kind }) => [`${name(file)} draws the kind \`${kind}\`.`, ...(/"@tour"/.test(text) ? [`${name(file)} tours its picture.`] : []),
      ...(/^never /m.test(text) ? [`${name(file)} checks itself.`] : [])]),
    ...seen.flatMap((s) => [`${name(s.file)} lights ${s.marks} marks.`, ...(s.fill === undefined ? [] : [`${name(s.file)} fills ${s.fill} percent of its cell.`]),
      ...(s.spills ? [`${name(s.file)} spills at phone width.`] : []), ...s.texts.map((t) => `${name(s.file)} writes its picture as ${JSON.stringify(t)}.`),
      ...(s.error ? [`${name(s.file)} breaks with ${JSON.stringify(s.error.slice(0, 120))}.`] : [])]),
  ];
  const model = readFileSync(`${SRC}${MODEL}`, 'utf8');
  writeFileSync(`${SRC}${MODEL}`, model.replace(/(<!-- observed -->\n```rofl\n)[\s\S]*?\n```/, `$1${facts.join('\n')}\n\`\`\``));
  site(SRC, OUT, entries, 'ROFL · витрина');
}

type Seen = { file: string; marks: number; fill?: number; spills: boolean; texts: string[]; error?: string };
/** Each example opened in Chromium, at a laptop's width and at a phone's, and what it drew. */
async function observe(): Promise<Seen[] | undefined> {
  let chromium: { launch(): Promise<any> };
  try { ({ chromium } = createRequire(import.meta.url)('playwright')); } catch { console.log('showcase: no Playwright, the observed facts of genui.rofl.md stay as they were'); return; }
  const browser = await chromium.launch(), out: Seen[] = [], queue = [...files];
  const TYPES: Record<string, string> = { '.js': 'text/javascript', '.html': 'text/html; charset=utf-8', '.json': 'application/json', '.wasm': 'application/wasm' };
  const page = async (width: number, height: number) => {
    const p = await browser.newPage({ viewport: { width, height } });
    await p.route('http://showcase.test/**', (r: any) => { const f = path.join(OUT, decodeURIComponent(new URL(r.request().url()).pathname));
      return existsSync(f) ? r.fulfill({ status: 200, body: readFileSync(f), contentType: TYPES[path.extname(f)] ?? 'text/plain; charset=utf-8' }) : r.fulfill({ status: 404, body: '' }); });
    return p;
  };
  const look = async (p: any, file: string) => {
    const errors: string[] = [], on = (e: Error) => errors.push(e.message); p.on('pageerror', on);
    await p.goto(`http://showcase.test/index.html#${file}`);
    await p.waitForFunction(() => document.querySelector('#stage .rofl-pic .stage > *, #stage .err'), null, { timeout: 30000 }).catch(() => errors.push('nothing drawn in 30 s'));
    // a picture over code is drawn once the model has run over it, which in the page takes tens of seconds
    await p.waitForFunction(() => document.querySelector('#stage [data-mark], #stage g.node, #stage .err'), null, { timeout: 60000 }).catch(() => {});
    await p.waitForTimeout(2500);
    const got = await p.evaluate(() => {
      const stage = document.querySelector<HTMLElement>('#stage .rofl-pic .stage'), err = document.querySelector('#stage .err')?.textContent ?? '';
      const marks = document.querySelectorAll('#stage [data-mark], #stage g.node[data-id], #stage g[data-s][data-t]').length;
      const texts = [...document.querySelectorAll('#stage details.as > summary')].map((s) => (s.textContent ?? '').replace(/^as /, '').replace(/ .*/, ''));
      if (!stage) return { marks, texts, err };
      const r = stage.getBoundingClientRect(); let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
      for (const e of stage.querySelectorAll('[data-mark], g.node, g.edge, text, rect, path, circle, ellipse, polygon, line, image, canvas, td, th, li, .body')) {
        const b = e.getBoundingClientRect(); if (!b.width && !b.height) continue;
        x0 = Math.min(x0, Math.max(b.left, r.left)); y0 = Math.min(y0, Math.max(b.top, r.top)); x1 = Math.max(x1, Math.min(b.right, r.right)); y1 = Math.max(y1, Math.min(b.bottom, r.bottom));
      }
      const fill = isFinite(x0) && r.width && r.height ? Math.round(100 * Math.max(0, x1 - x0) * Math.max(0, y1 - y0) / (r.width * r.height)) : 0;
      const spills = document.documentElement.scrollWidth > innerWidth + 2 || stage.scrollWidth > stage.clientWidth + 2;
      return { marks, texts, err, fill, spills };
    });
    p.off('pageerror', on);
    return { ...got, error: got.err || errors[0] };
  };
  // a few pages at once: each example is opened twice and waited on, and the waiting is most of it
  await Promise.all(Array.from({ length: 4 }, async () => {
    const wide = await page(1500, 950), narrow = await page(420, 900);
    for (let x = queue.shift(); x; x = queue.shift()) {
      const w = await look(wide, x.file), n = await look(narrow, x.file);
      out.push({ file: x.file, marks: w.marks, fill: w.fill, spills: !!n.spills, texts: [...new Set(w.texts)].filter(Boolean), ...(w.error && { error: w.error }) });
      console.log(`${x.file}: ${w.error ? 'BROKEN ' + w.error : `${w.marks} marks, fills ${w.fill}%`}${n.spills ? ', spills at 420px' : ''}`);
    }
  }));
  await browser.close();
  return out.sort((a, b) => a.file.localeCompare(b.file));
}
