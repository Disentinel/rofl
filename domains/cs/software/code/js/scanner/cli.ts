// npm run scan -- DIR [FILE] [--out OUT] [--skip GLOB]...   a directory of JS/TS in, the facts the JS model reads out
// (docs/cli.md); `--skip` leaves out the paths a glob names, as oxc_scan reads it (`*`, `?`, `**`; a pattern without `/` a
// name at any depth)
//
// With FILE, a path from DIR, only that file is parsed and every path under DIR is still told: what a world's
// `scanner(js, "node domains/cs/software/code/js/scanner/cli.ts DIR")` runs for each file it asks for.
//
// The facts are oxc's tree, raw, in [ast_oxc] (domains/cs/software/code/js/scanner/oxc_scan, which domains/cs/software/code/js/oxc-roles.rofl reads into the
// roles), and the host's: the paths of the files (host_facts.ts). Without --out they go
// to stdout. A file oxc refuses is named on stderr and the exit code is 2. Then: `rofl why L @js FILE`.
// A node's id is a hash of its path in the tree, so a file scanned again keeps the ids of what the edit did not touch;
// for a kept world the engine names the previous output in ROFL_SCAN_PREVIOUS, and a node matched there keeps its id
// (domains/cs/software/code/js/scanner/oxc_inherit.ts); in ROFL_SCAN_STALE it names what of the paths read then has
// changed, a line each, and the facts of every other file are taken from the previous output, the file not parsed.

import * as fs from 'node:fs';
import * as path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { hostFacts, manifestFacts } from './host_facts.ts';
import { gitIgnores } from './git_ignores.ts';
import { oxcScan, rsTree, askBehind } from './oxc_bin.ts';
import { inherit } from './oxc_inherit.ts';
import { COLUMNS, toColumns, countRows, blocks, blockOf, fileOf, parts } from './columns.ts';
import { columnFacts } from '../../../../../../src/parser.ts';

const CODE = /\.(js|ts|tsx|mjs|cjs|jsx|mts|cts)$/;
const NOT_CODE = /\.d\.[mc]?ts$|\.min\.js$/;
/** Code that is a component's: its script stands inside a markup oxc does not read. */
const COMPONENT = /\.(svelte|vue|astro)$/;

/** Minified in all but name: most of its text stands on lines past 500 characters, and is code, not one long string. A
 * file that cannot be read (a link to nothing) is not: oxc_scan names it among the refused. */
function minified(file: string): boolean {
  let text: string;
  try { text = fs.readFileSync(file, 'utf8'); } catch { return false; }
  if (text.length < 1000) return false;
  const long = text.split('\n').filter((l) => l.length > 500).join('');
  return long.length * 2 > text.length && (long.match(/[;(){}]/g)?.length ?? 0) * 50 > long.length;
}

const MANIFEST = /^(package|tsconfig|jsconfig)\.json$/;

/** A glob of `--skip`, read as oxc_scan reads it: tested on the path from DIR when it holds a `/`, else on the name. */
function glob(p: string): (rel: string, name: string) => boolean {
  const re = p.replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*\*\/|\*\*|\*|\?/g, (m) => ({ '**/': '(?:.*/)?', '**': '.*', '*': '[^/]*', '?': '[^/]' } as Record<string, string>)[m]);
  const g = new RegExp(`^${re}$`);
  return p.includes('/') ? (rel) => g.test(rel) : (_, name) => g.test(name);
}

/** The files git tracks under a `node_modules` of root: a repository's own packages kept there (node-red), none where root is no repository. */
function ownPackages(root: string): Set<string> {
  const ran = spawnSync('git', ['-C', root, 'ls-files', '-z', '--', ':(glob)**/node_modules/**'], { encoding: 'utf8', maxBuffer: 1 << 28 });
  return new Set(ran.status === 0 ? ran.stdout.split('\0').filter(Boolean) : []);
}

/** How many packages stand in a `node_modules`, a scope counted by what is in it. */
function packages(dir: string): number {
  const there = fs.readdirSync(dir, { withFileTypes: true }).filter((e) => !e.name.startsWith('.') && !e.isFile());
  return there.reduce((n, e) => n + (e.name.startsWith('@') && fs.existsSync(path.join(dir, e.name)) ? packages(path.join(dir, e.name)) : 1), 0);
}

/** The files of code under a folder git ignores. */
function codeUnder(dir: string): number {
  let there: fs.Dirent[];
  try { there = fs.readdirSync(dir, { withFileTypes: true }); } catch { return 0; }
  return there.reduce((n, e) => n + (e.isDirectory() ? (e.name === 'node_modules' || e.name.startsWith('.') ? 0 : codeUnder(path.join(dir, e.name))) : Number(CODE.test(e.name) && !NOT_CODE.test(e.name))), 0);
}

let tracked: Set<string> | undefined, unread: Set<string> = new Set();
const dirs: string[] = [], taken: string[] = [], leftOut: string[] = [], refused: [string, string][] = [], ignored: [string, number][] = [];
const others = new Map<string, number>();
const other = (what: string) => { others.set(what, (others.get(what) ?? 0) + 1); };
function walk(root: string, dir: string, out: string[], skip: ((rel: string, name: string) => boolean)[], manifests: string[] = [], own?: Set<string>): void {
  if (own) taken.push(dir);
  let there: fs.Dirent[];
  dirs.push(dir);
  try { there = fs.readdirSync(path.join(root, dir), { withFileTypes: true }); } catch (e) { if (dir) { refused.push([dir, `refused, it cannot be read: ${(e as Error).message}`]); return; } console.error(`rofl scan: ${(e as Error).message}`); process.exit(1); }
  for (const e of there.sort((a, b) => (a.name < b.name ? -1 : 1))) {
    const rel = dir ? `${dir}/${e.name}` : e.name;
    if (skip.some((g) => g(rel, e.name))) continue;
    if (e.isDirectory()) {
      if (e.name.startsWith('.')) continue;
      if (e.name !== 'node_modules' && unread.has(`${rel}/`)) { const n = codeUnder(path.join(root, rel)); if (n > 0) ignored.push([rel, n]); continue; }
      if (e.name !== 'node_modules' || own) { if (!own || [...own].some((f) => f.startsWith(`${rel}/`))) walk(root, rel, out, skip, manifests, own); continue; }
      const mine = new Set([...(tracked ??= ownPackages(root))].filter((f) => f.startsWith(`${rel}/`)));
      if (mine.size > 0) walk(root, rel, out, skip, manifests, mine); else leftOut.push(rel);
    } else if (own && !own.has(rel)) continue;
    else if (CODE.test(e.name)) { if (NOT_CODE.test(e.name)) other(e.name.endsWith('.js') ? '.min.js' : '.d.ts'); else if (unread.has(rel)) ignored.push([rel, 1]); else out.push(rel); }
    else if (COMPONENT.test(e.name)) { if (!unread.has(rel)) other(path.extname(e.name)); }
    else if (MANIFEST.test(e.name)) manifests.push(rel);
  }
}

/** The scanner's own code: the file and every module it imports by a relative path, as far as they go. */
function sources(entry: string, seen = new Set<string>()): string[] {
  if (seen.has(entry) || !fs.existsSync(entry)) return [...seen];
  seen.add(entry);
  for (const m of fs.readFileSync(entry, 'utf8').matchAll(/(?:\bfrom|\bimport\(?)\s*['"](\.{1,2}\/[^'"]+)['"]/g)) sources(path.resolve(path.dirname(entry), m[1]), seen);
  return [...seen];
}

function scanner(): string {
  const b = oxcScan();
  if (typeof b === 'string') return b;
  console.error(b.error);
  process.exit(3);
}

const argv = process.argv.slice(2);
const USAGE = `usage: rofl scan DIR [FILE] [--out OUT] [--skip GLOB]...
  the facts of the JS/TS files under DIR (dot-directories, .d.ts, minified files, a node_modules git does not track and what git ignores left out) for @js;
  then \`rofl ask 'calls[code](A, B)' @js OUT\`. FILE, a path under DIR: only it is parsed; --skip GLOB leaves the files it matches out (tests, generated code).
usage: rofl scan DIR --out OUT @rust
  the facts of the .rs files under DIR (target/ left out) for @rust; then \`rofl ask 'callers[rust]("f", Site, Caller)' @rust OUT\`.
usage: rofl scan DIR [PREFIX] --out OUT @cs/software/code/graph [--lang L,...] [--skip GLOB]...
  tree-sitter's facts of every file under DIR in 22 languages, for the lighter code graph (\`rofl scan --langs @cs/software/code/graph\`);
  then \`rofl ask 'call_named[graph](From, To, How, Line)' @cs/software/code/graph OUT\`.
Memory follows the facts the scan says it wrote: \`rofl --help\` has what each model cost on 2 GB.`;
if (argv.includes('--help') || argv.includes('-h')) { console.log(USAGE); process.exit(0); }
const at = argv.indexOf('--out');
const out = at >= 0 ? argv.splice(at, 2)[1] : undefined;
const skips: string[] = [];
for (let i = argv.indexOf('--skip'); i >= 0; i = argv.indexOf('--skip')) {
  const g = argv.splice(i, 2)[1];
  if (!g) { console.error(USAGE); process.exit(1); }
  skips.push(g);
}
if (argv.length < 1 || argv.length > 2 || (at >= 0 && !out)) { console.error(USAGE); process.exit(1); }
// `rofl scan DIR --out F @rust`: rs_tree reads the directory, each file named by its path from here
const rust = argv.indexOf('@rust');
if (rust >= 0) {
  argv.splice(rust, 1);
  const tree = rsTree();
  if (typeof tree !== 'string') { console.error(tree.error); process.exit(3); }
  if (skips.length) { console.error('rofl scan ... @rust reads every .rs file under DIR but target/: it takes no --skip'); process.exit(1); }
  const from = path.relative(process.cwd(), path.resolve(argv[0])).replaceAll(path.sep, '/');
  if (out) fs.mkdirSync(path.dirname(out), { recursive: true });
  const began = new Date();
  const ran = spawnSync(tree, [argv[0], argv[1] ?? (from ? `${from}/` : ''), ...(out ? ['--out', out] : [])], { stdio: 'inherit' });
  if (out && (ran.status === 0 || ran.status === 2)) {
    const text = fs.readFileSync(out, 'utf8');
    console.error(`${text.match(/^file\[ast_rs\]/gm)?.length ?? 0} files, ${text.split('\n').length - 1} facts -> ${out}`);
    const world = projectWorld(out, 'rust'), again = process.env.ROFL_SCAN_STALE !== undefined;
    if (argv[1] === undefined) {
      const top = fs.realpathSync(argv[0]), first = text.indexOf('\n') + 1;
      fs.writeFileSync(out, `${text.slice(0, first)}-- scan: ${JSON.stringify({ root: top, cwd: process.cwd(), args: [top, '@rust'] })}\n${text.slice(first)}`);
      fs.utimesSync(out, began, began);
    }
    if (!again) askFirst(out, world, argv[0], 'rust');
    if (world && !again) askBehind(world, 'callers[rust]("", Site, Caller)', text.split('\n').length);
  }
  process.exit(ran.status ?? 1);
}
const [root, one] = argv;
const listed: string[] = [], manifests: string[] = [];
if (fs.existsSync(root)) unread = gitIgnores(root);
walk(root, '', listed, skips.map(glob), manifests);
// told the scan before (ROFL_SCAN_PREVIOUS), a file it names and that is not stale is `-- same: PATH`, not read again, and
// one scanned again takes its ids
const bin = scanner();
const own = [bin, ...sources(fileURLToPath(import.meta.url))];
const prev = process.env.ROFL_SCAN_PREVIOUS;
const { same, parts: told } = prev && fs.existsSync(prev) ? parts(fs.readFileSync(prev)) : { same: new Set<string>(), parts: new Map<string, Buffer>() };
const stale = one === undefined && process.env.ROFL_SCAN_STALE !== undefined ? new Set(process.env.ROFL_SCAN_STALE.split('\n')) : undefined;
const at0 = fs.realpathSync(root);
const again = stale !== undefined && !own.some((f) => stale.has(f));
const holds = (f: string) => { const p = path.join(at0, f); return again && !stale.has(p) && (same.has(p) || told.has(p)); };
const packed = new Set(one === undefined ? listed.filter((f) => !holds(f) && minified(path.join(root, f))) : []);
const files = listed.filter((f) => !packed.has(f));
if (one === undefined && taken.length > 0) console.error(`${files.filter((f) => /(^|\/)node_modules\//.test(f)).length} files read under ${taken.filter((d) => /(^|\/)node_modules$/.test(d)).join(', ')}, which git tracks`);
if (one === undefined && leftOut.length > 0) {
  const n = leftOut.map((d) => packages(path.join(root, d)));
  console.error(`${n.reduce((a, b) => a + b, 0)} installed packages left out, git tracks none of them: ${leftOut.slice(0, 5).map((d, i) => `${d} (${n[i]})`).join(', ')}${leftOut.length > 5 ? ', …' : ''}`);
}
if (one === undefined && ignored.length > 0) {
  console.error(`${ignored.reduce((n, [, k]) => n + k, 0)} files of code left out, git ignores them: ${ignored.slice(0, 5).map(([d, n]) => (n > 1 ? `${d} (${n})` : d)).join(', ')}${ignored.length > 5 ? ', …' : ''} (\`rofl scan\` of such a folder by its name reads it)`);
}
if (one === undefined && others.size > 0) console.error(`not read, so no answer but the text \`callers\` closes with knows of them: ${[...others].sort((a, b) => b[1] - a[1]).map(([k, n]) => `${n} ${k}`).join(', ')}`);
if (packed.size > 0) console.error(`${packed.size} files left out as minified, as .min.js is (their source is asked instead): ${[...packed].slice(0, 5).join(', ')}${packed.size > 5 ? `, … (\`rofl scan DIR FILE\` reads one)` : ''}`);
// a directory inside a package (`rofl scan src`) is resolved by that package: the nearest manifest of each kind above it
for (const names of [['package.json'], ['tsconfig.json', 'jsconfig.json']]) {
  if (manifests.some((m) => names.includes(m))) continue;
  for (let up = '..', at = path.dirname(path.resolve(root)); ; up += '/..', at = path.dirname(at)) {
    const found = names.find((n) => fs.existsSync(path.join(at, n)));
    if (found) { manifests.push(`${up}/${found}`); break; }
    if (fs.existsSync(path.join(at, '.git')) || at === path.dirname(at)) break;
  }
}
if (out) fs.mkdirSync(path.dirname(out), { recursive: true });
// (written beside and put in place whole: a question asked meanwhile reads the scan before; its time is the one this scan
// began at, so that a file saved while it ran is newer than it, npm/fresh.ts)
const began = new Date(), part = `${out}.${process.pid}.part`;
const sink = out ? fs.createWriteStream(part) : process.stdout;
const put = (text: string | Buffer) => new Promise<void>((done) => { if (sink.write(text)) done(); else sink.once('drain', () => done()); });
// what was read, for the engine's storeroom of scans (docs/cli.md): the files and directories oxc_scan names, and the
// scanner's own code, so that a scanner changed is a scan stale
await put(`${COLUMNS}\n`);
// (the directory the files are named from: the engine says a place by the path from where the question is asked)
await put(`-- root: ${fs.realpathSync(root)}\n`);
// (how it was run, for the question asked after an edit)
if (one === undefined) await put(`-- scan: ${JSON.stringify({ root: at0, cwd: process.cwd(), args: [at0, ...skips.flatMap((g) => ['--skip', g])] })}\n`);
await put([...own, ...manifests.map((m) => path.resolve(root, m)), ...dirs.map((d) => path.join(at0, d))].map((f) => `-- reads: ${f}\n`).join(''));

// the column form (docs/cli.md, Model libraries), each file's facts under `-- of: PATH`
const kept = files.filter(holds);
const parse = one !== undefined ? [one] : files.filter((f) => !holds(f));
let facts = 0;
const count = countRows((n) => { facts += n; });
// (every file, the ones parsed now too: a file named lower down is one npm/fresh.ts does not look at again)
await put((one !== undefined ? parse : files).map((f) => `-- reads: ${path.join(at0, f)}\n`).join(''));
await put(refused.map(([d, why]) => `-- refused: ${d}: ${why}\n`).join(''));
await put(Buffer.concat(kept.flatMap((f) => {
  const p = path.join(at0, f);
  if (!told.has(p)) return [Buffer.from(`-- same: ${p}\n`)];
  count(told.get(p)!.toString('utf8'));
  return [Buffer.from(`-- of: ${p}\n`), told.get(p)!];
})));
const found = blocks(async (b) => {
  const f = fileOf(b), p = path.join(at0, f ?? blockOf(b));
  const old = told.get(p);
  const now = old === undefined || old.equals(b) ? b : Buffer.from(toColumns(inherit(columnFacts(b.toString('utf8')).filter(Boolean), columnFacts(old.toString('utf8')))));
  count(now.toString('utf8'));
  await put(`-- of: ${p}\n`);
  await put(now);
});
let exited = Promise.resolve(0);
if (kept.length === 0 || parse.length > 0) {
  const child = spawn(bin, ['--no-start', '--columns', root, '-'], { stdio: ['pipe', 'pipe', 'inherit'] });
  child.stdin.on('error', () => {}).end(parse.join('\0'));
  exited = new Promise<number>((done) => child.on('close', (code) => done(code ?? 70)));
  for await (const chunk of child.stdout as AsyncIterable<Buffer>) await found.read(chunk);
}
await found.end();
const readAt = (p: string) => { try { return fs.readFileSync(path.join(root, p), 'utf8'); } catch { return undefined; } };
const host = [...hostFacts(files), ...manifestFacts(root, manifests, readAt, files, (up) => path.relative(path.resolve(root, up), path.resolve(root)).replaceAll(path.sep, '/'))];
await put(`-- of: ${at0}\n${toColumns(host)}`);
await new Promise<void>((done) => (out ? (sink as fs.WriteStream).end(done) : done()));
for (const [d, why] of refused) console.error(`${d}: ${why}`);
const read = await exited, code = read === 0 && refused.length > 0 ? 2 : read, whole = code === 0 || code === 2;
if (out && whole) { fs.utimesSync(part, began, began); fs.renameSync(part, out); } else if (out) fs.rmSync(part);
console.error(`${one === undefined ? files.length : 1} files, ${facts + host.length} facts${out ? ` -> ${out}` : ''}`);
// (2: what was refused is named, the rest is there)
const world = out && whole ? projectWorld(out, 'js') : undefined;
// (a scan made again for a question is followed by that question)
if (out && whole && !stale) askFirst(out, world, root, 'js');
if (world && !stale) askBehind(world, 'callers[code]("", Site, Caller)', facts + host.length);
process.exitCode = code;

/** Facts written into a folder named `.rofl` are the project's world: `.rofl/world.rofl` loads them with @js, and
 * (with @js_checks, evaluated with the rest: 0.4 GB more of Budibase's 8.3 and no time to be seen, where asked by itself it took 83 s) and
 * `rofl ask L` with no file finds it from that folder's parent and every folder under it (docs/cli.md, *A world file*). */
function projectWorld(file: string, lib: string): string | undefined {
  const dir = path.dirname(path.resolve(file));
  if (path.basename(dir) !== '.rofl') return undefined;
  const world = path.join(dir, 'world.rofl'), line = `loads(${JSON.stringify(path.basename(file))}).`;
  const text = fs.existsSync(world) ? fs.readFileSync(world, 'utf8') : '';
  // (a world an older scan wrote, with nothing of the person's own in it, gets the checks too)
  const ours = process.env.ROFL_SCAN_STALE === undefined && text.split('\n').every((l) => /^(uses\(\w+\)\.|loads\(".*"\)\.)?$/.test(l));
  const uses = [lib, ...(lib === 'js' && ours ? ['js_checks'] : [])].filter((l) => !text.includes(`uses(${l}).`)).map((l) => `uses(${l}).\n`).join('');
  if (uses || !text.includes(line)) fs.writeFileSync(world, `${uses}${text}${text.includes(line) ? '' : `${line}\n`}`);
  // facts are made again by a scan: git is told to leave the folder's files alone, but the world a person may write in
  const ignore = path.join(dir, '.gitignore');
  if (!fs.existsSync(ignore)) fs.writeFileSync(ignore, '*\n!world.rofl\n!.gitignore\n');
  return world;
}

/** An agent reads the project's CLAUDE.md before its first search and nothing of rofl's: where neither it nor
 * AGENTS.md says `rofl ask`, the lines for it (the block at the top of AGENTS.md), over the file just written. */
function askFirst(file: string, world: string | undefined, root: string, lib: string) {
  const said = ['CLAUDE.md', 'AGENTS.md'].some((f) => { try { return fs.readFileSync(f, 'utf8').includes('rofl ask'); } catch { return false; } });
  const here = path.dirname(fileURLToPath(import.meta.url));
  const guide = [path.resolve(here, '../../../../../../AGENTS.md'), path.resolve(here, '../../../../../../guide/AGENTS.md')].find((f) => fs.existsSync(f));
  if (said || !guide) return;
  const text = fs.readFileSync(guide, 'utf8'), at = text.indexOf(lib === 'rust' ? '## Paste this into a Rust' : '## Paste this into');
  const block = text.slice(at, text.indexOf('\n## ', at + 1)).split('\n').filter((l) => l.startsWith('    ')).map((l) => l.slice(4));
  const rel = path.relative(process.cwd(), path.resolve(file)) || file;
  // a world found by itself needs no path and takes an edit itself; facts kept anywhere else are named on every question
  const again = `(After an edit: \`rofl scan DIR --out ${rel}${lib === 'rust' ? ' @rust' : ''}\`.)`;
  const lines = block.map((l) => (world ? l : l.replace('An edited file is taken in by itself.', again).replace(/(rofl ask '[^']*')/, `$1 @${lib} ${rel}`)));
  console.error(`\nPaste these lines into this project's CLAUDE.md or AGENTS.md, so that its agent asks rofl before it greps:\n\n${lines.join('\n').replace('scan DIR', `scan ${path.relative(process.cwd(), root) || '.'}${skips.map((g) => ` --skip '${g}'`).join('')}`)}\n`);
}
