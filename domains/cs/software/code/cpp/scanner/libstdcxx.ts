// libstdcxx.ts — C++'S STANDARD LIBRARY, TAKEN FROM ITS OWN SOURCES.
//
//   node --experimental-strip-types domains/cs/software/code/cpp/scanner/libstdcxx.ts GCC_SRC [--out F]
//
// GCC_SRC is a checkout of GCC at a release tag (releases/gcc-16.2.0; only libstdc++-v3 is read). The headers a program
// includes (include/std, include/bits, include/c_global) and the .cc beneath them (src/c++98 to c++26, the stdio and
// locale layers of config/, libsupc++) are read by ts_tree (@graph's scanner) a few files at a time and asked through
// libstdcxx.rofl. tree-sitter runs no preprocessor, so a few forms are first said plainly, line for line: the macros
// that stand for attributes and namespaces (`_GLIBCXX_NOEXCEPT`, `_GLIBCXX_BEGIN_NAMESPACE_VERSION`) are blank, a
// function-like macro is a function that calls what its text calls, and an object-like one whose text calls a function
// (`#define _GLIBCXX_NPROCS get_nprocs()`) is such a function, called where the macro is written.
// Writes facts/libstdcxx-surface.rofl (or F).
import { execFile } from 'node:child_process';
import * as os from 'node:os';
import * as fs from 'node:fs';
import * as path from 'node:path';

const here = path.dirname(new URL(import.meta.url).pathname);
const root = path.resolve(here, '../../../../../..');
const args = process.argv.slice(2);
const outAt = args.indexOf('--out');
const out = outAt >= 0 ? args.splice(outAt, 2)[1] : path.join(here, '../facts/libstdcxx-surface.rofl');
const gcc = args[0];
if (!gcc) throw new Error('usage: libstdcxx.ts GCC_SRC [--out F]');
const src = path.join(gcc, 'libstdc++-v3');

const parts = ['include/std', 'include/bits', 'include/c_global', 'src/c++98', 'src/c++11', 'src/c++17', 'src/c++20',
  'src/c++23', 'src/c++26', 'src/shared', 'src/filesystem', 'config/io', 'config/locale/gnu', 'config/os/gnu-linux', 'libsupc++'];
// src/filesystem is the Filesystem TS, std::experimental: only the header the C++17 one shares with it
const take = (rel: string) => /^include\/(std|c_global)\/[a-z_0-9]+$/.test(rel) ||
  (/\.(h|tcc|cc)$/.test(rel) && !/^src\/filesystem\/.*\.cc$/.test(rel));

const tsTree = path.join(root, 'domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree');
const rofl = path.join(root, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');
for (const b of [tsTree, rofl]) if (!fs.existsSync(b)) throw new Error(`${b} is not built`);
const run = (bin: string, a: string[]) => new Promise<[string, string]>((ok, no) =>
  execFile(bin, a, { encoding: 'utf8', maxBuffer: 1 << 30 }, (e, o, er) => e ? no(e) : ok([o, er])));
const version = fs.readFileSync(path.join(gcc, 'gcc/BASE-VER'), 'utf8').trim();

const walk = (d: string): string[] => fs.readdirSync(d, { withFileTypes: true }).flatMap(e =>
  e.isDirectory() ? walk(path.join(d, e.name)) : [path.join(d, e.name)]);
const files = parts.flatMap(p => walk(path.join(src, p))).map(f => path.relative(src, f)).filter(take).sort();
const text = new Map(files.map(f => [f, fs.readFileSync(path.join(src, f), 'latin1')]));

// an object-like macro whose text calls a function (not a configuration switch)
const objMacro = new Set<string>();
// a macro that opens or closes a namespace (`#define _GLIBCXX_BEGIN_NAMESPACE_FILESYSTEM namespace filesystem {`) is
// written out wherever it stands, the header that uses it included
const nsMacro = new Map<string, string>();
for (const t of text.values())
  for (const m of t.matchAll(/^[ \t]*#[ \t]*define[ \t]+(\w+)[ \t]+(namespace \w+ \{|\})[ \t]*$/gm)) nsMacro.set(m[1], m[2]);
const notCall = /^(if|while|for|switch|return|sizeof|do|defined|__typeof__|typeof|decltype|noexcept|alignof|static_cast|reinterpret_cast|const_cast|__attribute__|__builtin_expect|__try|__catch|catch)$/;
const callsOf = (body: string) => [...new Set([...body.matchAll(/\b([A-Za-z_]\w*)\s*\(/g)].map(m => m[1]))].filter(c => !notCall.test(c));
for (const t of text.values())
  for (const m of t.matchAll(/^[ \t]*#[ \t]*define[ \t]+(\w+)[ \t]+([^\n]*\b[A-Za-z_]\w*\s*\([^\n]*)$/gm))
    if (!/^_GLIBCXX_(USE|HAVE|HAS)_/.test(m[1]) && callsOf(m[2]).length) objMacro.add(m[1]);
/^(if|while|for|switch|return|sizeof|do|defined|__typeof__|typeof|decltype|noexcept|alignof|static_cast|reinterpret_cast|const_cast|__attribute__|__builtin_expect)$/;
const paren = String.raw`\((?:[^()]|\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\))*\)`;
const blank = (s: string) => s.replace(/[^\n]/g, '');
const plain = (t: string) => {
  t = firstBranch(t).replace(/\\\r?\n/g, ' \u0001')
    .replace(/^[ \t]*#[ \t]*define[ \t]+(\w+)(\([^)]*\))?([^\n]*)/gm, (_, name: string, params: string | undefined, body: string) => {
      const nl = ' \u0001'.repeat(body.split('\u0001').length - 1);
      const calls = callsOf(body);
      if (!params && !objMacro.has(name) || /^(_GLIBCXX|__glibcxx_)/.test(name) && !objMacro.has(name)) return nl;
      return `static void ${name}() { ${calls.map(c => `${c}();`).join(' ')} }` + nl;
    })
    .replace(/\u0001/g, '\n');
  for (const name of objMacro) t = t.replace(new RegExp(`^([^#\\n].*)?\\b${name}\\b(?!\\s*\\()`, 'gm'), `$1${name}()`);
  return said(t);
};
// of each #if .. #elif .. #else .. #endif one group stays: the first that holds for Linux and the newest standard
// (`#if _GLIBCXX_USE_GETCWD`; the fallback after #else is not; not `#ifdef _GLIBCXX_FILESYSTEM_IS_WINDOWS`, not `#if 0`);
// the directives themselves go, every line where it was
const foreign = /\b\w*(WIN32|WIN64|WINDOWS|MINGW|APPLE|DARWIN|MACH__|BSD|_AIX|HPUX|hpux|__sun|SOLARIS|CYGWIN|VXWORKS|QNX|HAIKU|EMSCRIPTEN|__AVR|RTEMS|_CRT_)\w*/;
// an #if is reckoned as GCC 16 sees it for the newest standard on Linux (`__cplusplus < 201103L` is false); a name it does
// not know is taken as set, but a debug, parallel or other-system mode
const known: Record<string, number> = { __cplusplus: 202602, __GNUC__: 16, __GNUC_MINOR__: 2, __GLIBC__: 2, __GLIBC_MINOR__: 42,
  __STDC_HOSTED__: 1, _GLIBCXX_USE_CXX11_ABI: 1, _GLIBCXX_DEBUG: 0, _GLIBCXX_ASSERTIONS: 0, _GLIBCXX_PARALLEL: 0,
  _GLIBCXX_PROFILE: 0, _GLIBCXX_CONCEPT_CHECKS: 0, __STRICT_ANSI__: 0, _GLIBCXX_INLINE_VERSION: 0, __clang__: 0,
  __INTEL_COMPILER: 0, __NVCC__: 0, __CUDACC__: 0, _GLIBCXX_DEBUG_PEDANTIC: 0, __OPTIMIZE__: 1 };
// a name the file itself defines is set only past a #define of it that stays (`USE_MT19937`, defined in a fallback)
let defs = new Map<string, number>();
const value = (id: string) => foreign.test(id) ? 0 : defs.get(id) ?? known[id] ?? 1;
const reckon = (c: string): boolean => {
  const e = c.replace(/\/\/.*$|\/\*.*?(\*\/|$)/g, '')
    .replace(/\bdefined\s*\(\s*(\w+)\s*\)|\bdefined\s+(\w+)/g, (_, a: string, b: string) => String(value(a ?? b) ? 1 : 0))
    .replace(/__has_(include|builtin|attribute|cpp_attribute|feature)\s*\((?:[^()]|\([^()]*\))*\)/g, '1')
    .replace(/\b(\d+)[uUlL]*\b/g, '$1')
    .replace(/\b[A-Za-z_]\w*\b/g, id => String(value(id)));
  if (!/^[\d\s()!<>=&|+\-*\/%?:~^]*$/.test(e)) return true;
  try { return Boolean(Function(`return (${e});`)()); } catch { return true; }
};
const holds = (d: string, c: string) => {
  if (d === 'if' || d === 'elif') return reckon(c);
  const set = value(/\w+/.exec(c)?.[0] ?? '') !== 0;
  return d.endsWith('ndef') ? !set : set;
};
const firstBranch = (t: string) => {
  defs = new Map([...t.matchAll(/^[ \t]*#[ \t]*define[ \t]+(\w+)/gm)].map(m => [m[1], 0]));
  const stack: { keep: boolean; taken: boolean }[] = [];
  const keeping = () => stack.every(f => f.keep);
  let more = false;
  return t.split('\n').map(line => {
    // a directive continued on the next line is one directive
    if (more) { more = /\\\s*$/.test(line); return ''; }
    const d = /^[ \t]*#[ \t]*(if|ifdef|ifndef|elif|elifdef|elifndef|else|endif)\b(.*)/.exec(line);
    if (!d) {
      if (!keeping()) return '';
      const m = /^[ \t]*#[ \t]*(define|undef)[ \t]+(\w+)/.exec(line);
      if (m) defs.set(m[2], m[1] === 'define' ? 1 : 0);
      return line;
    }
    more = /\\\s*$/.test(line);
    if (d[1].startsWith('if')) {
      const keep = holds(d[1], d[2]);
      stack.push({ keep, taken: keep });
    } else if (d[1] === 'endif') stack.pop();
    else if (stack.length) {
      const f = stack[stack.length - 1];
      f.keep = !f.taken && (d[1] === 'else' || holds(d[1], d[2]));
      f.taken ||= f.keep;
    }
    return '';
  }).join('\n');
};
const said = (t: string) => t
    .replace(/\b_GLIBCXX_\w+\b/g, w => nsMacro.get(w) ?? w)
    .replace(/\b_GLIBCXX_STD_[CA]\b/g, 'std').replace(/\b__try\b/g, 'try').replace(/\b__catch\b/g, 'catch')
    .replace(/\b__throw_exception_again\b/g, 'throw')
    .replace(new RegExp(String.raw`__attribute__\s*\(${paren}\)`, 'g'), blank)
    .replace(new RegExp(String.raw`\b(_GLIBCXX\w*|__glibcxx_\w+)\b(\s*${paren})?`, 'g'), (w, name: string) =>
      objMacro.has(name) ? w : blank(w))
    .replace(/\b(__restrict|__restrict__|__extension__|__inline)\b/g, '');

// units of a few files, a directory at a time, about 300 KB of source each
const tmp = fs.mkdtempSync('/tmp/libstdcxx-');
const units: { dir: string; files: Map<string, string> }[] = [];
for (const f of files) {
  const d = path.dirname(f);
  let u = units[units.length - 1];
  const size = u ? [...u.files.keys()].reduce((n, g) => n + text.get(g)!.length, 0) : 0;
  if (!u || u.dir !== d || size > 300_000) units.push(u = { dir: d, files: new Map() });
  // a header is C++ to ts_tree by its extension: .hpp after its own; a .cc stays
  u.files.set(f, path.basename(f) + (/\.cc$/.test(f) ? '' : '.hpp'));
}
units.forEach((u, i) => {
  const d = path.join(tmp, 'u', String(i));
  fs.mkdirSync(d, { recursive: true });
  for (const [f, as] of u.files) fs.writeFileSync(path.join(d, as), plain(text.get(f)!), 'latin1');
});

const rel = ['src_def(F, L, O, N, Lo, Hi)', 'src_decl(O, N, Lo, Hi, S, P)', 'src_class(C, P)', 'src_base(C, B)',
  'src_alias(O, A, T)', 'src_nsalias(A, N)', 'src_field(C, F, T)', 'src_var(F, L, V, T)', 'src_ret(O, N, T)',
  'src_call(F, L, K, S, N, A, CL)', 'src_using(N, S)', 'src_ns(F, L, N, W)', 'src_arg(F, L, CL, S, I, V)',
  'src_param(F, L, I, T)', 'src_place(F, L, CL, V)', 'src_fptr(F, L, V, G)'];
const rows: string[] = [];
let broken = 0;
const one = async (i: number) => {
  const u = units[i];
  const d = path.join(tmp, 'u', String(i));
  const tree = path.join(tmp, `tree${i}.rofl`);
  const [, told] = await run(tsTree, [d, '--out', tree]);
  broken += Number(/(\d+) with a part/.exec(told)?.[1] ?? 0);
  const back = new Map([...u.files].map(([f, as]) => [as, f]));
  const [json] = await run(rofl, ['load', '--json', ...rel.flatMap(r => ['--ask', r]), path.join(root, 'boot.rofl'),
    path.join(here, 'libstdcxx.rofl'), tree]);
  for (const line of json.split('\n')) {
    if (!line.trim()) continue;
    for (const k of JSON.parse(line).keys as string[])
      rows.push(k.replace(/^src_(def|var|call|ns|arg|param|place|fptr)\[main\]\("([^"]+)"/, (_, r: string, as: string) => `cxx_${r}("${back.get(as) ?? as}"`)
        .replace(/^src_(\w+)\[main\]\(/, 'cxx_$1(') + '.');
  }
};
let next = 0;
await Promise.all(Array.from({ length: Math.max(1, os.cpus().length - 1) }, async () => {
  while (next < units.length) await one(next++);
}));
if (!process.env.KEEP) fs.rmSync(tmp, { recursive: true }); else console.error(tmp);

const head = `-- libstdcxx-surface.rofl — GENERATED by domains/cs/software/code/cpp/scanner/libstdcxx.ts from GCC ${version}'s libstdc++
-- (${parts.join(', ')}). Do not edit by hand: run the generator again over a newer release. What each relation says is
-- in scanner/libstdcxx.rofl (src_X there is cxx_X here).
${rel.map(r => `edb(cxx_${r.slice(4, r.indexOf('('))}).`).join(' ')}
`;
const uniq = [...new Set(rows)].sort();
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, head + uniq.join('\n') + '\n');
console.error(`libstdcxx.ts: ${files.length} files in ${units.length} units (${broken} with a part the grammar could not read), ${uniq.length} rows -> ${out}`);
