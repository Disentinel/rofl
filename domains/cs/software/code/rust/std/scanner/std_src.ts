// std_src.ts — RUST'S STANDARD LIBRARY SURFACE, TAKEN FROM ITS OWN SOURCE.
//
//   node --experimental-strip-types domains/cs/software/code/rust/std/scanner/std_src.ts TOOLCHAIN [--out F]
//
// TOOLCHAIN is a rustup toolchain with the rust-src component (`rustup toolchain install 1.100 --profile minimal
// --component rust-src`). Its library/{std,core,alloc}/src are read by rs_tree (@rust's scanner) and asked through
// std.rofl; writes facts/std-surface.rofl (or F). The platform layer (`sys`, `sys_common`), tests and benches are left
// out: no program names them.
import { execFileSync } from 'node:child_process';
import * as fs from 'node:fs';
import * as path from 'node:path';

const here = path.dirname(new URL(import.meta.url).pathname);
const root = path.resolve(here, '../../../../../../..');
const args = process.argv.slice(2);
const outAt = args.indexOf('--out');
const out = outAt >= 0 ? args.splice(outAt, 2)[1] : path.join(here, '../facts/std-surface.rofl');
const toolchain = args[0];
if (!toolchain) throw new Error('usage: std_src.ts TOOLCHAIN [--out F]');

const rsTree = path.join(root, 'domains/cs/software/code/rust/scanner/rs_tree/target/release/rs_tree');
const rofl = path.join(root, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');
for (const b of [rsTree, rofl]) if (!fs.existsSync(b)) throw new Error(`${b} is not built`);

const sysroot = execFileSync('rustc', [`+${toolchain}`, '--print', 'sysroot'], { encoding: 'utf8' }).trim();
const version = execFileSync('rustc', [`+${toolchain}`, '--version'], { encoding: 'utf8' }).trim();
const lib = path.join(sysroot, 'lib/rustlib/src/rust/library');
const tmp = fs.mkdtempSync('/tmp/std-src-');
const src = path.join(tmp, 'src');
for (const c of ['std', 'core', 'alloc']) fs.cpSync(path.join(lib, c, 'src'), path.join(src, c), { recursive: true });
const prune = (d: string) => {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const p = path.join(d, e.name);
    if (e.isDirectory()) { if (['tests', 'benches'].includes(e.name)) fs.rmSync(p, { recursive: true }); else prune(p); }
  }
};
prune(src);
// syntax newer than the grammar is written so that a file reads whole: const traits as plain impls and bounds, and a
// macro 2.0 (`pub macro assert_matches { .. }`, `pub macro cfg_select($t:tt) { .. }`) as an empty macro_rules! of its
// name, its body cut at the brace that closes it
const macros2 = (t: string): string => {
  const re = /^([ \t]*)(?:pub(?:\([^)]*\))? )?macro ([a-z_][a-z0-9_]*)\b/gm;
  let out = '', at = 0, m: RegExpExecArray | null;
  while ((m = re.exec(t))) {
    let i = re.lastIndex, paren = 0, depth = 0;
    while (i < t.length && !(t[i] === '{' && paren === 0)) { if (t[i] === '(') paren++; if (t[i] === ')') paren--; i++; }
    for (; i < t.length; i++) { if (t[i] === '{') depth++; if (t[i] === '}' && --depth === 0) break; }
    out += t.slice(at, m.index) + `${m[1]}macro_rules! ${m[2]} { () => {} }`;
    at = i + 1; re.lastIndex = at;
  }
  return out + t.slice(at);
};
const plain = (d: string) => {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const p = path.join(d, e.name);
    if (e.isDirectory()) plain(p);
    else if (p.endsWith('.rs')) {
      const t = fs.readFileSync(p, 'utf8');
      const u = macros2(t.replace(/\bconst impl\b/g, 'impl').replace(/\bimpl const\b/g, 'impl').replace(/\bconst trait\b/g, 'trait')
        .replace(/\[const\] /g, '').replace(/~const /g, ''));
      if (u !== t) fs.writeFileSync(p, u);
    }
  }
};
plain(src);
const tree = path.join(tmp, 'tree.rofl');
fs.writeFileSync(tree, execFileSync(rsTree, [src, ''], { maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'ignore'] }));
const broken = fs.readFileSync(tree, 'utf8').match(/^node\[ast_rs\]\("[^"]*_root", error, "[^"]*"\)/gm) ?? [];
console.error(`std_src.ts: ${broken.length} files the grammar reads only in part`);

const ask = (q: string): string[][] => {
  const json = execFileSync(rofl, ['ask', '--json', q, path.join(root, 'boot.rofl'), path.join(here, 'std.rofl'), tree],
    { encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'ignore'], env: { ...process.env, XDG_CACHE_HOME: tmp } });
  return (JSON.parse(json).keys as string[]).map(k =>
    [...k.slice(k.indexOf('(') + 1, -1).matchAll(/"(?:[^"\\]|\\.)*"|[^,\s]+/g)].map(m => m[0].startsWith('"') ? JSON.parse(m[0]) : m[0]));
};
const named = (m: string) => !m.split('::').some(s => s === 'sys' || s === 'sys_common');
const q = (s: string) => JSON.stringify(s);
const rows: string[] = [];
for (const rel of ['std_fn', 'std_type', 'std_macro', 'std_macro_fn']) for (const [m, n] of ask(`${rel}(M, N)`)) if (named(m)) rows.push(`${rel}(${q(m)}, ${q(n)}).`);
for (const [m, t, n] of ask('std_method(M, T, N)')) if (named(m)) rows.push(`std_method(${q(m)}, ${q(t)}, ${q(n)}).`);
for (const [m, t, n] of ask('std_impl(M, T, N)')) if (named(m)) rows.push(`std_impl(${q(m)}, ${q(t)}, ${q(n)}).`);
for (const [m, t, n] of ask('std_trait_fn(M, T, N)')) if (named(m)) rows.push(`std_trait_fn(${q(m)}, ${q(t)}, ${q(n)}).`);
for (const [m, o, n, t] of ask('std_ret(M, O, N, T)')) if (named(m)) rows.push(`std_ret(${q(m)}, ${q(o)}, ${q(n)}, ${q(t)}).`);
fs.rmSync(tmp, { recursive: true });

const head = `-- std-surface.rofl — GENERATED by domains/cs/software/code/rust/std/scanner/std_src.ts from the source of
-- ${version} (rust-src: library/std, core, alloc). Do not edit by hand: run the generator again over a newer toolchain.
-- The relations are std.rofl's: std_fn, std_type, std_macro, std_macro_fn, std_method, std_impl, std_trait_fn, std_ret.
edb(std_fn). edb(std_type). edb(std_macro). edb(std_macro_fn). edb(std_method). edb(std_impl). edb(std_trait_fn). edb(std_ret).
`;
fs.mkdirSync(path.dirname(out), { recursive: true });
const uniq = [...new Set(rows)].sort();
fs.writeFileSync(out, head + uniq.join('\n') + '\n');
console.error(`std_src.ts: ${uniq.length} rows -> ${out}`);
