// clib.ts — WHAT A C LIBRARY OFFERS AND WHAT EACH OFFER DOES OUTSIDE THE PROGRAM, taken from its own sources.
//
//   node --experimental-strip-types domains/cs/software/code/c/scanner/clib.ts SRC --id ID [--define NAME]...
//
// SRC is a checkout of the library, built as its sources say with the options --define names switched on (zlib-ng's
// ZLIB_COMPAT): a part only an option switches on that no file defines and --define does not name is not built
// (`#ifdef ZLIB_DEBUG`, `#ifdef MAKECRCH`). Every .c and .h (and .h.in, a header the build writes) outside its tests, examples
// and docs is said plainly (plain.ts), read by ts_tree (@graph's scanner) and asked through the shell's
// scanner/userland.rofl, a directory at a time; then one world, scanner/clib.rofl over those rows and @c (musl's own
// effects), follows each function the library offers down to the C library. Before that, two kinds of macro a library
// writes its names with are written out, as its build writes them: one that pastes its one argument into a name
// (`PREFIX(deflate)` is `deflate` where the build is the compatible one, the first part of its conditional), and one
// whose text is only an attribute or `extern` (`ZEXPORT`); a function whose definition or declaration carries a macro
// that hides it (`visibility("hidden")`) is the library's own, not offered. Writes to stdout, for @repo (scan.rofl):
//   lib_api(ID, N)       the library offers the function N: declared in a header, defined with a body, not static,
//                        not hidden, not named with a leading underscore
//   lib_eff(ID, N, E)    calling N can have the effect E (@graph's vocabulary), by the C library calls it reaches
import { execFile } from 'node:child_process';
import * as os from 'node:os';
import * as fs from 'node:fs';
import * as path from 'node:path';
import { plainC, linuxOnly } from './plain.ts';

const here = path.dirname(new URL(import.meta.url).pathname);
const root = path.resolve(here, '../../../../../..');
const args = process.argv.slice(2);
const idAt = args.indexOf('--id');
const id = idAt >= 0 ? args.splice(idAt, 2)[1] : '';
const defines = new Set<string>();
for (let i; (i = args.indexOf('--define')) >= 0;) defines.add(args.splice(i, 2)[1]);
const src = args[0];
if (!src || !id) throw new Error('usage: clib.ts SRC --id ID');

const tsTree = path.join(root, 'domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree');
const rofl = path.join(root, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');
for (const b of [tsTree, rofl]) if (!fs.existsSync(b)) throw new Error(`${b} is not built`);
const run = (bin: string, a: string[]) => new Promise<string>((ok, no) =>
  execFile(bin, a, { encoding: 'utf8', maxBuffer: 1 << 30 }, (e, o) => e ? no(e) : ok(o)));
const skip = /^(\.git|tests?|testdata|testing|examples?|docs?|contrib|benchmarks?|fuzz|win32|os400|amiga|msdos|qnx|watcom|nintendods|old|cmake)$/i;
const walk = (d: string): string[] => fs.readdirSync(d, { withFileTypes: true }).flatMap(e =>
  e.isDirectory() ? (skip.test(e.name) ? [] : walk(path.join(d, e.name))) : [path.join(d, e.name)]);

const texts = new Map(walk(src).filter(f => /\.(c|h|h\.in)$/.test(f))
  .map(f => [path.relative(src, f).replace(/\.h\.in$/, '.h'), fs.readFileSync(f, 'latin1')]));
const defined = new Set([...defines, ...[...texts.values()].flatMap(t => [...t.matchAll(/^[ \t]*#[ \t]*define[ \t]+(\w+)/gm)].map(m => m[1]))]);
const files = new Map([...texts].map(([n, t]) => [n, linuxOnly(t, x => !defined.has(x) && !x.startsWith('_'))]));

// the macros a library writes its names with, the first definition of each as the build that is not a port reads it
const paste = new Map<string, [string, string]>();
const empty = new Set<string>();
const word = new Map<string, string>();
const hiding = new Set<string>();
for (const t of files.values()) for (const m of t.matchAll(/^[ \t]*#[ \t]*define[ \t]+(\w+)(\(([^)]*)\))?[ \t]*(.*)$/gm)) {
  const [, name, , params, body] = m;
  const arg = params !== undefined && /^\s*\w+\s*$/.test(params) ? params.trim() : undefined;
  const b = body.replace(/\/\*.*?\*\/|\/\/.*$/g, '').trim();
  if (m[2] && !b) empty.add(name);
  if (arg) {
    const p = new RegExp(`^(\\w*?)\\s*(?:##\\s*)?\\b${arg}\\b\\s*(?:##\\s*)?(\\w*)$`).exec(b);
    if (p && !paste.has(name)) paste.set(name, [p[1], p[2]]);
  } else if (/^(|extern|__attribute__\s*\(\(.*\)\)|__declspec\s*\(.*\))$/.test(b)) {
    if (!word.has(name)) word.set(name, b === 'extern' ? 'extern' : '');
  }
}
// a macro that hides what it marks, in any part of a conditional: the build that hides it is the one a library ships
for (const t of texts.values()) for (const m of t.matchAll(/^[ \t]*#[ \t]*define[ \t]+(\w+)[ \t]+.*visibility\s*\(\s*"hidden"/gm))
  hiding.add(m[1]);
const hidden = new Set<string>();
// a use of a macro the build makes empty (`Tracev((stderr, ..))` without ZLIB_DEBUG) is no code: its text goes, lines kept
const unsay = (s: string) => {
  if (!empty.size) return s;
  const re = new RegExp(`\\b(${[...empty].join('|')})\\s*\\(`, 'g');
  let out = '', at = 0;
  for (let m; (m = re.exec(s));) {
    if (/#[ \t]*define[ \t]+$/.test(s.slice(s.lastIndexOf('\n', m.index) + 1, m.index))) continue;
    let i = m.index + m[0].length, depth = 1;
    for (; i < s.length && depth; i++) depth += s[i] === '(' ? 1 : s[i] === ')' ? -1 : 0;
    out += s.slice(at, m.index) + s.slice(m.index, i).replace(/[^\n]/g, ' ');
    at = re.lastIndex = i;
  }
  return out + s.slice(at);
};
const written = (t: string) => {
  let s = unsay(t);
  if (paste.size) s = s.replace(new RegExp(`\\b(${[...paste.keys()].join('|')})\\(\\s*(\\w+)\\s*\\)`, 'g'),
    (_, m: string, a: string) => paste.get(m)![0] + a + paste.get(m)![1]);
  for (const h of hiding) for (const m of s.matchAll(new RegExp(`\\b${h}\\b[^;{}()]*?\\b(\\w+)\\s*\\(`, 'g'))) hidden.add(m[1]);
  if (word.size) s = s.replace(/^(?![ \t]*#).*$/gm, l =>
    l.replace(new RegExp(`\\b(${[...word.keys()].join('|')})\\b`, 'g'), w => word.get(w)!));
  return plainC(s);
};
const plain = new Map([...files].map(([n, t]) => [n, written(t)]));

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'clib-'));
const flat = (n: string) => n.replace(/\//g, '__');
const units: string[][] = [];
for (const n of [...plain.keys()].sort()) {
  let u = units[units.length - 1];
  const size = u ? u.reduce((s, g) => s + plain.get(g)!.length, 0) : 0;
  if (!u || path.dirname(u[0]) !== path.dirname(n) || size > 400_000) units.push(u = []);
  u.push(n);
}
const rels = ['src_def(F, L, N)', 'src_static(F, L)', 'src_decl(F, N)', 'src_call(F, L, N, X)', 'src_names(F, L, S, X)',
  'src_fnarg(F, L, N)', 'src_mode(X, M)', 'src_parg(X)', 'src_idarg(X, V)', 'src_gmode(V, M)'];
const back = (s: string) => s.replace(/"([^"]*__[^"]*\.[ch])"/g, (_, f: string) => `"${f.replace(/__/g, '/')}"`);
const rows: string[] = [...[...hidden].map(n => `cl_hidden("${n}").`)];
let next = 0;
await Promise.all(Array.from({ length: Math.max(1, os.cpus().length - 1) }, async () => {
  while (next < units.length) {
    const i = next++;
    const d = path.join(tmp, 'u', String(i));
    fs.mkdirSync(d, { recursive: true });
    for (const n of units[i]) fs.writeFileSync(path.join(d, flat(n)), plain.get(n)!, 'latin1');
    const tree = path.join(tmp, `tree${i}.rofl`);
    await run(tsTree, [d, '--out', tree]);
    const json = await run(rofl, ['load', '--json', ...rels.flatMap(r => ['--ask', r]), path.join(root, 'boot.rofl'),
      path.join(root, 'domains/cs/software/code/shell/scanner/userland.rofl'), tree]);
    for (const line of json.split('\n')) {
      if (!line.trim()) continue;
      for (const k of JSON.parse(line).keys as string[]) rows.push(back(k.replace(/^src_(\w+)\[main\]\(/, 'src_$1(')) + '.');
    }
    fs.rmSync(tree);
  }
}));
const raw = path.join(tmp, 'raw.rofl');
fs.writeFileSync(raw, ['edb(cl_hidden).', ...rels.map(r => `edb(${r.split('(')[0]}).`), ...new Set(rows)].join('\n') + '\n');
if (process.env.CLIB_RAW) fs.copyFileSync(raw, process.env.CLIB_RAW);

const c = path.join(root, 'domains/cs/software/code/c');
const g = path.join(root, 'domains/cs/software/code/graph');
const json = await run(rofl, ['load', '--json', '--ask', 'cl_api(N)', '--ask', 'cl_eff(N, E)', path.join(root, 'boot.rofl'),
  path.join(g, 'effects/vocabulary.rofl'), path.join(g, 'effects/c.rofl'), path.join(c, 'facts/musl-surface.rofl'),
  path.join(c, 'c-effects.rofl'), path.join(here, 'clib.rofl'), raw]);
fs.rmSync(tmp, { recursive: true });
const out: string[] = [];
for (const line of json.split('\n')) {
  if (!line.trim()) continue;
  for (const k of JSON.parse(line).keys as string[])
    out.push(k.replace(/^cl_api\[main\]\(/, `lib_api(${id}, `).replace(/^cl_eff\[main\]\(/, `lib_eff(${id}, `) + '.');
}
console.error(`clib.ts: ${id}: ${files.size} files in ${units.length} units, ${out.filter(r => r.startsWith('lib_api')).length} offered`);
process.stdout.write([...new Set(out)].sort().join('\n') + '\n');
