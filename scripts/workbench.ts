// The workbench as static files: a notebook page, no code pane, whose kernel runs in the page. `--out DIR` (by default workbench/dist).
// Publish the directory as an artifact with capabilities {db:{}, room:{}, sample:{}, user:{scopes:["profile"]}}, or serve it as it is.
import { copyFileSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync, readdirSync } from 'node:fs';
import * as path from 'node:path';
import { emitAll, wasmScanner } from './emit.ts';
import { FILES } from '../workbench/bench.ts';
import { EXCHANGE } from '../workbench/github.ts';

const ROOT = new URL('..', import.meta.url).pathname;
const argv = process.argv.slice(2), oi = argv.indexOf('--out');
const OUT = path.resolve(oi >= 0 ? argv[oi + 1] : `${ROOT}workbench/dist`);
rmSync(OUT, { recursive: true, force: true });
mkdirSync(`${OUT}/lib`, { recursive: true });

// a notebook opened from a link or a folder reads its code with the JS scanner, which is oxc in wasm
copyFileSync(wasmScanner(ROOT), `${OUT}/oxc_scan.wasm`);
emitAll(ROOT, `${OUT}/lib`, ['workbench/page.ts', 'workbench/embed.ts']);
const copy = (from: string, to: string) => { mkdirSync(path.dirname(`${OUT}/${to}`), { recursive: true }); copyFileSync(`${ROOT}${from}`, `${OUT}/${to}`); };
for (const f of FILES) copy(f, f);
// tour.html: a notebook's tour over a flowchart, the code each step shows and ROFL's grammar to colour it
copy('vscode/rofl.tmLanguage.json', 'vscode/rofl.tmLanguage.json');
const TOUR = 'examples/visual/tour-flowchart.rofl.md';
copy(TOUR, 'tour/tour-flowchart.rofl.md');
for (const [, f] of readFileSync(`${ROOT}${TOUR}`, 'utf8').matchAll(/^step_code\([^,]+, \d+, "([^"]+)"/gm)) copy(f, f);
writeFileSync(`${OUT}/tour.html`, readFileSync(`${ROOT}workbench/tour.html`, 'utf8'));
const read = (f: string) => readFileSync(`${ROOT}${f}`, 'utf8');
// the page talks to its sign-in worker alone: once EXCHANGE is set, its origin stands in the policy for any workers.dev
const page = read('workbench/page.html').replace('  /* tokens */\n', () => read('playground/tokens.css')).replace('https://*.workers.dev', () => EXCHANGE ? new URL(EXCHANGE).origin : 'https://*.workers.dev');
// `--standalone`: the head an artifact's skeleton otherwise gives it, for any web server
writeFileSync(`${OUT}/index.html`, argv.includes('--standalone') ? `<!doctype html>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">\n${page}` : page);

const all = (d: string): string[] => readdirSync(d, { withFileTypes: true }).flatMap((e) => e.isDirectory() ? all(`${d}/${e.name}`) : [`${d}/${e.name}`]);
const files = all(OUT).map((f) => [path.relative(OUT, f), statSync(f).size] as const).sort();
console.log(`${OUT}: ${files.length} files, ${Math.round(files.reduce((a, [, n]) => a + n, 0) / 1024)} KB`);
if (argv.includes('--list')) for (const [f, n] of files) console.log(`${String(n).padStart(8)}  ${f}`);
