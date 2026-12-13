// musl.ts — C'S STANDARD LIBRARY, TAKEN FROM ITS OWN SOURCES.
//
//   node --experimental-strip-types domains/cs/software/code/c/scanner/musl.ts MUSL_SRC [--out F]
//
// MUSL_SRC is a checkout of musl at a release tag (v1.2.6). What musl builds for x86_64 is read: every src/D/N.c unless
// src/D/x86_64/ holds N in assembly or in C of its own, the C of src/D/x86_64/, the headers beneath src/ and
// arch/x86_64 (the system call stubs), and the public headers of include/ (what a program can call). ts_tree (@graph's
// scanner) reads them a few files at a time and musl.rofl is asked over each. tree-sitter runs no preprocessor, so a few
// forms are first said plainly, line for line: a function-like macro is a function of as many parameters that calls what
// its text calls and names the system calls (SYS_x) its text names; `__SYSCALL_DISP(f, ..)` pastes the number of
// arguments to f, so it calls f0 to f7; `socketcall(connect, ..)` pastes SYS_ to its first argument, so it names
// SYS_connect; `weak_alias(a, b);` is a function b that calls a; the attributes `hidden` and `weak` and
// `__attribute__((..))` are blank. Writes facts/musl-surface.rofl (or F).
import { execFile } from 'node:child_process';
import * as os from 'node:os';
import * as fs from 'node:fs';
import * as path from 'node:path';

const here = path.dirname(new URL(import.meta.url).pathname);
const root = path.resolve(here, '../../../../../..');
const args = process.argv.slice(2);
const outAt = args.indexOf('--out');
const out = outAt >= 0 ? args.splice(outAt, 2)[1] : path.join(here, '../facts/musl-surface.rofl');
const musl = args[0];
if (!musl) throw new Error('usage: musl.ts MUSL_SRC [--out F]');
const arch = 'x86_64';

const tsTree = path.join(root, 'domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree');
const rofl = path.join(root, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');
for (const b of [tsTree, rofl]) if (!fs.existsSync(b)) throw new Error(`${b} is not built`);
const run = (bin: string, a: string[]) => new Promise<[string, string]>((ok, no) =>
  execFile(bin, a, { encoding: 'utf8', maxBuffer: 1 << 30 }, (e, o, er) => e ? no(e) : ok([o, er])));
const version = fs.readFileSync(path.join(musl, 'VERSION'), 'utf8').trim();

const walk = (d: string): string[] => fs.readdirSync(d, { withFileTypes: true }).flatMap(e =>
  e.isDirectory() ? walk(path.join(d, e.name)) : [path.join(d, e.name)]);
const rel = (f: string) => path.relative(musl, f);
const all = walk(path.join(musl, 'src')).map(rel);
const archDirs = new Set(['i386', 'x32', 'arm', 'aarch64', 'mips', 'mips64', 'mipsn32', 'microblaze', 'or1k', 'powerpc',
  'powerpc64', 'riscv32', 'riscv64', 's390x', 'sh', 'loongarch64', 'm68k', 'x86_64']);
const inArch = (f: string) => f.split('/').some(p => archDirs.has(p));
// the default build's malloc is mallocng; oldmalloc is the other choice of ./configure
const notBuilt = (f: string) => f.startsWith('src/malloc/oldmalloc/');
const ownArch = (f: string) => f.split('/').includes(arch);
const overridden = new Set(all.filter(f => ownArch(f) && /\.(s|S|c)$/.test(f))
  .map(f => f.replace(`/${arch}/`, '/').replace(/\.(s|S)$/, '.c')));
const files = [
  ...all.filter(f => /\.(c|h)$/.test(f) && (!inArch(f) || ownArch(f)) && !overridden.has(f) && !notBuilt(f)),
  ...all.filter(f => ownArch(f) && /\.c$/.test(f)),
  ...walk(path.join(musl, 'arch', arch)).map(rel).filter(f => /\.h$/.test(f) && !f.includes('/bits/')),
  ...walk(path.join(musl, 'include')).map(rel).filter(f => /\.h$/.test(f)),
].filter((f, i, a) => a.indexOf(f) === i).sort();

const notCall = /^(if|while|for|switch|return|sizeof|do|defined|__typeof__|typeof|_Alignof|__attribute__|__asm__|asm|__volatile__)$/;
const idents = (s: string) => [...new Set([...s.matchAll(/\b[A-Za-z_]\w*\b/g)].map(m => m[0]))];
const callsOf = (s: string) => {
  const c = new Set([...s.matchAll(/\b([A-Za-z_]\w*)\s*\)?\s*\(/g)].map(m => m[1]).filter(n => !notCall.test(n)));
  for (const m of s.matchAll(/\b__SYSCALL_DISP\s*\(\s*(\w+)\s*,/g)) for (let i = 0; i <= 7; i++) c.add(m[1] + i);
  return [...c];
};
const sysOf = (s: string) => idents(s).filter(n => /^SYS_\w+$/.test(n));
const plain = (t: string) => t
  .replace(/\\\r?\n/g, ' \u0001')
  .replace(/\b(__)?socketcall(_cp)?(\s*\(\s*)(\w+)\s*,/g, (_, a = '', b = '', p: string, nm: string) =>
    `${a}socketcall${b}${p}${/^SYS_/.test(nm) ? nm : 'SYS_' + nm},`)
  .replace(/^[ \t]*#[ \t]*define[ \t]+(\w+)(\(([^)]*)\))?([^\n]*)/gm, (_, name: string, _p, params: string | undefined, body: string) => {
    const nl = ' \u0001'.repeat(body.split('\u0001').length - 1);
    if (params === undefined) return nl;
    const ps = params.split(',').map(p => p.trim()).filter(Boolean)
      .map((p, i) => p === '...' || p.endsWith('...') ? '...' : `long p${i}`);
    const said = [...callsOf(body).map(c => `${c}();`), ...sysOf(body).map(s => `${s};`)];
    return `static void ${name}(${ps.join(', ') || 'void'}) { ${said.join(' ')} }` + nl;
  })
  .replace(/^[ \t]*(weak_alias|strong_alias)\s*\(\s*(\w+)\s*,\s*(\w+)\s*\)\s*;/gm, (_, _k, a: string, b: string) =>
    `void ${b}() { ${a}(); }`)
  .replace(/__attribute__\s*\(\((?:[^()]|\([^()]*\))*\)\)/g, '')
  .replace(/^([ \t]*(?:extern[ \t]+|static[ \t]+)?)(hidden|weak)[ \t]+/gm, '$1')
  .replace(/\b(_Noreturn|__restrict|restrict|__inline|weak hidden)\b/g, '')
  .replace(/\u0001/g, '\n');

// units of a few files, a directory at a time, about 300 KB of source each
const tmp = fs.mkdtempSync('/tmp/musl-');
const text = new Map(files.map(f => [f, fs.readFileSync(path.join(musl, f), 'latin1')]));
const units: { dir: string; files: Map<string, string> }[] = [];
for (const f of files) {
  const d = path.dirname(f);
  let u = units[units.length - 1];
  const size = u ? [...u.files.keys()].reduce((n, g) => n + text.get(g)!.length, 0) : 0;
  if (!u || u.dir !== d || size > 300_000) units.push(u = { dir: d, files: new Map() });
  u.files.set(f, path.basename(f));
}
units.forEach((u, i) => {
  const d = path.join(tmp, 'u', String(i));
  fs.mkdirSync(d, { recursive: true });
  for (const [f, as] of u.files) fs.writeFileSync(path.join(d, as), plain(text.get(f)!), 'latin1');
});

// what each file includes by quotes or brackets, found where musl's build looks (the file's own directory, then the -I
// paths of its Makefile): a call is first of a function or macro the file sees through them
const incDirs = [`arch/${arch}`, 'arch/generic', 'src/include', 'src/internal', 'include'];
const known = new Set(files);
const includes: string[] = [];
for (const f of files)
  for (const m of text.get(f)!.matchAll(/^[ \t]*#[ \t]*include[ \t]*[<"]([^>"]+)[>"]/gm)) {
    const at = [path.dirname(f), ...incDirs].map(d => path.normalize(path.join(d, m[1]))).find(h => known.has(h));
    if (at) includes.push(`c_include("${f}","${at}").`);
  }

// a function x86_64 writes in assembly is a body too: its global symbols, and what it calls or jumps to by name; one that
// makes a system call itself (`syscall`: clone, vfork, the cancellable call) names it by a number, so it is left unsaid
const asm: string[] = [];
for (const f of all.filter(f => ownArch(f) && /\.(s|S)$/.test(f))) {
  const t = fs.readFileSync(path.join(musl, f), 'latin1').replace(/\/\*[\s\S]*?\*\//g, '').replace(/#.*$/gm, '');
  if (/^\s*syscall\b/m.test(t)) continue;
  for (const m of t.matchAll(/^\s*\.globa?l\s+(\w+)/gm)) {
    asm.push(`c_def("${f}",1,"${m[1]}",global,0,9).`);
    for (const c of t.matchAll(/^\s*(?:\w+:)?\s*(?:call|jmp)\s+([A-Za-z_]\w*)(@PLT)?\s*$/gm)) asm.push(`c_call("${f}",1,"${c[1]}").`);
  }
}

const rels = ['src_def(F, L, N, S, Lo, Hi)', 'src_call(F, L, N)', 'src_names(F, L, N)', 'src_sets(F, L, N)',
  'src_fnarg(F, L, N)', 'src_decl(N, Lo, Hi)'];
const rows: string[] = [];
let broken = 0;
const one = async (i: number) => {
  const u = units[i];
  const d = path.join(tmp, 'u', String(i));
  const tree = path.join(tmp, `tree${i}.rofl`);
  const [, told] = await run(tsTree, [d, '--out', tree]);
  broken += Number(/(\d+) with a part/.exec(told)?.[1] ?? 0);
  const back = new Map([...u.files].map(([f, as]) => [as, f]));
  const pub = u.dir.startsWith('include');
  const [json] = await run(rofl, ['load', '--json', ...rels.flatMap(r => ['--ask', r]), path.join(root, 'boot.rofl'),
    path.join(here, 'musl.rofl'), tree]);
  for (const line of json.split('\n')) {
    if (!line.trim()) continue;
    for (const k of JSON.parse(line).keys as string[]) {
      if (/^src_decl/.test(k) && !pub) continue;
      rows.push(k.replace(/^src_(\w+)\[main\]\("([^"]+)"/, (_, r: string, as: string) =>
        r === 'decl' ? `c_decl("${as}"` : `c_${r}("${back.get(as) ?? as}"`) + '.');
    }
  }
};
let next = 0;
await Promise.all(Array.from({ length: Math.max(1, os.cpus().length - 1) }, async () => {
  while (next < units.length) await one(next++);
}));
if (!process.env.KEEP) fs.rmSync(tmp, { recursive: true }); else console.error(tmp);

const head = `-- musl-surface.rofl — GENERATED by domains/cs/software/code/c/scanner/musl.ts from musl ${version}'s sources as it
-- builds for ${arch} (src/, arch/${arch}, include/). Do not edit by hand: run the generator again over a newer release.
-- What each relation says is in scanner/musl.rofl (src_X there is c_X here).
${rels.map(r => `edb(c_${r.slice(4, r.indexOf('('))}).`).join(' ')} edb(c_include).
`;
const uniq = [...new Set([...rows, ...includes, ...asm])].sort();
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, head + uniq.join('\n') + '\n');
console.error(`musl.ts: ${files.length} files in ${units.length} units (${broken} with a part the grammar could not read), ${uniq.length} rows -> ${out}`);
