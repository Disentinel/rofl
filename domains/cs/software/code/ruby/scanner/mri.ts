// mri.ts — RUBY'S CORE AND STANDARD LIBRARY, TAKEN FROM MRI'S OWN SOURCES.
//
//   node --experimental-strip-types domains/cs/software/code/ruby/scanner/mri.ts SRC [--out F]
//
// SRC is a release of MRI unpacked (ruby-4.0.10). Its C (the core, the generated .rbinc of the builtin .rb, the bundled
// extensions a program requires most: socket, etc, pty, stringio, io/console, json) is said plainly for a grammar that runs
// no preprocessor (c/scanner/plain.ts, the Linux side of each conditional), read by ts_tree (@graph's scanner) and asked
// through shell/scanner/userland.rofl (any C body) and scanner/mri.rofl (which C each method is), a directory at a time;
// the builtin .rb are read the same way for the C their `Primitive` calls reach. Then one world, scanner/link.rofl over
// those rows and @c (musl's own effects), follows each method down to the C library and writes what it does:
// facts/mri-surface.rofl (or F).
import { execFile } from 'node:child_process';
import * as os from 'node:os';
import * as fs from 'node:fs';
import * as path from 'node:path';
import { plainC, linuxOnly } from '../../c/scanner/plain.ts';

const here = path.dirname(new URL(import.meta.url).pathname);
const code = path.resolve(here, '../..');
const root = path.resolve(code, '../../../..');
const args = process.argv.slice(2);
const outAt = args.indexOf('--out');
const out = outAt >= 0 ? args.splice(outAt, 2)[1] : path.join(here, '../facts/mri-surface.rofl');
const src = args[0];
if (!src) throw new Error('usage: mri.ts SRC [--out F]');

const tsTree = path.join(code, 'graph/scanner/ts_tree/target/release/ts_tree');
const rofl = path.join(root, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');
for (const b of [tsTree, rofl]) if (!fs.existsSync(b)) throw new Error(`${b} is not built`);
const run = (bin: string, a: string[]) => new Promise<string>((ok, no) =>
  execFile(bin, a, { encoding: 'utf8', maxBuffer: 1 << 30 }, (e, o) => e ? no(e) : ok(o)));
const version = /RUBY_VERSION\s+"([^"]+)"/.exec(fs.readFileSync(path.join(src, 'version.h'), 'utf8'))?.[1]
  ?? /RUBY_API_VERSION_MAJOR (\d+)/.exec(fs.readFileSync(path.join(src, 'include/ruby/version.h'), 'utf8'))?.[1] ?? '?';
const ls = (d: string, re: RegExp) => fs.existsSync(path.join(src, d))
  ? fs.readdirSync(path.join(src, d)).filter(f => re.test(f)).map(f => path.join(d, f)) : [];

// THE FILES: the core's C, its headers and the .rbinc MRI generated from the builtin .rb; the extensions; the builtin .rb.
// Not the compiler, the JITs, the debugger's hooks, the other systems' ports, the generators run at build time
const notCore = /^(goruby|miniinit|dmy\w*|main|addr2line|yjit|zjit|jit|vm_dump|debug_counter|mjit\w*|win32\w*|cygwin\w*|\w*_prelude|loadpath|localeinit)\.(c|rbinc)$/;
const exts = ['socket', 'etc', 'pty', 'stringio', 'io/console', 'json/generator', 'json/parser', 'json'];
const cFiles = [
  ...ls('.', /\.(c|h|rbinc)$/).filter(f => !notCore.test(path.basename(f)) && !/_win32\.(c|h)$/.test(f)),
  ...ls('internal', /\.h$/),
  ...ls('missing', /\.c$/).filter(f => /^(setproctitle|explicit_bzero)\.c$/.test(path.basename(f))),
  ...ls('include/ruby', /\.h$/).filter(f => !/^(win32|cygwin)/.test(path.basename(f))),
  // (ext/socket's own getaddrinfo.c and getnameinfo.c are built only where the C library lacks them)
  ...exts.flatMap(e => ls('ext/' + e, /\.(c|h)$/)).filter(f => !/^ext\/socket\/get(addr|name)info\.c$/.test(f)),
];
const builtinRb = ls('.', /\.rb$/).filter(f => !/^(KNOWNBUGS|gem_prelude|golf_prelude|yjit|zjit|jit_\w+)\.rb$/.test(path.basename(f)));

// units of a few files, by directory, each a directory of its own for ts_tree
const tmp = fs.mkdtempSync('/tmp/mri-');
const flat = (n: string) => n.replace(/^\.\//, '').replace(/\//g, '__');
const units: string[][] = [];
for (const n of [...cFiles].sort()) {
  let u = units[units.length - 1];
  const size = u ? u.reduce((s, g) => s + fs.statSync(path.join(src, g)).size, 0) : 0;
  if (!u || path.dirname(u[0]) !== path.dirname(n) || size > 400_000) units.push(u = []);
  u.push(n);
}
units.push(builtinRb);
const shellC = path.join(code, 'shell/scanner/userland.rofl');
const rels = ['src_rbsend(F, L, V, M)', 'src_def(F, L, N)', 'src_static(F, L)', 'src_call(F, L, N, X)', 'src_names(F, L, S, X)', 'src_fnarg(F, L, N)',
  'src_mode(X, M)', 'src_lit(X, S)', 'src_parg(X)', 'src_idarg(X, V)', 'src_gmode(V, M)',
  'src_rbuse(F, L, N)', 'src_dead(X)', 'src_typearg(F, L, S)', 'src_rbclass(V, N, U)', 'src_rbunder(V, O)', 'src_rbdef(F, V, K, N, Fn, A)', 'src_rbalias(V, N, O)', 'src_rbconst(N, V)',
  'src_rdef(F, O, N, K)', 'src_rprim(F, O, N, K, P, L)'];
// a macro of a file that defines methods (`define_filetest_function(name, func, argc)` is a module function of FileTest and
// a singleton method of File) is written out where the file calls it, so that each definition is a call of its own
const definers = (t: string) => {
  const ms = [...t.matchAll(/^[ \t]*#[ \t]*define[ \t]+(\w+)\(([^)]*)\)((?:[^\n]*\\\r?\n)*[^\n]*)/gm)]
    .filter(m => /\brb_define_\w+\s*\(/.test(m[3]));
  for (const [, name, ps, body] of ms) {
    const params = ps.split(',').map(p => p.trim());
    const text = body.replace(/\\\r?\n/g, ' ').replace(/^\s*do\s*\{|\}\s*while\s*\(\s*(0|false)\s*\)\s*$/g, '');
    t = t.replace(new RegExp(`(^|[^#\\w])${name}\\(([^()]*(?:\\([^()]*\\)[^()]*)*)\\)`, 'gm'), (whole, pre: string, as: string) => {
      if (/define\s+$/.test(pre)) return whole;
      const vals = as.split(',').map(a => a.trim());
      return pre + text.replace(/\b\w+\b/g, w => { const i = params.indexOf(w); return i >= 0 ? vals[i] : w; }).trim().replace(/;$/, '');
    });
  }
  return t;
};
// a builtin .rb's inline C (`Primitive.cexpr! 'NIL_P(category)'` at line 53 of warning.rb) is the function MRI compiled it
// into (`builtin_inline_class_53` of warning.rbinc): the call is written as a call of that function
const inline = (n: string, t: string) => {
  const inc = path.join(src, n.replace(/\.rb$/, '.rbinc'));
  if (!fs.existsSync(inc)) return t;
  const at = new Map([...fs.readFileSync(inc, 'latin1').matchAll(/\b(builtin_inline_\w+?_(\d+))\(/g)].map(m => [Number(m[2]), m[1]]));
  return t.split('\n').map((l, i) => at.has(i + 1) ? l.replace(/\bPrimitive\.c(expr|stmt)!/, `Primitive.${at.get(i + 1)}`) : l).join('\n');
};
// an assertion checks the runtime's own state and reports a bug (RUBY_ASSERT(rb_shape_verify_consistency(..)), VM_ASSERT):
// what it calls is no act of the method, so its text goes, every line where it was
const asserts = /\b(RUBY_ASSERT\w*|VM_ASSERT\w*|RUBY_DEBUG_LOG\w*|RUBY_DEBUG_PRINT\w*|RUBY_DEBUG_THREAD\w*|assert|VM_ASSERT_TYPE\w*|GC_ASSERT|SHAPE_ASSERT\w*|RACTOR_ASSERT\w*|ASSERT_vm_\w*|RB_DEBUG_COUNTER_INC\w*)\s*\(/g;
const noAsserts = (t: string) => {
  let out = '', at = 0;
  for (const m of t.matchAll(asserts)) {
    if (m.index! < at || /#\s*define\s+$/.test(t.slice(Math.max(0, m.index! - 40), m.index!))) continue;
    let i = m.index! + m[0].length, depth = 1;
    while (i < t.length && depth > 0) { const ch = t[i++]; if (ch === '(') depth++; else if (ch === ')') depth--; }
    out += t.slice(at, m.index!) + t.slice(m.index!, i).replace(/[^\n]/g, ' ');
    at = i;
  }
  return out + t.slice(at);
};
// a build option off by default (`#define RUBY_DEBUG 0`, `#define VM_CHECK_MODE 0`, and one said by those alone:
// `#define SHAPE_DEBUG (VM_CHECK_MODE > 0)`): a part only it switches on is not built
const offOpts = new Set<string>();
{
  const defs = new Map<string, string>();
  for (const f of cFiles) for (const m of fs.readFileSync(path.join(src, f), 'latin1').matchAll(/^[ \t]*#[ \t]*define[ \t]+([A-Z_][A-Z0-9_]*)[ \t]+([^\n]*)$/gm))
    if (!defs.has(m[1])) defs.set(m[1], m[2].replace(/\/[*/].*$/, '').trim());
  for (const [k, v] of defs) if (/^\(?\s*0\s*\)?$/.test(v)) offOpts.add(k);
  // and a switch for debugging no source defines (`#ifdef ONIG_DEBUG_SEARCH`, `#if defined(FIBER_POOL_ALLOCATION_FREE) &&
  // ..`): set only by hand, for a build that prints what it does
  for (const f of cFiles) for (const m of fs.readFileSync(path.join(src, f), 'latin1').matchAll(/^[ \t]*#[ \t]*(?:if|ifdef|elif)\b([^\n]*)$/gm))
    for (const x of m[1].matchAll(/[A-Za-z_]\w*/g))
      if (!defs.has(x[0]) && /DEBUG|TRACE|VERBOSE|DUMP|PRINT|PROFIL|STATISTIC|_STAT\b|CHECK_MODE|ALLOCATION_FREE|_LOG$/.test(x[0])) offOpts.add(x[0]);
  for (let more = true; more;) {
    more = false;
    for (const [k, v] of defs) {
      const names = [...v.matchAll(/[A-Za-z_]\w*/g)].map(x => x[0]).filter(x => x !== 'defined');
      if (!offOpts.has(k) && names.length && names.every(x => offOpts.has(x)) && /^[\w\s()<>=!&|0-9]*$/.test(v) && !/\|\|/.test(v)) {
        offOpts.add(k); more = true;
      }
    }
  }
}
// what ./configure finds on Linux: `#ifndef HAVE_GETCWD` (MRI's own getcwd) is not built, `#ifdef HAVE_X` of an X
// Linux lacks is not either
const cfg = fs.readFileSync(path.join(import.meta.dirname, 'have-linux.txt'), 'utf8').split('\n').filter(x => /^-?[A-Z]/.test(x));
const have = new Set(cfg.filter(x => !x.startsWith('-'))), lacks = new Set(cfg.filter(x => x.startsWith('-')).map(x => x.slice(1)));
// (an extension's own HAVE_* its extconf.rb decides, not configure: left as they are)
const unset = (f: string) => (x: string) => offOpts.has(x) || lacks.has(x) || !f.startsWith('ext/') && /^HAVE_/.test(x) && !have.has(x);
const offFile = path.join(tmp, 'off.rofl');
fs.writeFileSync(offFile, 'edb(off_opt).\n' + [...offOpts].sort().map(x => `off_opt("${x}").`).join('\n') + '\n');
const back = (s: string) => s.replace(/"([^"]*__[^"]*\.(?:[ch]|rbinc|rb))"/g, (_, f: string) => `"${f.replace(/__/g, '/')}"`);
const rows: string[] = [];
let next = 0;
await Promise.all(Array.from({ length: Math.max(1, os.cpus().length - 1) }, async () => {
  while (next < units.length) {
    const i = next++;
    const d = path.join(tmp, 'u', String(i));
    fs.mkdirSync(d, { recursive: true });
    for (const n of units[i]) {
      const t = fs.readFileSync(path.join(src, n), 'latin1');
      // a .rbinc is C (written for the grammar as a .c); a builtin .rb stays Ruby
      const name = flat(n).replace(/\.rbinc$/, '.rbinc.c');
      fs.writeFileSync(path.join(d, name), n.endsWith('.rb') ? inline(n, t) : plainC(linuxOnly(noAsserts(definers(t)), unset(n), x => have.has(x))), 'latin1');
    }
    const tree = path.join(tmp, `tree${i}.rofl`);
    await run(tsTree, [d, '--out', tree]);
    const json = await run(rofl, ['load', '--json', ...rels.flatMap(r => ['--ask', r]), path.join(root, 'boot.rofl'), shellC,
      path.join(here, 'mri.rofl'), offFile, tree]);
    for (const line of json.split('\n')) {
      if (!line.trim()) continue;
      for (const k of JSON.parse(line).keys as string[])
        rows.push(back(k.replace(/^src_(\w+)\[main\]\(/, 'src_$1(').replace(/\.rbinc\.c"/g, '.rbinc"')) + '.');
    }
    fs.rmSync(tree);
  }
}));
const raw = path.join(tmp, 'raw.rofl');
fs.writeFileSync(raw, [...rels.map(r => `edb(${r.split('(')[0]}).`), ...new Set(rows)].join('\n') + '\n');
console.error(`mri.ts: ${cFiles.length + builtinRb.length} files in ${units.length} units, ${rows.length} rows`);
if (process.env.MRI_RAW) fs.copyFileSync(raw, process.env.MRI_RAW);

// THE LINK: each method's effects, over @c
const outRels = ['rb_meth(R, K, Kind, Lo, Hi, S)', 'rb_eff(R, K, Kind, E)', 'rb_up(C, U)',
  'rb_libc_unsaid(N)'];
const g = path.join(code, 'graph'), c = path.join(code, 'c');
const json = await run(rofl, ['load', '--json', ...outRels.flatMap(r => ['--ask', r]), path.join(root, 'boot.rofl'),
  path.join(g, 'effects/vocabulary.rofl'), path.join(g, 'effects/c.rofl'), path.join(c, 'facts/musl-surface.rofl'),
  path.join(c, 'c-effects.rofl'), path.join(here, 'link.rofl'), raw]);
const outRows: string[] = [];
for (const line of json.split('\n')) {
  if (!line.trim()) continue;
  for (const k of JSON.parse(line).keys as string[]) outRows.push(k.replace(/^(\w+)\[main\]\(/, '$1(') + '.');
}
if (!process.env.MRI_KEEP) fs.rmSync(tmp, { recursive: true });
const head = `-- mri-surface.rofl — GENERATED by domains/cs/software/code/ruby/scanner/mri.ts from the sources of Ruby ${version}
-- (MRI: the core, its builtin .rb, the extensions ${exts.join(', ')}). Do not edit by hand: run the generator again over a
-- newer Ruby or after @c changes. What each relation says is in scanner/link.rofl.
${outRels.map(r => `edb(${r.split('(')[0]}).`).join(' ')}
`;
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, head + [...new Set(outRows)].sort().join('\n') + '\n');
console.error(`mri.ts: ${outRows.length} rows -> ${out}`);
