// The playground as static files: the engine, the JS scanner and part of the JS model, run in a browser. Publish the directory as an artifact or serve it as is.
import { copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { emit as emitTo, finish, wasmScanner } from './emit.ts';
import { NB_MODEL_FILES, PHRASE_FILES, translatorVocab, concernsOf } from '../playground/host.ts';
import { NPC_FILES } from '../playground/npc_host.ts';
import { parseProgram } from '../src/parser.ts';
import { ruleIdOf } from '../src/reflect.ts';
import { builtin, cellsOf, parseFront } from '../notebook/front.ts';

const ROOT = new URL('..', import.meta.url).pathname;
const argv = process.argv.slice(2);
const oi = argv.indexOf('--out');
const OUT = oi >= 0 ? argv[oi + 1] : `${ROOT}playground/dist`;
const standalone = argv.includes('--standalone');
mkdirSync(`${OUT}/lib`, { recursive: true });

const emit = (src: string) => emitTo(ROOT, `${OUT}/lib`, src);
for (const f of readdirSync(`${ROOT}src`)) if (f.endsWith('.ts') && f !== 'repl.ts') emit(`src/${f}`);
for (const f of ['domains/cs/software/code/js/scanner/oxc_wasm.ts', 'domains/cs/software/code/js/scanner/host_facts.ts', 'scripts/read_md.ts', 'scripts/md_blocks.ts', 'playground/fold.ts', 'playground/chain.ts', 'playground/engine.ts', 'notebook/front.ts', 'notebook/book.ts', 'notebook/screen.ts', 'vscode/visual/pictures.ts', 'vscode/visual/picture.ts', 'vscode/visual/pic-graph.ts', 'vscode/visual/schema.ts', 'vscode/visual/pan.ts', 'vscode/visual/schema-layouts.ts', 'vscode/visual/pic-time.ts', 'vscode/visual/pic-table.ts', 'vscode/visual/pic-moments.ts', 'vscode/visual/pic-charts.ts', 'vscode/visual/pic-space.ts', 'notebook/draw-space.ts', 'vscode/visual/pic-notation.ts', 'notebook/draw-notation.ts', 'notebook/draw.ts', 'notebook/icons.ts', 'notebook/draw-text.ts', 'notebook/draw-graph.ts', 'notebook/draw-argument.ts', 'notebook/draw-time.ts', 'notebook/draw-table.ts', 'notebook/draw-forms.ts', 'vscode/visual/pic-dialects.ts', 'notebook/draw-dialects.ts', 'notebook/draw-proof.ts', 'vscode/visual/pic-blocks.ts', 'notebook/draw-blocks.ts', 'vscode/visual/pic-scene.ts', 'notebook/draw-scene.ts', 'vscode/visual/pic-lesson.ts', 'notebook/draw-lesson.ts', 'vscode/visual/pic-stage.ts', 'notebook/draw-stage.ts', 'vscode/visual/pic-terrain.ts', 'notebook/draw-terrain.ts', 'vscode/visual/pic-flowchart.ts', 'notebook/draw-flowchart.ts', 'vscode/visual/pic-own.ts', 'notebook/draw-own.ts', 'vscode/visual/three.ts', 'playground/host.ts', 'playground/worker.ts',
  'runtime/semirings.ts', 'examples/npc/sim.ts', 'playground/npc_host.ts', 'playground/npc_worker.ts']) emit(f);
copyFileSync(wasmScanner(ROOT), `${OUT}/oxc_scan.wasm`);
finish(`${OUT}/lib`);

const read = (f: string) => readFileSync(`${ROOT}${f}`, 'utf8');
const model = NB_MODEL_FILES.map(read).join('\n');
const phrases = PHRASE_FILES.map(read).join('\n');
writeFileSync(`${OUT}/model.txt`, model);
writeFileSync(`${OUT}/phrases.txt`, phrases);
// a notebook with no code, a picture's, runs over the kernel alone, as `model: none` does on the command line
writeFileSync(`${OUT}/boot.txt`, read('boot.rofl'));
writeFileSync(`${OUT}/phrases-none.txt`, read('facts/phrases.rofl'));

const { vocab, functions } = translatorVocab(model, phrases);
writeFileSync(`${OUT}/vocab.txt`, vocab.join('\n') + '\n');
writeFileSync(`${OUT}/functions.txt`, functions.join('\n') + '\n');

const concerns = concernsOf(NB_MODEL_FILES.filter((x) => /(^|\/)rules\//.test(x)).map((f) => [f, read(f)]));
writeFileSync(`${OUT}/concerns.json`, JSON.stringify(concerns));

// The NPC yard: the kernel's boot, the yard's rules and phrases, and the section of npc.rofl each rule sits in.
writeFileSync(`${OUT}/npc-boot.txt`, NPC_FILES.boot.map(read).join('\n'));
const npcText = read(NPC_FILES.npc);
writeFileSync(`${OUT}/npc.txt`, npcText);
writeFileSync(`${OUT}/npc-phrases.txt`, read(NPC_FILES.phrases));
const npcConcerns: Record<string, string> = {};
for (const part of npcText.split(/^-- (?=\d+\. )/m).slice(1)) {
  const t = part.slice(0, part.indexOf('\n')).replace(/^\d+\. /, '').split(/ — |: |, /)[0].trim();
  for (const c of parseProgram(part.slice(part.indexOf('\n') + 1))) if (c.body.length) npcConcerns[ruleIdOf(c)] ??= `yard: ${t}`;
}
writeFileSync(`${OUT}/npc-concerns.json`, JSON.stringify(npcConcerns));
const npcPage = read('playground/npc.html');
writeFileSync(`${OUT}/npc.html`, standalone ? `<!doctype html>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">\n${npcPage}` : npcPage);

// the pictures: each notebook of examples/visual as the page's cells, the worlds it reads first, each in a cell of its own
const body = (t: string) => t.replace(/^---\n[\s\S]*?\n---\n/, '');
const pictures = readdirSync(`${ROOT}examples/visual`).filter((f) => f.endsWith('.rofl.md')).sort().map((f) => {
  const text = read(`examples/visual/${f}`), dir = 'examples/visual/';
  const reads = parseFront(text).reads.map((r) => {
    const t = read(builtin(r) ?? new URL(r, `file://${ROOT}${dir}`).pathname.slice(ROOT.length));
    return (builtin(r) ?? r).endsWith('.rofl.md') ? { kind: 'formal', text: body(t) } : { kind: 'rofl', text: t };
  });
  const cells = cellsOf(text).slice(1).map((c) => ({ kind: c.kind === 'datalog' ? 'rofl' : c.kind === 'natural' ? 'natural' : 'formal', text: c.text }));
  return { name: f.replace(/\.rofl\.md$/, ''), title: /^# (.*)$/m.exec(text)?.[1] ?? f, cells: [...reads, { kind: 'formal', text: body(text).replace(/^```\w*\n[\s\S]*?^```\n?/gm, '') }, ...cells] };
});
writeFileSync(`${OUT}/pictures.json`, JSON.stringify(pictures));

const page = read('playground/page.html').replace('  /* tokens */\n', () => read('playground/tokens.css'));
writeFileSync(`${OUT}/index.html`, standalone ? `<!doctype html>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">\n${page}` : page);
const size = (p: string) => readFileSync(p).length;
console.log(`${OUT}: model ${Math.round(size(`${OUT}/model.txt`) / 1024)} KB, ${vocab.length} relations for the translator, ${readdirSync(`${OUT}/lib`).length} modules`);
