// typeshed.ts — PYTHON'S STANDARD LIBRARY SURFACE, TAKEN FROM TYPESHED'S STUBS.
//
//   node --experimental-strip-types domains/cs/software/code/python/scanner/typeshed.ts TYPESHED [--out F]
//
// TYPESHED is a checkout of github.com/python/typeshed. Its stdlib/*.pyi are read by ts_tree (@graph's scanner, the
// same tree-sitter grammar the model reads Python with) and asked through stubs.rofl; stdlib/VERSIONS says which
// modules the runtime of py_runtime_minor has. Writes facts/stdlib-surface.rofl (or F). Names with a leading `_` are
// the stubs' own and are left out, but a function with one (os._exit).
import { execFileSync } from 'node:child_process';
import * as fs from 'node:fs';
import * as path from 'node:path';

const here = path.dirname(new URL(import.meta.url).pathname);
const root = path.resolve(here, '../../../../../..');
const args = process.argv.slice(2);
const outAt = args.indexOf('--out');
const out = outAt >= 0 ? args.splice(outAt, 2)[1] : path.join(here, '../facts/stdlib-surface.rofl');
const typeshed = args[0];
if (!typeshed) throw new Error('usage: typeshed.ts TYPESHED [--out F]');
const minor = 14;

const tsTree = path.join(root, 'domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree');
const rofl = path.join(root, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');
for (const b of [tsTree, rofl]) if (!fs.existsSync(b)) throw new Error(`${b} is not built`);

const commit = execFileSync('git', ['-C', typeshed, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
const tmp = fs.mkdtempSync('/tmp/typeshed-');
const tree = path.join(tmp, 'stubs.rofl');
fs.writeFileSync(tree, execFileSync(tsTree, [path.join(typeshed, 'stdlib')], { maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] }));

const ask = (q: string): string[][] => {
  const json = execFileSync(rofl, ['ask', '--json', q, path.join(root, 'boot.rofl'), path.join(here, 'stubs.rofl'), tree],
    { encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'ignore'] });
  // a key is `rel[book]("a", atom, ...)`: each argument a quoted string or an atom
  return (JSON.parse(json).keys as string[]).map(k =>
    [...k.slice(k.indexOf('(') + 1, -1).matchAll(/"(?:[^"\\]|\\.)*"|[^,\s]+/g)].map(m => m[0].startsWith('"') ? JSON.parse(m[0]) : m[0]));
};

// VERSIONS: `mod: 3.0-` or `mod: 3.0-3.11`; a submodule not listed lives as its parent does
const ranges = new Map<string, [number, number]>();
for (const line of fs.readFileSync(path.join(typeshed, 'stdlib/VERSIONS'), 'utf8').split('\n')) {
  const m = /^([\w.]+):\s*3\.(\d+)-(?:3\.(\d+))?/.exec(line.replace(/#.*/, '').trim());
  if (m) ranges.set(m[1].replace(/\./g, '/'), [+m[2], m[3] ? +m[3] : 99]);
}
const present = (spec: string): boolean => {
  for (let s = spec; s; s = s.includes('/') ? s.slice(0, s.lastIndexOf('/')) : '') {
    const r = ranges.get(s);
    if (r) return r[0] <= minor && minor <= r[1];
  }
  return false;
};
const open = (name: string) => !name.startsWith('_');
const publicSpec = (spec: string) => spec.split('/').every(open) && present(spec);

const q = (s: string) => JSON.stringify(s);
const rows: string[] = [];
// a function with one leading `_` is public all the same where the runtime documents it (os._exit, sys._getframe)
const members = ask('stub_member(S, N, K)').filter(([s, n, k]) => publicSpec(s) && (open(n) || (k === 'function' && !n.startsWith('__'))));
// a class of a private module is kept with its methods, for a public function that returns it (hashlib.sha256 -> _hashlib.HASH)
const privClasses = ask('stub_member(S, N, K)').filter(([s, n, k]) => k === 'class' && present(s) && !publicSpec(s) && open(n));
const specs = [...new Set(members.map(r => r[0]))].sort();
for (const s of specs) rows.push(`py_module(${q(s)}).`);
for (const [s, n, k] of members) rows.push(`py_member(${q(s)}, ${q(n)}, ${k}).`);
for (const [s, n] of privClasses) rows.push(`py_member(${q(s)}, ${q(n)}, class).`);
const classes = new Set([...members, ...privClasses].filter(r => r[2] === 'class').map(r => r[0] + ' ' + r[1]));
for (const [s, c, n] of ask('stub_method(S, C, N)')) if (classes.has(s + ' ' + c) && open(n)) rows.push(`py_method(${q(s)}, ${q(c)}, ${q(n)}).`);
const named = new Set<string>();
for (const [s, f, a, t] of ask('stub_returns(S, F, A, T)')) {
  if (publicSpec(s) && open(f)) { rows.push(`py_returns(${q(s)}, ${q(f)}, ${q(a)}, ${q(t)}).`); named.add(a + ' ' + t); }
}
for (const [s, c, b] of ask('stub_base(S, C, B)')) {
  if (classes.has(s + ' ' + c)) { rows.push(`py_base(${q(s)}, ${q(c)}, ${q(b)}).`); named.add(s + ' ' + b); }
}
// an import is kept where a type it names is one a function returns or a class extends
for (const [s, n, f, o] of ask('stub_import(S, N, F, O)')) {
  if (named.has(s + ' ' + n) && present(s)) rows.push(`py_import(${q(s)}, ${q(n)}, ${q(f)}, ${q(o)}).`);
}
// an async def, and a function handed a function to call: at the top of a public module, or of a class kept above
const kept = (s: string, o: string, f: string) => o === '' ? publicSpec(s) && open(f) : classes.has(s + ' ' + o) && (open(f) || f === '__init__');
for (const [s, o, f] of ask('stub_async(S, O, F)')) if (kept(s, o, f)) rows.push(`py_async(${q(s)}, ${q(o)}, ${q(f)}).`);
for (const [s, n, a, c] of ask('stub_alias(S, N, A, C)')) if (publicSpec(s) && open(n) && present(a)) rows.push(`py_alias(${q(s)}, ${q(n)}, ${q(a)}, ${q(c)}).`);
for (const [s, o, f, n, p] of ask('stub_takes_fn(S, O, F, N, P)')) {
  if (kept(s, o, f)) rows.push(`py_takes_fn(${q(s)}, ${q(o)}, ${q(f)}, ${q(n)}, ${p}).`);
}
fs.rmSync(tmp, { recursive: true });

const head = `-- stdlib-surface.rofl — GENERATED by domains/cs/software/code/python/scanner/typeshed.ts from typeshed ${commit}
-- (stdlib/, read for Python 3.${minor}). Do not edit by hand: run the generator again over a newer typeshed.
--   py_module(Spec)                      a public module of the runtime ("os/path" for os.path)
--   py_member(Spec, Name, Kind)          what it declares at its top: function | class | value
--   py_method(Spec, Cls, Name)           a member of a class of it
--   py_returns(Spec, Fn, Type)           the type a function of it returns, by the name the stub writes
--   py_base(Spec, Cls, Base)             a class a class of it extends, by name
--   py_import(Spec, Name, From, Orig)    a name it takes from another module, where a type above names it
--   py_async(Spec, Owner, Fn)            an \`async def\` (Owner its class, "" at the top): a call makes a coroutine
--   py_alias(Spec, Name, At, Cls)        the value Name is the class Cls of the module At (\`threading.Lock\`)
--   py_takes_fn(Spec, Owner, Fn, Param, Pos)  Fn is handed a function to call as Param, the Pos-th positional one
--                                        (self not counted; -1 by keyword alone)
edb(py_module). edb(py_member). edb(py_method). edb(py_returns). edb(py_base). edb(py_import). edb(py_async). edb(py_alias). edb(py_takes_fn).
`;
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, head + [...new Set(rows)].join('\n') + '\n');
console.error(`typeshed.ts: ${specs.length} modules, ${rows.length} rows -> ${out}`);
