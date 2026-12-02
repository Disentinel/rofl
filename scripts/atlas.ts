// The atlas as static files: the tree scanned into facts (scanners/repo_map.ts), its plates laid out once by atlas/layout.rofl (ground.json),
// atlas/atlas.rofl.md over them, and the page that runs it
// in the browser and draws it (atlas/page.ts). `--out DIR` (by default atlas/dist); `--standalone` adds the head a web server needs.
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import * as path from 'node:path';
import { emitAll } from './emit.ts';
import { FILES } from '../workbench/bench.ts';
import { scan } from '../scanners/repo_map.ts';
import { ground, pins } from '../atlas/layout.ts';
import { find } from '../workbench/code.ts';

const ROOT = new URL('..', import.meta.url).pathname;
const argv = process.argv.slice(2), oi = argv.indexOf('--out');
const OUT = path.resolve(oi >= 0 ? argv[oi + 1] : `${ROOT}atlas/dist`);
rmSync(OUT, { recursive: true, force: true });
mkdirSync(`${OUT}/lib`, { recursive: true });
emitAll(ROOT, `${OUT}/lib`, ['atlas/page.ts']);
for (const f of FILES) { mkdirSync(path.dirname(`${OUT}/${f}`), { recursive: true }); copyFileSync(`${ROOT}${f}`, `${OUT}/${f}`); }
copyFileSync(`${ROOT}atlas/atlas.rofl.md`, `${OUT}/atlas.rofl.md`);
// the code the tours show, under code/, each text a step starts at found, or the build refused
mkdirSync(`${OUT}/code`, { recursive: true });
copyFileSync(`${ROOT}vscode/rofl.tmLanguage.json`, `${OUT}/code/rofl.tmLanguage.json`);
mkdirSync(`${OUT}/vscode`, { recursive: true }); copyFileSync(`${ROOT}vscode/rofl.tmLanguage.json`, `${OUT}/vscode/rofl.tmLanguage.json`);
for (const m of readFileSync(`${ROOT}atlas/atlas.rofl.md`, 'utf8').matchAll(/^step_code\((\w+), (\d+), ("[^"]*"), ("(?:[^"\\]|\\.)*"), \d+\)\./gm)) {
  const f = JSON.parse(m[3]) as string, text = readFileSync(`${ROOT}${f}`, 'utf8');
  if (!find(text, JSON.parse(m[4]))) throw new Error(`atlas/atlas.rofl.md: the tour ${m[1]} at its step ${m[2]} shows ${f} at ${m[4]}, and no line of it begins so`);
  mkdirSync(path.dirname(`${OUT}/code/${f}`), { recursive: true }); copyFileSync(`${ROOT}${f}`, `${OUT}/code/${f}`);
}
// what the page tells an agent of the project it maps, cut from the tree's own documents, so that an answer can say what this is and why
const doc = (f: string) => readFileSync(`${ROOT}${f}`, 'utf8'), between = (t: string, a: string, b: string) => t.slice(t.indexOf(a), t.indexOf(b, t.indexOf(a) + a.length));
const readme = doc('README.md');
writeFileSync(`${OUT}/about.md`, ['# This page', 'An atlas of the repository of ROFL: every tracked file a hexagon, a region a top directory, what a pick lights and the tours said in a notebook run in this page (atlas/atlas.rofl.md).',
  between(readme, '# ROFL v1', '## Using it'), between(doc('CLAUDE.md'), '## The goal', '## Briefs'), doc('guide/WHAT.md'),
  between(readme, '## What is in the tree', '### Documents')].join('\n\n'));
// the whole tree for an agent to read: every tracked text file, packed into a few bundles of a top directory or more each, under 12 MB,
// and an index of which bundle holds which file
{
  const { execSync } = await import('node:child_process');
  const files = execSync('git ls-files', { cwd: ROOT, encoding: 'utf8' }).split('\n').filter(Boolean);
  const bundles: Record<string, string>[] = [{}], index: Record<string, [number, number]> = {}; let size = 0;
  for (const f of files.sort()) {
    let text: string; try { text = readFileSync(`${ROOT}${f}`, 'utf8'); } catch { continue; }
    if (text.includes('\u0000') || text.includes('\ufffd')) continue;
    if (size + text.length > 12e6 && Object.keys(bundles.at(-1)!).length) { bundles.push({}); size = 0; }
    bundles.at(-1)![f] = text; size += text.length; index[f] = [bundles.length - 1, text.split('\n').length];
  }
  mkdirSync(`${OUT}/tree`, { recursive: true });
  bundles.forEach((b, i) => writeFileSync(`${OUT}/tree/${i}.json`, JSON.stringify(b)));
  writeFileSync(`${OUT}/tree/index.json`, JSON.stringify(index));
}
const facts = scan();
writeFileSync(`${OUT}/repo.rofl`, facts.join('\n') + '\n');
// `--pin`: the map laid out anew, ignoring the old pins, and its seeds written to atlas/pinned.rofl so that the next build keeps them
const t = Date.now(), plates = ground(facts, !argv.includes('--pin'));
if (argv.includes('--pin')) writeFileSync(`${ROOT}atlas/pinned.rofl`, pins(plates));
writeFileSync(`${OUT}/ground.json`, JSON.stringify(plates));
const page = readFileSync(`${ROOT}atlas/page.html`, 'utf8');
writeFileSync(`${OUT}/index.html`, argv.includes('--standalone') ? `<!doctype html>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">\n${page}` : page);
console.log(`${OUT}: ${facts.length} facts of the tree, ${plates.regions.length} plates laid out by atlas/layout.rofl in ${Date.now() - t} ms`);
