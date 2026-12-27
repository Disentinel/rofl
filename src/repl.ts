// repl.ts — interactive shell over the api. Not part of the evaluator.
// Commands:  ? L | why L | whynot L | excise F | budget N { CMD } |
//            load FILE | who NAME | retract F | tick | run [N] |
//            save FILE | restore FILE | facts [REL] | sentences on|off | quit
// Any other line ending in '.' is asserted as program text.
//
// `?`, `why` and `whynot` answer in the sentences of the document where a
// phrase exists (facts/phrases.rofl, domains/cs/software/code/js/facts/js-phrases.rofl, the `sig` and
// `phrase` facts of every loaded file and its `X.phrases.rofl` beside it),
// positionally where none does. A `.rofl.md` file, executable Markdown, loads
// through the reader; a plain `.md` is a document and is refused.

import * as fs from 'node:fs';
import * as path from 'node:path';
import * as readline from 'node:readline';
import { Rofl } from './api.ts';
import { Vocabulary } from './say.ts';
import { Places } from './places.ts';
import { roflFromMd } from '../scripts/md_world.ts';

let rofl = new Rofl();
let who: string | undefined;
const ROOT = path.join(path.dirname(new URL(import.meta.url).pathname), '..') + '/';
const vocab = Vocabulary.fromFiles(ROOT, []);
let sentences = true;

class NoSentence extends Error { constructor(q: string) { super(`no sentence in the vocabulary reads: ${q}`); } }

function loadFile(f: string, budget?: number): { ok: boolean; diagnostics: string[] } {
  if (f.endsWith('.md') && !f.endsWith('.rofl.md')) return { ok: false, diagnostics: [`${f} is a document, not a world: executable Markdown ends in .rofl.md`] };
  const p = f.endsWith('.rofl.md') ? roflFromMd(f) : f;
  const text = fs.readFileSync(p, 'utf8');
  vocab.addText(text);
  const beside = p.replace(/\.rofl$/, '') + '.phrases.rofl';
  if (fs.existsSync(beside)) vocab.addText(fs.readFileSync(beside, 'utf8'));
  return rofl.load(text, { who, budget });
}
/** The query with its answer's bindings put in, so the row can be said as the fact it is. */
function instance(query: string, bindings: Record<string, string>): string {
  return query.replace(/"[^"]*"|\b[A-Z][A-Za-z0-9_]*\b/g, (t) => (t.startsWith('"') ? t : bindings[t] ?? t));
}

const bootPath = path.join(path.dirname(new URL(import.meta.url).pathname), '..', 'boot.rofl');
if (fs.existsSync(bootPath)) {
  const res = rofl.load(fs.readFileSync(bootPath, 'utf8'));
  console.log(res.ok ? `loaded boot.rofl` : `boot.rofl failed: ${res.diagnostics.join('; ')}`);
}

function exec(line: string, budget?: number): void {
  line = line.trim();
  if (!line || line.startsWith('--')) return;
  const m = line.match(/^budget\s+(\d+)\s*\{(.*)\}$/s);
  if (m) return exec(m[2].trim(), parseInt(m[1], 10));
  if (line === 'quit' || line === 'exit') process.exit(0);
  if (line === 'tick') {
    const r = rofl.tickAdvance({ budget });
    console.log(JSON.stringify(r));
    return;
  }
  if (line.startsWith('run')) {
    const n = parseInt(line.slice(3).trim() || '1000', 10);
    const r = rofl.run({ maxTicks: n, budget });
    console.log(JSON.stringify(r));
    return;
  }
  if (line.startsWith('load ')) {
    const f = line.slice(5).trim();
    const r = loadFile(f, budget);
    console.log(r.ok ? 'ok' : 'REJECTED:\n' + r.diagnostics.join('\n'));
    return;
  }
  if (line === 'sentences on' || line === 'sentences off') { sentences = line.endsWith('on'); return; }
  if (line.startsWith('who ')) { who = line.slice(4).trim() || undefined; return; }
  if (line.startsWith('save ')) { fs.writeFileSync(line.slice(5).trim(), rofl.save()); console.log('saved'); return; }
  if (line.startsWith('restore ')) { rofl = Rofl.fromSnapshot(fs.readFileSync(line.slice(8).trim(), 'utf8')); console.log('restored'); return; }
  if (line.startsWith('facts')) {
    const rel = line.slice(5).trim() || undefined;
    for (const k of rofl.factKeys(rel)) console.log(k);
    return;
  }
  // a question in the document's words, `? C is blocked by T`, is the literal its sentence names
  const ask = (q: string): string | null => (/^[a-z_$][\w$]*(\[[\w$]+\])?\(/.test(q) || !/ /.test(q)) ? q : vocab.literal(q);
  const asked = (q: string): string => { const a = ask(q); if (a === null) throw new NoSentence(q); return a; };
  if (line.startsWith('?')) {
    const q = rofl.query(asked(line.slice(1).trim()), { budget });
    if (q.error) { console.log('error: ' + q.error); return; }
    // a partial answer opens and closes with a line of its own, so that no row read alone passes for the whole answer
    if (q.partial) console.log('[partial answer: the rows below may be short of the whole answer]');
    if (q.rows.length === 0 && !q.shrugs) console.log('(empty)');
    const places = new Places(rofl, files);
    for (const r of q.rows) {
      const s = sentences ? vocab.say(instance(asked(line.slice(1).trim()), r.bindings)) : null;
      const row = places.row(r.text, r.bindings);
      console.log(s ? (row ? `${s}  [${row}]` : s) : row);
    }
    for (const sh of q.shrugs ?? []) console.log(`? ${places.row(sh.text, sh.bindings)}  ${sh.line}`);
    if (q.partial) console.log(`[partial: ${q.short ?? rofl.cutWhy(budget, asked(line.slice(1).trim()))}]`);
    return;
  }
  const said = (t: string) => (sentences ? vocab.sayAll(t) : t);
  if (line.startsWith('why ')) { const w = rofl.why(asked(line.slice(4).trim()), { budget }); console.log(w.ok ? said(w.text) : w.text); return; }
  if (line.startsWith('whynot ')) { console.log(said(rofl.whynot(asked(line.slice(7).trim()), { budget }).text)); return; }
  if (line.startsWith('excise ')) {
    const r = rofl.excise(line.slice(7).trim(), { budget });
    if (!r.ok) { console.log('error: ' + r.error); return; }
    for (const k of r.removed) console.log('- ' + k);
    for (const k of r.added) console.log('+ ' + k);
    if (r.removed.length + r.added.length === 0) console.log('(no change)');
    return;
  }
  if (line.startsWith('retract ')) {
    const r = rofl.retract(line.slice(8).trim());
    console.log(r.ok ? 'ok' : r.diagnostics.join('; '));
    return;
  }
  const r = rofl.assert(line, { who });
  console.log(r.ok ? 'ok' : r.diagnostics.join('\n'));
}

const files = process.argv.slice(2);
for (const f of files) {
  const r = loadFile(f);
  console.log(r.ok ? `loaded ${f}` : `${f} REJECTED:\n` + r.diagnostics.join('\n'));
}

async function main(): Promise<void> {
  const rl = readline.createInterface({ input: process.stdin, output: process.stdout, prompt: 'rofl> ' });
  rl.prompt();
  for await (const l of rl) {
    try { exec(l); } catch (e) { console.log('error: ' + (e as Error).message); }
    rl.prompt();
  }
}
main();
