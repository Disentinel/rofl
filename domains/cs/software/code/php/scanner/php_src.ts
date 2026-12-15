// php_src.ts — PHP'S RUNTIME LIBRARY, TAKEN FROM ITS OWN SOURCES.
//
//   node --experimental-strip-types domains/cs/software/code/php/scanner/php_src.ts PHP_SRC [--out F]
//
// PHP_SRC is a checkout of php-src at a release tag (php-8.6.0). Two readings, both by ts_tree (@graph's scanner) and
// asked through php_src.rofl: the stubs (*.stub.php, PHP itself: every function, class and method the runtime gives a
// program, and what each is implemented by) and the C beneath them (Zend, main, ext: every function and the calls its
// body makes). The C is written for a preprocessor tree-sitter does not run, so a few forms are first said plainly, line
// for line: PHP_FUNCTION(f) is the function zif_f, PHP_METHOD(C, m) is zim_C_m, a parameter-parsing block is blank, a
// function-like macro is a function whose body calls what the macro's text calls, a docblock's @alias is an attribute.
// Writes facts/php-surface.rofl (or F).
import { execFile } from 'node:child_process';
import * as os from 'node:os';
import * as fs from 'node:fs';
import * as path from 'node:path';

const here = path.dirname(new URL(import.meta.url).pathname);
const root = path.resolve(here, '../../../../../..');
const args = process.argv.slice(2);
const outAt = args.indexOf('--out');
const out = outAt >= 0 ? args.splice(outAt, 2)[1] : path.join(here, '../facts/php-surface.rofl');
const src = args[0];
if (!src) throw new Error('usage: php_src.ts PHP_SRC [--out F]');

// the parts of php-src that are the library a program calls; not the optimizer, the JIT, Windows, the tests
const dirs = ['Zend', 'main', 'ext'];
const skip = /\/(tests?|Optimizer|opcache|sljit|win32|fuzzer)(\/|$)/;
// tables of data and the generated (the stubs say what the arginfo says; the VM's handlers are the engine, not its library)
const data = /^(data_file\.c|timezonedb\.h|html_tables\.h|unicode_table_\w+\.h|\w+_arginfo\.h|zend_vm_(execute|def|opcodes)\.h|pcre2_(ucd|jit_\w+)\.c|\w*_tables?\.h)$/;
const exts = ['standard', 'date', 'pcre', 'json', 'spl', 'random', 'hash', 'ctype', 'mbstring', 'filter', 'curl', 'session',
  'pdo', 'fileinfo', 'iconv', 'sockets', 'openssl', 'zlib', 'posix', 'pcntl', 'uri', 'dom', 'simplexml', 'xml', 'libxml',
  'reflection', 'intl', 'bcmath', 'sodium'];

const tsTree = path.join(root, 'domains/cs/software/code/graph/scanner/ts_tree/target/release/ts_tree');
const rofl = path.join(root, 'rust/target', process.env.ROFL_PROFILE || 'release', 'rofl');
for (const b of [tsTree, rofl]) if (!fs.existsSync(b)) throw new Error(`${b} is not built`);
const run = (bin: string, a: string[]) => new Promise<string>((ok, no) =>
  execFile(bin, a, { encoding: 'utf8', maxBuffer: 1 << 30 }, (e, out) => e ? no(e) : ok(out)));
const version = /PHP_VERSION "([^"]+)"/.exec(fs.readFileSync(path.join(src, 'main/php_version.h'), 'utf8'))?.[1] ?? '?';

const blank = (s: string) => s.replace(/[^\n]/g, '');
// C, said plainly, every line where it was; a macro a .c defines is its own (static), one of a header is everyone's
const plainC = (t: string, own: boolean) => t
  .replace(/\\\r?\n/g, ' \u0001')
  .replace(/^[ \t]*#[ \t]*define[ \t]+(\w+)\(([^)]*)\)([^\n]*)/gm, (_, name: string, _p: string, body: string) => {
    const calls = [...new Set([...body.matchAll(/\b([A-Za-z_]\w*)\s*\(/g)].map(m => m[1]))]
      .filter(c => !/^(if|while|for|switch|return|sizeof|do|defined|__typeof__|typeof)$/.test(c));
    const nl = body.split('\u0001').length - 1;
    return `${own ? 'static ' : ''}void ${name}(void) { ${calls.map(c => `${c}();`).join(' ')} }` + ' \u0001'.repeat(nl);
  })
  .replace(/\u0001/g, '\n')
  .replace(/\b(?:PHP|ZEND)_FUNCTION\((\w+)\)/g, 'void zif_$1(zend_execute_data *execute_data, zval *return_value)')
  .replace(/\b(?:PHP|ZEND)_METHOD\((\w+),\s*(\w+)\)/g, 'void zim_$1_$2(zend_execute_data *execute_data, zval *return_value)')
  .replace(/ZEND_PARSE_PARAMETERS_START[\s\S]*?ZEND_PARSE_PARAMETERS_END\(\)\s*;?/g, block => {
    // the parameters in order; one a program may leave out or pass null, with the flag that says so, is zpp_arg(I, flag), a
    // boolean one, false unless given, zpp_bool(I, name)
    const said = [...block.matchAll(/Z_PARAM_(\w+)\(([^)]*)\)/g)].map((m, i) => {
      const a = m[2].split(',').map(x => x.trim());
      if (/_OR_NULL$/.test(m[1]) && a.length === 2 && /null/.test(a[1])) return `zpp_arg(${i}, ${a[1]});`;
      return m[1] === 'BOOL' && a.length === 1 ? `zpp_bool(${i}, ${a[0]});` : '';
    });
    return said.filter(Boolean).join(' ') + blank(block);
  })
  .replace(/\b(PHPAPI|ZEND_API|ZEND_TLS|\w+_API|ZEND_COLD|ZEND_HOT|ZEND_FASTCALL|ZEND_NORETURN|zend_always_inline|ZEND_INDIRECT_RETURN)\b/g, '')
  .replace(/\bZEND_ATTRIBUTE_\w+(\([^)]*\))?/g, '');
// a stub's docblock, its tags kept as an attribute the grammar reads: `/** @alias date_format */` is #[Doc("alias date_format")]
// (only before a function or a method: one before anything else would leave the grammar an attribute on nothing); a
// function named by a keyword (`function clone(..)`, `function exit(..)`) is written NAME_kw_ for the grammar to read it
const plainStub = (t: string) => t
  .replace(/\bfunction (clone|exit|die|print|echo|list|array|isset|unset|empty|eval)\s*\(/g, 'function $1_kw_(')
  .replace(/\/\*(?:(?!\*\/)[\s\S])*\*\/(?!\s*(?:#\[|(?:public|protected|private|static|final|abstract)\s|function\s))/g, blank)
  .replace(/\/\*\*((?:(?!\*\/)[\s\S])*)\*\//g, (whole, body: string) => {
    const tags = [...body.matchAll(/@([\w-]+)[ \t]*([\w\\:]*)/g)].map(m => `"${m[1]} ${m[2].replace(/\\/g, '\\\\')}"`.replace(/ "$/, '"'));
    return (tags.length ? `#[Doc(${tags.join(', ')})]` : '') + blank(whole);
  });

const tmp = fs.mkdtempSync('/tmp/php-src-');
const units: string[] = [];
const walk = (d: string, rel: string) => {
  if (skip.test('/' + rel)) return;
  const es = fs.readdirSync(d, { withFileTypes: true });
  const files = es.filter(e => e.isFile() && /\.(c|h)$|\.stub\.php$/.test(e.name) && !data.test(e.name));
  if (files.length) {
    const u = path.join(tmp, 'u', rel.replace(/\//g, '__'));
    fs.mkdirSync(u, { recursive: true });
    for (const f of files) {
      const t = fs.readFileSync(path.join(d, f.name), 'latin1');
      fs.writeFileSync(path.join(u, f.name), f.name.endsWith('.php') ? plainStub(t) : plainC(t, f.name.endsWith('.c')), 'latin1');
    }
    units.push(u);
  }
  for (const e of es) if (e.isDirectory()) walk(path.join(d, e.name), rel + '/' + e.name);
};
for (const d of dirs) {
  if (d === 'ext') for (const x of exts) { if (fs.existsSync(path.join(src, 'ext', x))) walk(path.join(src, 'ext', x), 'ext/' + x); }
  else walk(path.join(src, d), d);
}

const rel = ['src_cfn(U, F, V, L)', 'src_ccall(U, F, G)', 'src_cnull(U, F, G, N)', 'src_cgiven(U, F, G, N)', 'src_cflag(U, F, G, N)', 'src_cfalse(U, F, G, N)', 'src_fn(U, N, L)', 'src_class(U, C, K)',
  'src_cname(C, Q)', 'src_base(C, B)', 'src_method(C, M, S, L)', 'src_doc(C, M, T, V)', 'src_param(C, M, I, P, O)',
  'src_returns(C, M, T)', 'src_scalar(C, M)'];
const rows: string[] = [];
const one = async (u: string, i: number) => {
  const tree = path.join(tmp, `tree${i}.rofl`);
  await run(tsTree, [u, '--out', tree]);
  const unit = path.relative(path.join(tmp, 'u'), u).replace(/__/g, '/');
  const json = await run(rofl, ['load', '--json', ...rel.flatMap(r => ['--ask', r]), path.join(root, 'boot.rofl'),
    path.join(here, 'php_src.rofl'), tree]);
  for (const line of json.split('\n')) {
    if (!line.trim()) continue;
    for (const k of JSON.parse(line).keys as string[])
      rows.push(k.replace(/^src_(cfn|ccall|cnull|cgiven|cflag|cfalse|fn|class)\[main\]\("/, `php_$1("${unit}/`).replace(/^src_(\w+)\[main\]\(/, 'php_$1(') + '.');
  }
};
// the directories over the cores, the largest first
const sized = units.map(u => [u, fs.readdirSync(u).reduce((n, f) => n + fs.statSync(path.join(u, f)).size, 0)] as const)
  .sort((a, b) => b[1] - a[1]).map(([u]) => u);
let next = 0;
await Promise.all(Array.from({ length: Math.max(1, os.cpus().length - 1) }, async (_, w) => {
  while (next < sized.length) await one(sized[next++], w);
}));
fs.rmSync(tmp, { recursive: true });

const head = `-- php-surface.rofl — GENERATED by domains/cs/software/code/php/scanner/php_src.ts from php-src ${version}
-- (Zend, main and the bundled extensions ${exts.join(', ')}). Do not edit by hand: run the generator again over a newer
-- release. What each relation says is in scanner/php_src.rofl (src_X there is php_X here).
edb(php_cfn). edb(php_ccall). edb(php_cnull). edb(php_cgiven). edb(php_cflag). edb(php_cfalse). edb(php_fn). edb(php_class). edb(php_cname). edb(php_base). edb(php_method).
edb(php_doc). edb(php_param). edb(php_returns). edb(php_scalar).
`;
const uniq = [...new Set(rows)].sort();
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, head + uniq.join('\n') + '\n');
console.error(`php_src.ts: ${units.length} directories, ${uniq.length} rows -> ${out}`);
