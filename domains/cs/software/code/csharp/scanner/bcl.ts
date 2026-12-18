// bcl.ts — .NET'S BASE CLASS LIBRARY, TAKEN FROM ITS OWN SOURCES.
//
//   node --experimental-strip-types domains/cs/software/code/csharp/scanner/bcl.ts RUNTIME [--out F]
//
// RUNTIME is a checkout of dotnet/runtime at a .NET 10 tag (`git clone --depth 1 --branch v10.0.9 --filter=blob:none
// --sparse`, then `git sparse-checkout set` the libraries below and the file of Common below them). The sources of each
// library are read by ts_tree (@graph's scanner, the grammar the model reads C# with), one directory at a time, as the runtime builds them for Linux: a file
// written for another platform (`X.Windows.cs`, `X.OSX.cs`) is left out, and so are the hardware intrinsics
// (System.Runtime.Intrinsics: SIMD instructions, nothing outside the process). They are asked through bcl.rofl. Writes
// facts/bcl-surface.rofl (or F), each node of a tree by a short name of its own.
import { execFileSync } from 'node:child_process';
import * as fs from 'node:fs';
import * as path from 'node:path';

const here = path.dirname(new URL(import.meta.url).pathname);
const root = path.resolve(here, '../../../../../..');
const args = process.argv.slice(2);
const outAt = args.indexOf('--out');
const out = outAt >= 0 ? args.splice(outAt, 2)[1] : path.join(here, '../facts/bcl-surface.rofl');
const runtime = args[0];
if (!runtime) throw new Error('usage: bcl.ts RUNTIME [--out F]');
export const libraries = ['System.Private.CoreLib', 'System.Collections', 'System.Linq', 'System.Text.RegularExpressions',
  'System.Console', 'System.Diagnostics.Process', 'System.Net.Http', 'System.Net.Sockets', 'System.Net.NameResolution', 'System.Private.Uri',
  'System.Text.Json'];
const elsewhere = /\.(Windows|Win32|Browser|Wasi|OSX|iOS|MacCatalyst|tvOS|Android|FreeBSD|NetBSD|SunOS|Haiku|Apple|Mono|NativeAot|Wasm|WinHttp|Uap)\./;

const tsTree = path.join(root, 'domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree');
const rofl = path.join(root, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');
for (const b of [tsTree, rofl]) if (!fs.existsSync(b)) throw new Error(`${b} is not built`);
const tag = execFileSync('git', ['-C', runtime, 'describe', '--tags'], { encoding: 'utf8' }).trim();

const dirs: string[] = [];
const walk = (d: string) => {
  const es = fs.readdirSync(d, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name));
  if (es.some(e => e.isFile() && e.name.endsWith('.cs') && !elsewhere.test(e.name))) dirs.push(d);
  // Microsoft/Win32 is a namespace, not a platform: its SafeHandles are built for Linux too (SafeFileHandle.Unix.cs)
  const namespace = (n: string) => n === 'Win32' && path.basename(d) === 'Microsoft';
  for (const e of es) if (e.isDirectory() && (namespace(e.name) || !elsewhere.test(`.${e.name}.`)) && !/^Wasi/.test(e.name) && e.name !== 'Intrinsics') walk(path.join(d, e.name));
};
for (const l of libraries) walk(path.join(runtime, 'src/libraries', l, 'src'));
// and the one file of src/libraries/Common the library builds itself with that says which exception an errno is
export const common = ['Common/src/Interop/Unix/Interop.IOErrors.cs'];

dirs.push('common');

const rel = ['src_type(A, B, C, D)', 'src_member(A, B, C, D, E, F, G, H)', 'src_prop(M)', 'src_param(M, I, T)', 'src_ext(M, T)',
  'src_noreturn(M)', 'src_debug(M)', 'src_returns(M, T)', 'src_base(A, B, C)', 'src_using(A, B, C)', 'src_call(M, X, R, N, K)',
  'src_on(X, Y)', 'src_arg(X, I, T)', 'src_arg_param(X, I, J)', 'src_arg_from(X, I, Y)', 'src_guard(X, J)', 'src_recv_type(X, T)',
  'src_recv_from(X, E)', 'src_arg_sure(X, I)', 'src_nullable(M)', 'src_arg_enum(X, I, T, V)', 'src_holds(M, L)', 'src_eguard(X, J, V)', 'src_field(A, B, C, D)', 'src_recv_field(X, F)', 'src_virt(M)',
  'src_throw(M, X, T)', 'src_throw_call(M, X, R, N)', 'src_tmakes(M, T)', 'src_tried(X)', 'src_tguard(X, J)'];
const tmp = fs.mkdtempSync('/tmp/bcl-');
const rows: string[] = [];
for (const dir of dirs) {
  const one = path.join(tmp, 'one');
  fs.rmSync(one, { recursive: true, force: true });
  fs.mkdirSync(one);
  if (dir === 'common') for (const f of common) fs.copyFileSync(path.join(runtime, 'src/libraries', f), path.join(one, path.basename(f)));
  else for (const f of fs.readdirSync(dir)) if (f.endsWith('.cs') && !elsewhere.test(f)) fs.copyFileSync(path.join(dir, f), path.join(one, f));
  const tree = path.join(tmp, 'tree.rofl');
  execFileSync(tsTree, [one, '--out', tree], { stdio: ['ignore', 'ignore', 'ignore'] });
  const asks = rel.flatMap(r => ['--ask', r]);
  const json = execFileSync(rofl, ['load', '--json', ...asks, path.join(root, 'boot.rofl'), path.join(here, 'bcl.rofl'), tree],
    { encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] });
  for (const line of json.split('\n')) {
    if (!line.trim()) continue;
    for (const k of JSON.parse(line).keys as string[]) rows.push(k.replace(/^src_(\w+)\[main\]\(/, 'bcl_$1(') + '.');
  }
}
fs.rmSync(tmp, { recursive: true });

// a node by a short name: the order the sorted rows first name it in
const uniq = [...new Set(rows)].sort();
const short = new Map<string, string>();
const named = (s: string) => s.replace(/"n[0-9a-f]+_[0-9a-f]+"/g, id => {
  if (!short.has(id)) short.set(id, `"${short.size.toString(36)}"`);
  return short.get(id)!;
});
const body = uniq.map(named);
const head = `-- bcl-surface.rofl — GENERATED by domains/cs/software/code/csharp/scanner/bcl.ts from the sources of dotnet/runtime ${tag}
-- (src/libraries: ${libraries.join(', ')}; ${common.join(', ')}), as built for Linux. Do not edit by hand: run the generator again over a newer
-- tag. What each relation says is in scanner/bcl.rofl (src_X there is bcl_X here); a member, a call, a read is named by a
-- short name of its own.
${rel.map(r => `edb(bcl_${r.slice(4, r.indexOf('('))}).`).join(' ')}
`;
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, head + body.join('\n') + '\n');
console.error(`bcl.ts: ${dirs.length} directories, ${body.length} rows -> ${out}`);
