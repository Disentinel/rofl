// userland.ts — THE SHELL'S USERLAND, TAKEN FROM ITS OWN SOURCES.
//
//   node --experimental-strip-types domains/cs/software/code/shell/scanner/userland.ts SRC [--out F]
//
// SRC holds the release tarballs unpacked: bash-5.3 and GNU's coreutils, findutils, sed, grep, gzip, tar and diffutils.
// Each C file is said plainly for a grammar that runs no preprocessor (a function-like macro is a function that calls
// what its text calls; attributes go; a bash builtin's .def is its C, the help text blank), read by ts_tree (@graph's
// scanner) and asked through scanner/userland.rofl, a directory at a time. Then one world, scanner/link.rofl over those
// rows and @c (musl's own effects), joins each command's calls as its linker would, follows them down to the C library
// and writes what each command does, and which option decides it: facts/userland-surface.rofl (or F).
import { execFile } from 'node:child_process';
import * as os from 'node:os';
import * as fs from 'node:fs';
import * as path from 'node:path';

const here = path.dirname(new URL(import.meta.url).pathname);
const root = path.resolve(here, '../../../../../..');
const args = process.argv.slice(2);
const outAt = args.indexOf('--out');
const out = outAt >= 0 ? args.splice(outAt, 2)[1] : path.join(here, '../facts/userland-surface.rofl');
const src = args[0];
if (!src) throw new Error('usage: userland.ts SRC [--out F]');

const tsTree = path.join(root, 'domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree');
const rofl = path.join(root, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');
for (const b of [tsTree, rofl]) if (!fs.existsSync(b)) throw new Error(`${b} is not built`);
const run = (bin: string, a: string[]) => new Promise<string>((ok, no) =>
  execFile(bin, a, { encoding: 'utf8', maxBuffer: 1 << 30 }, (e, o) => e ? no(e) : ok(o)));
const walk = (d: string): string[] => fs.existsSync(d) ? fs.readdirSync(d, { withFileTypes: true }).flatMap(e =>
  e.isDirectory() ? walk(path.join(d, e.name)) : [path.join(d, e.name)]) : [];

// THE PACKAGES: the directory of each, the directories of its library (gnulib, bash's own), and its commands
const pkgs: { pkg: string; dir: string; lib: string[]; progs: (d: string) => Map<string, string[]> }[] = [];
const find = (pre: string) => fs.readdirSync(src).find(d => d.startsWith(pre + '-') && fs.statSync(path.join(src, d)).isDirectory());
const cIn = (d: string) => fs.existsSync(d) ? fs.readdirSync(d).filter(f => /\.(c|def)$/.test(f)).map(f => path.join(d, f)) : [];
// the files `NAME_SOURCES = ..` lists, its `$(vars)` written out, continued lines joined
const sources = (mk: string, base: string) => {
  const t = fs.readFileSync(mk, 'utf8').replace(/\\\n/g, ' ');
  const vars = new Map<string, string>();
  for (const m of t.matchAll(/^(\w+)\s*\+?=\s*(.*)$/gm)) vars.set(m[1], (vars.get(m[1]) ?? '') + ' ' + m[2]);
  const expand = (s: string): string => s.replace(/\$\((\w+)\)/g, (_, v: string) => expand(vars.get(v) ?? ''));
  const r = new Map<string, string[]>();
  for (const [k, v] of vars) {
    const m = /^(?:nodist_)?(\w+)_SOURCES$/.exec(k);
    if (!m || k.startsWith('nodist_')) continue;
    r.set(m[1], expand(v).split(/\s+/).filter(f => /\.c$/.test(f)).map(f => path.join(base, f)));
  }
  return r;
};
pkgs.push({ pkg: 'coreutils', dir: find('coreutils')!, lib: ['lib'], progs: d => {
  const listed = sources(path.join(d, 'src/local.mk'), d);
  const r = new Map<string, string[]>();
  const named = (k: string) => k === 'src_ginstall' ? 'install' : k === 'src__' ? '[' : k.replace(/^src_/, '');
  for (const m of fs.readFileSync(path.join(d, 'src/cu-progs.mk'), 'utf8').matchAll(/\+= src\/([\w[]+)$/gm)) {
    const k = m[1] === '[' ? 'src__' : m[1] === 'install' ? 'src_ginstall' : 'src_' + m[1].replace(/-/g, '_');
    const fs_ = listed.get(k) ?? [path.join(d, 'src', m[1] + '.c')];
    if (fs_.every(f => fs.existsSync(f))) r.set(named(k), fs_);
  }
  return r;
} });
pkgs.push({ pkg: 'findutils', dir: find('findutils')!, lib: ['lib', 'gl/lib', 'gnulib/lib'], progs: d => new Map([
  ['find', cIn(path.join(d, 'find'))],
  ['xargs', cIn(path.join(d, 'xargs'))],
]) });
pkgs.push({ pkg: 'sed', dir: find('sed')!, lib: ['lib'], progs: d => new Map([['sed', cIn(path.join(d, 'sed'))]]) });
pkgs.push({ pkg: 'grep', dir: find('grep')!, lib: ['lib'], progs: d => new Map([['grep', cIn(path.join(d, 'src'))]]) });
pkgs.push({ pkg: 'gzip', dir: find('gzip')!, lib: ['lib'], progs: d => new Map([['gzip', cIn(d)]]) });
pkgs.push({ pkg: 'tar', dir: find('tar')!, lib: ['lib', 'gnu'], progs: d => new Map([['tar', cIn(path.join(d, 'src'))]]) });
pkgs.push({ pkg: 'diffutils', dir: find('diffutils')!, lib: ['lib'], progs: d => {
  const l = sources(path.join(d, 'src/Makefile.am'), path.join(d, 'src'));
  return new Map(['diff', 'cmp', 'diff3', 'sdiff'].map(p => [p, l.get(p) ?? []]));
} });
// bash: the shell is one program; each builtin is a command whose entry is the function its .def names
pkgs.push({ pkg: 'bash', dir: find('bash')!, lib: ['lib/sh', 'lib/glob', 'lib/tilde', 'lib/readline'], progs: d => new Map([
  ['bash', [...cIn(d).filter(f => !/\/(mksyntax|mksignames|support|version|bashversion)\.c$/.test(f)), ...cIn(path.join(d, 'builtins'))
    .filter(f => !/\/(mkbuiltins|gen-helpfiles|psize)\.c$/.test(f))]],
]) });
for (const p of pkgs) if (!p.dir) throw new Error(`no ${p.pkg}-* in ${src}`);
const versionOf = (d: string) => d.replace(/^[a-z]+-/, '');

const blank = (s: string) => s.replace(/[^\n]/g, '');
const notCall = /^(if|while|for|switch|return|sizeof|do|defined|__typeof__|typeof|_Alignof|__attribute__|__asm__|asm|_Generic|alignof|static_assert)$/;
// C, said plainly, every line where it was
const plainC = (t: string) => t
  .replace(/^[ \t]*#[ \t]*define[ \t]+(\w+)(\(([^)]*)\))?((?:[^\n]*\\\r?\n)*[^\n]*)/gm, (_, name: string, _p, params: string | undefined, body: string) => {
    const nl = '\n'.repeat(body.split('\n').length - 1);
    if (params === undefined) return nl;
    const calls = [...new Set([...body.matchAll(/\b([A-Za-z_]\w*)\s*\(/g)].map(m => m[1]))].filter(c => !notCall.test(c));
    const names = [...new Set([...body.matchAll(/\b(stdout|stderr|stdin|STD(?:OUT|ERR|IN)_FILENO)\b/g)].map(m => m[1]))];
    return `static void ${name}(void) { ${[...calls.map(c => `${c}();`), ...names.map(n => `${n};`)].join(' ')} }` + nl;
  })
  .replace(/\b(_GL_ATTRIBUTE_\w+|ATTRIBUTE_\w+|_GL_ARG_NONNULL|_GL_INLINE|_GL_EXTERN_INLINE|NODISCARD|MAYBE_UNUSED|DEPRECATED|_Noreturn|__attribute__)\s*(\((?:[^()]|\([^()]*\))*\))?/g, '')
  .replace(/\b(__restrict|restrict|__inline__|__inline|_GL_UNUSED|UNUSED|INLINE|SHELL_VAR_ARGS)\b/g, '')
  ;
// a part only another system builds (`#if defined (O_XATTR)`, `#ifdef _WIN32`): its lines blank, its `#else` kept;
// of any other conditional the first part is kept
const notLinux = /^(__cplusplus|O_XATTR|_WIN32|__WIN32__|WIN32|__CYGWIN__|__MSDOS__|__DJGPP__|__EMX__|__OS2__|_AIX|__hpux|__sun|__APPLE__|__NetBSD__|__OpenBSD__|__FreeBSD__|__QNX__|__minix|__ANDROID__|MSDOS|VMS|__VMS)$/;
const linuxOnly = (t: string) => {
  const out: string[] = [];
  const stack: { off: boolean; mine: boolean }[] = [];
  const off = () => stack.some(s => s.off);
  for (const l of t.split('\n')) {
    const m = /^[ \t]*#[ \t]*(if|ifdef|ifndef|elif|else|endif)\b(.*)$/.exec(l);
    if (m) {
      const [, d, rest] = m;
      if (d === 'if' || d === 'ifdef' || d === 'ifndef') {
        const names = [...rest.matchAll(/[A-Za-z_]\w*/g)].map(x => x[0]).filter(x => x !== 'defined');
        const mine = d !== 'ifndef' && (/^\s*0\s*(\/[*/].*)?$/.test(rest) ||
          names.length > 0 && !/[!&]/.test(rest) && names.every(x => notLinux.test(x)));
        stack.push({ off: mine, mine });
        out.push('');
        continue;
      }
      const top = stack[stack.length - 1];
      if (top) {
        // of a part another system builds, the `#else`; of any other, the first part alone, so that the grammar reads
        // one consistent text (a branch of an initializer or a signature twice is no C)
        if (d === 'else' || d === 'elif') top.off = !top.mine;
        if (d === 'elif' && top.mine) top.mine = false;
        if (d === 'endif') stack.pop();
        out.push('');
        continue;
      }
    }
    out.push(off() ? '' : l);
  }
  return out.join('\n');
};
// a builtin's .def: `$BUILTIN cd` .. `$END` is its help, the C around it is the builtin's
const builtins: string[] = [];
const plainDef = (t: string) => {
  // the help text between $BUILTIN and $END is no C
  const lines = t.split('\n');
  let inDoc = true, name = '';   // the text before the first directive is the file's comment
  return lines.map(l => {
    const m = /^\$(\w+)\s*(.*)$/.exec(l);
    if (m) {
      if (m[1] === 'BUILTIN') { inDoc = true; name = m[2].trim(); }
      if (m[1] === 'FUNCTION' && name) builtins.push(`sh_builtin("${name}", "${m[2].trim()}").`);
      if (m[1] === 'END' || m[1] === 'PRODUCES') inDoc = false;
      return '';
    }
    return inDoc ? '' : l;
  }).join('\n');
};

// every file once, under a name that says its package and path (`coreutils/src/cat.c`)
const tmp = fs.mkdtempSync('/tmp/userland-');
const files = new Map<string, string>();   // name -> text
const rows: string[] = [];
for (const p of pkgs) {
  const d = path.join(src, p.dir);
  const name = (f: string) => p.pkg + '/' + path.relative(d, f).replace(/\.def$/, '.c');
  const progDirs = [...new Set([...p.progs(d).values()].flat().map(f => path.dirname(f)))];
  const libFiles = [...p.lib.flatMap(l => walk(path.join(d, l))).filter(f => /\.(c|h)$/.test(f)),
    ...progDirs.flatMap(pd => fs.readdirSync(pd).filter(f => f.endsWith('.h')).map(f => path.join(pd, f)))]
    .filter((f, i, a) => !/\/(tests?|examples)\//.test(f) && a.indexOf(f) === i);
  for (const f of libFiles) { files.set(name(f), fs.readFileSync(f, 'latin1')); rows.push(`u_lib("${p.pkg}", "${name(f)}").`); }
  for (const [prog, fs_] of p.progs(d)) {
    rows.push(`u_pkg("${prog}", "${p.pkg}").`);
    for (const f of fs_) {
      if (!fs.existsSync(f)) continue;
      const t = fs.readFileSync(f, 'latin1');
      files.set(name(f), f.endsWith('.def') ? plainDef(t) : t);
      rows.push(`u_file("${prog}", "${name(f)}").`);
    }
  }
  rows.push(`u_version("${p.pkg}", "${versionOf(p.dir)}").`);
}
rows.push(...builtins);

// units of a few files, by directory, each a directory of its own for ts_tree
const flat = (n: string) => n.replace(/\//g, '__');
const units: string[][] = [];
for (const n of [...files.keys()].sort()) {
  let u = units[units.length - 1];
  const size = u ? u.reduce((s, g) => s + files.get(g)!.length, 0) : 0;
  if (!u || path.dirname(u[0]) !== path.dirname(n) || size > 400_000) units.push(u = []);
  u.push(n);
}
const rels = ['src_def(F, L, N)', 'src_static(F, L)', 'src_call(F, L, N, X)', 'src_names(F, L, S, X)', 'src_guard(X, G, P)',
  'src_fnarg(F, L, N)', 'src_mode(X, M)', 'src_lit(X, S)', 'src_opt(F, O, G, V)', 'src_long(F, Name, O)', 'src_optstr(F, S)',
  'src_init(F, G, V)', 'src_parg(X)', 'src_idarg(X, V)', 'src_gmode(V, M)'];
const back = (s: string) => s.replace(/"([^"]*__[^"]*\.[ch])"/g, (_, f: string) => `"${f.replace(/__/g, '/')}"`);
let next = 0;
await Promise.all(Array.from({ length: Math.max(1, os.cpus().length - 1) }, async () => {
  while (next < units.length) {
    const i = next++;
    const d = path.join(tmp, 'u', String(i));
    fs.mkdirSync(d, { recursive: true });
    for (const n of units[i]) fs.writeFileSync(path.join(d, flat(n)), plainC(linuxOnly(files.get(n)!)), 'latin1');
    if (process.env.USERLAND_PLAIN) fs.cpSync(d, process.env.USERLAND_PLAIN, { recursive: true });
    const tree = path.join(tmp, `tree${i}.rofl`);
    await run(tsTree, [d, '--out', tree]);
    const json = await run(rofl, ['load', '--json', ...rels.flatMap(r => ['--ask', r]), path.join(root, 'boot.rofl'),
      path.join(here, 'userland.rofl'), tree]);
    for (const line of json.split('\n')) {
      if (!line.trim()) continue;
      for (const k of JSON.parse(line).keys as string[]) rows.push(back(k.replace(/^src_(\w+)\[main\]\(/, 'src_$1(')) + '.');
    }
    fs.rmSync(tree);
  }
}));
const raw = path.join(tmp, 'raw.rofl');
fs.writeFileSync(raw, ['edb(u_lib). edb(u_pkg). edb(u_file). edb(u_version). edb(sh_builtin).',
  ...rels.map(r => `edb(${r.split('(')[0]}).`), ...new Set(rows)].join('\n') + '\n');
console.error(`userland.ts: ${files.size} files in ${units.length} units, ${rows.length} rows`);
if (process.env.USERLAND_RAW) { fs.copyFileSync(raw, process.env.USERLAND_RAW); if (!fs.existsSync(path.join(here, 'link.rofl'))) process.exit(0); }

// THE LINK: each command's effects, over @c
const c = path.join(root, 'domains/cs/software/code/c');
const g = path.join(root, 'domains/cs/software/code/graph');
const outRels = ['sh_cmd(N, K)', 'sh_eff(N, E)', 'sh_eff_if(N, E, O)', 'sh_eff_unless(N, E, O)', 'sh_long(N, L, O)',
  'sh_optstr(N, S)', 'sh_env(N, V)', 'sh_via(N, E, Fn)', 'sh_libc_unsaid(N)'];
const json = await run(rofl, ['load', '--json', ...outRels.flatMap(r => ['--ask', r]), path.join(root, 'boot.rofl'),
  path.join(g, 'effects/vocabulary.rofl'), path.join(g, 'effects/c.rofl'), path.join(c, 'facts/musl-surface.rofl'),
  path.join(c, 'c-effects.rofl'), path.join(here, 'link.rofl'), raw]);
const outRows: string[] = [];
for (const line of json.split('\n')) {
  if (!line.trim()) continue;
  for (const k of JSON.parse(line).keys as string[]) outRows.push(k.replace(/^(\w+)\[main\]\(/, '$1(') + '.');
}
fs.rmSync(tmp, { recursive: true });
const head = `-- userland-surface.rofl — GENERATED by domains/cs/software/code/shell/scanner/userland.ts from ${pkgs.map(p => p.dir).join(', ')}
-- (GNU's releases, unpacked). Do not edit by hand: run the generator again over newer releases. What each relation
-- says is in scanner/link.rofl.
edb(sh_cmd). edb(sh_eff). edb(sh_eff_if). edb(sh_eff_unless). edb(sh_long). edb(sh_optstr). edb(sh_env). edb(sh_via). edb(sh_libc_unsaid).
`;
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, head + [...new Set(outRows)].sort().join('\n') + '\n');
console.error(`userland.ts: ${outRows.length} rows -> ${out}`);
