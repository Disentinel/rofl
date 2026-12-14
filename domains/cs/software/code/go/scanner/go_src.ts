// go_src.ts — GO'S STANDARD LIBRARY, TAKEN FROM ITS OWN SOURCES.
//
//   node --experimental-strip-types domains/cs/software/code/go/scanner/go_src.ts GOROOT [--out F]
//
// GOROOT is a Go release's tree (the source tarball of go.dev/dl, go1.27.5.src.tar.gz, unpacked). Every package of src/
// but the commands, the runtime and the tests is read: the files a linux/amd64 build without cgo compiles, as their
// names (_linux, _amd64, _test) and their //go:build lines say, a package at a time by ts_tree (@graph's scanner, the
// grammar the model reads Go with), and asked through go_src.rofl. Writes facts/go-surface.rofl (or F).
import { execFile } from 'node:child_process';
import * as fs from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';

const here = path.dirname(new URL(import.meta.url).pathname);
const root = path.resolve(here, '../../../../../..');
const args = process.argv.slice(2);
const outAt = args.indexOf('--out');
const out = outAt >= 0 ? args.splice(outAt, 2)[1] : path.join(here, '../facts/go-surface.rofl');
const goroot = args[0];
if (!goroot) throw new Error('usage: go_src.ts GOROOT [--out F]');
const tsTree = path.join(root, 'domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree');
const rofl = path.join(root, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');
for (const b of [tsTree, rofl]) if (!fs.existsSync(b)) throw new Error(`${b} is not built`);
const version = fs.readFileSync(path.join(goroot, 'VERSION'), 'utf8').split('\n')[0];
const minor = Number(/^go1\.(\d+)/.exec(version)?.[1] ?? 0);

// THE BUILD: linux on amd64, the gc compiler, no cgo, no experiment past the defaults the files name
const goos = 'aix android darwin dragonfly freebsd hurd illumos ios js linux nacl netbsd openbsd plan9 solaris wasip1 windows zos'.split(' ');
const goarch = '386 amd64 amd64p32 arm armbe arm64 arm64be loong64 mips mipsle mips64 mips64le mips64p32 mips64p32le ppc ppc64 ppc64le riscv riscv64 s390 s390x sparc sparc64 wasm'.split(' ');
const tags = new Set(['linux', 'amd64', 'unix', 'gc', ...Array.from({ length: minor }, (_, i) => `go1.${i + 1}`)]);
const byName = (f: string) => {
  const parts = f.replace(/\.go$/, '').split('_');
  if (parts.at(-1) === 'test') return false;
  const [a, b] = [parts.at(-2), parts.at(-1)];
  if (parts.length > 2 && a && goos.includes(a) && b && goarch.includes(b)) return a === 'linux' && b === 'amd64';
  if (parts.length > 1 && b && goos.includes(b)) return b === 'linux';
  if (parts.length > 1 && b && goarch.includes(b)) return b === 'amd64';
  return true;
};
// a //go:build expression: tags, !, &&, || and parentheses
const holds = (expr: string): boolean => {
  const toks = expr.match(/[A-Za-z0-9_.]+|&&|\|\||!|\(|\)/g) ?? [];
  let i = 0;
  const or = (): boolean => { let v = and(); while (toks[i] === '||') { i++; v = and() || v; } return v; };
  const and = (): boolean => { let v = not(); while (toks[i] === '&&') { i++; v = not() && v; } return v; };
  const not = (): boolean => {
    const t = toks[i++];
    if (t === '!') return !not();
    if (t === '(') { const v = or(); i++; return v; }
    return tags.has(t);
  };
  return or();
};
const byBuild = (file: string) => {
  for (const line of fs.readFileSync(file, 'utf8').split('\n')) {
    if (line.startsWith('package ')) return true;
    if (line.startsWith('//go:build ')) return holds(line.slice(11));
  }
  return true;
};

// the packages: every directory of src/ with Go files a build takes, but cmd, the runtime, testdata and the vendored
// copies' own tests; vendor/golang.org/x/net is imported as golang.org/x/net
const src = path.join(goroot, 'src');
const skip = (rel: string) => rel === 'cmd' || rel === 'runtime' || rel.startsWith('runtime/') || rel === 'internal/runtime'
  || rel.startsWith('internal/runtime/') || rel === 'builtin' || rel === 'unsafe' || path.basename(rel) === 'testdata'
  || rel === 'internal/goexperiment' || rel === 'internal/testenv';
const pkgs: { dir: string, imp: string, files: string[] }[] = [];
const walk = (d: string) => {
  const rel = path.relative(src, d);
  if (rel && skip(rel)) return;
  const es = fs.readdirSync(d, { withFileTypes: true });
  const files = es.filter(e => e.isFile() && e.name.endsWith('.go') && byName(e.name) && byBuild(path.join(d, e.name))).map(e => e.name);
  if (rel && files.length) pkgs.push({ dir: d, imp: rel.replace(/^vendor\//, ''), files });
  for (const e of es) if (e.isDirectory()) walk(path.join(d, e.name));
};
walk(src);

const run = (bin: string, a: string[]) => new Promise<string>((ok, no) =>
  execFile(bin, a, { encoding: 'utf8', maxBuffer: 1 << 30 }, (e, o) => e ? no(e) : ok(o)));
const rel = ['src_func(P, R, F, N, V, B)', 'src_result(P, R, F, I, TP, TT)', 'src_struct(P, T)', 'src_iface(P, T)',
  'src_field(P, T, N, TP, TT)', 'src_embed(P, T, TP, TT)', 'src_gvar(P, V, TP, TT)', 'src_gvar_call(P, V, CP, CF)',
  'src_call(P, R, F, CP, CF, K)', 'src_lcall(P, R, F, V, M, K)', 'src_fcall(P, R, F, TP, TT, G, M, K)',
  'src_vtype(P, R, F, V, TP, TT)', 'src_vcalled(P, R, F, V, CP, CF)', 'src_vfield(P, R, F, V, Y, G)',
  'src_vmcalled(P, R, F, V, Y, M)', 'src_fnvar(P, V, CP, CF)', 'src_ref(P, R, F, CP, CF)', 'src_sys(P, R, F, S)'];
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'go-src-'));
const rows: string[] = [];
const one = async (p: typeof pkgs[number], w: number) => {
  const dir = path.join(tmp, `p${w}`);
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir);
  for (const f of p.files) fs.copyFileSync(path.join(p.dir, f), path.join(dir, f));
  const tree = path.join(tmp, `tree${w}.rofl`);
  const pkg = path.join(tmp, `pkg${w}.rofl`);
  fs.writeFileSync(pkg, `src_pkg(${JSON.stringify(p.imp)}).\n`);
  await run(tsTree, [dir, '--out', tree]);
  const json = await run(rofl, ['load', '--json', ...rel.flatMap(r => ['--ask', r]), path.join(root, 'boot.rofl'),
    path.join(here, 'go_src.rofl'), pkg, tree]);
  for (const line of json.split('\n')) {
    if (!line.trim()) continue;
    for (const k of JSON.parse(line).keys as string[]) rows.push(k.replace(/^src_(\w+)\[main\]\(/, 'go_$1(') + '.');
  }
};
const sized = pkgs.map(p => [p, p.files.reduce((n, f) => n + fs.statSync(path.join(p.dir, f)).size, 0)] as const)
  .sort((a, b) => b[1] - a[1]).map(([p]) => p);
let next = 0;
await Promise.all(Array.from({ length: Math.max(1, os.cpus().length - 1) }, async (_, w) => {
  while (next < sized.length) await one(sized[next++], w);
}));
fs.rmSync(tmp, { recursive: true });

const head = `-- go-surface.rofl — GENERATED by domains/cs/software/code/go/scanner/go_src.ts from the sources of ${version}
-- (GOROOT/src: ${pkgs.length} packages, ${pkgs.reduce((n, p) => n + p.files.length, 0)} files as linux/amd64 builds them without cgo). Do not edit by hand:
-- run the generator again over a newer release. What each relation says is in scanner/go_src.rofl (src_X there is go_X here).
edb(go_func). edb(go_result). edb(go_struct). edb(go_iface). edb(go_field). edb(go_embed). edb(go_gvar). edb(go_gvar_call).
edb(go_call). edb(go_lcall). edb(go_fcall). edb(go_vtype). edb(go_vcalled). edb(go_vfield). edb(go_vmcalled). edb(go_fnvar).
edb(go_ref). edb(go_sys).
`;
const uniq = [...new Set(rows)].sort();
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, head + uniq.join('\n') + '\n');
console.error(`go_src.ts: ${pkgs.length} packages, ${uniq.length} rows -> ${out}`);
