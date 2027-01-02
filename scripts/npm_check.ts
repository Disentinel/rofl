// npm run test:npm — the npm packages `npm run dist` packed, before any is published, as a user gets them: installed from the tarballs alone
// (`--offline`) into an empty prefix, with an empty HOME and npm cache and no registry to reach, run from a directory outside the tree with nothing
// of a checkout, of cargo or of Rust on PATH. It asks `rofl` a small world, scans a small JS directory and asks the JS model about it the way
// docs/cli.md says, twice (the second from the kept world), times the command against the bare binary, runs `rofl-nb` on a notebook, imports the
// library, upgrades an older release in place, and checks every platform tarball carries its engine executable.
// Then the faults that must be loud, each shown failing: no platform package, a platform package of another version, a release tag of another version,
// the engine killed by a signal, and the command killed while the engine runs.
// `-- --tag rofl-nb-X` checks only that X is package.json's version and every tarball's, the release job's step before anything is published.
import { spawn, spawnSync, type SpawnSyncReturns } from 'node:child_process';
import { chmodSync, closeSync, cpSync, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';
import { fileURLToPath } from 'node:url';
import { PLATFORMS } from '../npm/platform.ts';

const ROOT = fileURLToPath(new URL('..', import.meta.url));
const arg = (k: string) => { const i = process.argv.indexOf(k); return i >= 0 ? process.argv[i + 1] : undefined; };
const DIST = path.resolve(arg('--dist') ?? path.join(ROOT, 'dist'));
const version: string = JSON.parse(readFileSync(path.join(ROOT, 'package.json'), 'utf8')).version;
const tarballs = existsSync(DIST) ? readdirSync(DIST).filter((f) => /^grafema-rofl-.*\.tgz$/.test(f)) : [];
const manifest = (tgz: string) => JSON.parse(spawnSync('tar', ['-xzOf', path.join(DIST, tgz), 'package/package.json'], { encoding: 'utf8' }).stdout || '{}');

// the release's versions: the tag's, package.json's and every tarball's are one, and the main package and every platform's are there
function versions(tag: string): string[] {
  const bad: string[] = [], want = tag.replace(/^rofl-nb-/, '');
  if (want !== version) bad.push(`the tag ${tag} is version ${want}, and package.json is ${version}`);
  const names = ['@grafema/rofl', '@grafema/rofl-visual', ...PLATFORMS.map((p) => `@grafema/rofl-${p}`)];
  for (const name of names) {
    const tgz = `${name.slice(1).replace('/', '-')}-${version}.tgz`;
    if (!tarballs.includes(tgz)) { bad.push(`${tgz} is not in ${DIST}`); continue; }
    const m = manifest(tgz);
    if (m.name !== name || m.version !== want) bad.push(`${tgz} is ${m.name}@${m.version}, not ${name}@${want}`);
  }
  for (const f of tarballs) if (!names.some((n) => f === `${n.slice(1).replace('/', '-')}-${version}.tgz`)) bad.push(`${f} is a tarball of no package of version ${version}`);
  return bad;
}
const tag = arg('--tag');
if (tag) {
  const bad = versions(tag);
  console.log(bad.length ? `REFUSED ${tag}:\n  ${bad.join('\n  ')}` : `${tag}: package.json and the ${tarballs.length} tarballs are all version ${version}`);
  process.exit(bad.length ? 1 : 0);
}

const t0 = performance.now(), bad: string[] = [], said = (ok: boolean, what: string, detail = '') => { console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}${detail ? `: ${detail}` : ''}`); if (!ok) bad.push(what); };
const own = `${process.platform}-${process.arch}`, main = `grafema-rofl-${version}.tgz`, plat = `grafema-rofl-${own}-${version}.tgz`;
if (!tarballs.includes(main) || !tarballs.includes(plat)) { console.error(`no ${main} and ${plat} in ${DIST}: npm run dist first (with this machine's rust/target/release/rofl)`); process.exit(2); }
const tmp = realpathSync(mkdtempSync(path.join(os.tmpdir(), 'rofl-npm-')));
process.on('exit', () => rmSync(tmp, { recursive: true, force: true }));

// every platform tarball there is carries its engine, executable
for (const p of PLATFORMS) {
  const tgz = `grafema-rofl-${p}-${version}.tgz`;
  if (!tarballs.includes(tgz)) { console.log(`--   ${tgz}: not built here`); continue; }
  const exe = `package/bin/rofl${p.startsWith('win32') ? '.exe' : ''}`, line = spawnSync('tar', ['-tvzf', path.join(DIST, tgz)], { encoding: 'utf8' }).stdout.split('\n').find((l) => l.endsWith(` ${exe}`)) ?? '';
  const m = manifest(tgz), [o, c] = p.split('-');
  said(/^-rwxr-xr-x/.test(line) && m.os?.[0] === o && m.cpu?.[0] === c, `${tgz} carries ${exe} executable, for os ${o} and cpu ${c}`, `${line.trim() || 'no such file'}; os ${m.os} cpu ${m.cpu}; ${(statSync(path.join(DIST, tgz)).size / 1048576).toFixed(1)} MB`);
}

// a PATH with node and npm alone; an empty HOME and npm cache; a registry nobody answers at
const tools = path.join(tmp, 'tools'), npmCli = realpathSync(path.join(path.dirname(process.execPath), 'npm'));
mkdirSync(tools);
symlinkSync(process.execPath, path.join(tools, 'node'));
symlinkSync(npmCli, path.join(tools, 'npm'));
symlinkSync(realpathSync(path.join(path.dirname(process.execPath), 'npx')), path.join(tools, 'npx'));
const user = (prefix: string, home = path.join(tmp, 'home')) => {
  mkdirSync(home, { recursive: true });
  const env: NodeJS.ProcessEnv = { PATH: [path.join(prefix, 'bin'), tools, '/usr/bin', '/bin'].join(path.delimiter), HOME: home, TMPDIR: tmp, npm_config_cache: path.join(tmp, 'npm-cache'),
    npm_config_registry: 'http://127.0.0.1:9/', npm_config_userconfig: path.join(home, '.npmrc'), npm_config_audit: 'false', npm_config_fund: 'false', npm_config_update_notifier: 'false', ROFL_NB_DAEMON: '0' };
  return env;
};
const run = (cmd: string, args: string[], cwd: string, env: NodeJS.ProcessEnv, input?: string): SpawnSyncReturns<string> =>
  spawnSync(cmd, args, { cwd, env, encoding: 'utf8', timeout: 120_000, input });
const install = (prefix: string, files: string[]) => {
  const t = performance.now(), r = run('npm', ['install', '-g', '--offline', '--prefix', prefix, ...files.map((f) => path.join(DIST, f))], tmp, user(prefix));
  return { ...r, s: ((performance.now() - t) / 1000).toFixed(1) };
};

const prefix = path.join(tmp, 'prefix'), env = user(prefix), work = path.join(tmp, 'work'), rofl = path.join(prefix, 'bin', 'rofl');
mkdirSync(work);
const inst = install(prefix, [main, plat]);
said(inst.status === 0 && existsSync(rofl), `npm install -g --offline ${main} ${plat}, no registry`, `exit ${inst.status}, ${inst.s} s${inst.status ? `: ${(inst.stdout + inst.stderr).trim().split('\n').slice(-3).join(' | ')}` : ''}`);
// one name a lookup: dash, Ubuntu's sh, says only the first of several; and a name not found is said, not left out
const where = (c: string) => run('sh', ['-c', `command -v ${c} || echo none`], work, env).stdout.trim();
const found = Object.fromEntries(['rofl', 'rofl-nb', 'rofl-lsp', 'cargo', 'rustc'].map((c) => [c, where(c)]));
said(['rofl', 'rofl-nb', 'rofl-lsp'].every((c) => found[c] === path.join(prefix, 'bin', c)) && found.cargo === 'none' && found.rustc === 'none',
  'rofl, rofl-nb and rofl-lsp are the installed ones, and there is no cargo or rustc', Object.entries(found).map(([c, w]) => `${c}: ${w}`).join(', '));

// a small world
writeFileSync(path.join(work, 'world.rofl'), 'edge(a, b). edge(b, c).\npath(X, Y) :- edge(X, Y).\npath(X, Z) :- path(X, Y), edge(Y, Z).\n');
const ask = run('rofl', ['ask', 'path(a, X)', 'world.rofl'], work, env);
said(ask.status === 0 && ask.stdout === 'X = b\nX = c\n\n', "rofl ask 'path(a, X)' world.rofl", `exit ${ask.status}, ${JSON.stringify(ask.stdout)}${ask.stderr ? ` stderr ${JSON.stringify(ask.stderr.slice(0, 300))}` : ''}`);

// a small JS directory, scanned and asked the way docs/cli.md says, then asked again
mkdirSync(path.join(work, 'src/lib'), { recursive: true });
writeFileSync(path.join(work, 'src/main.js'), "import { greet } from './lib/greet.js';\nconsole.log(greet('world'));\n");
writeFileSync(path.join(work, 'src/lib/greet.js'), "export function greet(who) { return 'hello ' + who; }\n");
const scan = run('rofl', ['scan', 'src', '--out', 'code.rofl'], work, env);
said(scan.status === 0 && existsSync(path.join(work, 'code.rofl')), 'rofl scan src --out code.rofl', `exit ${scan.status}, ${scan.stderr.trim()}`);
const jsq = ['ask', 'depends[code](F, G)', '@js', 'code.rofl'], timed = () => { const t = performance.now(), r = run('rofl', jsq, work, env); return { ...r, ms: performance.now() - t }; };
const worlds = path.join(env.HOME!, '.cache/rofl/worlds'), listing = () => existsSync(worlds) ? readdirSync(worlds).filter((f) => f.endsWith('.vol') || f.endsWith('.mesh')).sort().join(',') : '';
// (the world is written behind the first answer, and the second question waits for it: listed once that one is answered)
const first = timed(), second = timed(), kept = listing(), again = timed(), after = listing();
rmSync(worlds, { recursive: true, force: true });
const third = timed();
const rows = 'F = "main.js", G = "lib/greet.js"\n\n';
said(first.status === 0 && first.stdout === rows, `rofl ${jsq.map((a) => a.includes(' ') ? `'${a}'` : a).join(' ')}`, `exit ${first.status}, ${JSON.stringify(first.stdout)}, ${(first.ms / 1000).toFixed(2)} s${first.stderr ? ` stderr ${JSON.stringify(first.stderr.slice(0, 300))}` : ''}`);
said(second.status === 0 && second.stdout === first.stdout && again.stdout === first.stdout && kept !== '' && after === kept && second.ms < first.ms / 2 && third.ms > 2 * second.ms && third.stdout === first.stdout, 'the same question again, answered from the kept world under ~/.cache/rofl/worlds',
  `${(second.ms / 1000).toFixed(2)} s against ${(first.ms / 1000).toFixed(2)} s, and ${(third.ms / 1000).toFixed(2)} s once the kept world is deleted; the kept worlds ${kept ? (after === kept ? `the same ${kept.split(',').length} kept, none added` : `${kept} then ${after}`) : 'absent'}`);

// a folder of a package is resolved by the package.json above it, and says under an answer what grep of the name would add
const pkg = path.join(work, 'pkg');
mkdirSync(path.join(pkg, 'src/lib'), { recursive: true });
writeFileSync(path.join(pkg, 'package.json'), '{ "name": "pkg", "imports": { "#lib/*": "./src/lib/*.js" } }');
writeFileSync(path.join(pkg, 'src/main.js'), "import { greet } from '#lib/greet';\ngreet('world');\n");
writeFileSync(path.join(pkg, 'src/lib/greet.js'), "export function greet(who) { return 'hello ' + who; }\n");
writeFileSync(path.join(pkg, 'README.md'), 'call greet\n');
spawnSync('git', ['init', '-q'], { cwd: pkg });
run('rofl', ['scan', 'src', '--out', '.rofl/code.rofl'], pkg, env);
const under = run('rofl', ['ask', 'callers[code]("greet", Site, Caller)'], pkg, env);
said(under.status === 0 && under.stdout.includes("main.js:2  greet('world');") && under.stdout.includes('in comments and docs, in files the scan left out: README.md:1'),
  'rofl scan src, under a package.json with "imports"', `exit ${under.status}, ${JSON.stringify(under.stdout)}${under.stderr.slice(0, 300)}`);

// a question asked after an edit is of the code as it is: the files that moved are scanned again before it, a new one too, and rows
// stand at the lines of the text now (f_an_edit_was_answered_from_the_old_text)
writeFileSync(path.join(pkg, 'src/main.js'), "// one more line\nimport { greet } from '#lib/greet';\ngreet('world');\n");
writeFileSync(path.join(pkg, 'src/more.js'), "import { greet } from '#lib/greet';\ngreet('more');\n");
const edited = run('rofl', ['ask', 'callers[code]("greet", Site, Caller)'], pkg, env);
said(edited.status === 0 && edited.stdout.includes("main.js:3  greet('world');") && edited.stdout.includes("more.js:2  greet('more');") && edited.stderr.includes('2 files moved since the scan'),
  'the same question after an edit, with no scan', `exit ${edited.status}, ${JSON.stringify(edited.stdout)}${edited.stderr.slice(0, 300)}`);
// (and after an edit of the same file again, which its folder's own time does not tell)
writeFileSync(path.join(pkg, 'src/main.js'), "// one more line\n// and one\nimport { greet } from '#lib/greet';\ngreet('world');\n");
const twice = run('rofl', ['ask', '--json', 'callers[code]("greet", Site, Caller)'], pkg, env);
said(twice.status === 0 && twice.stdout.includes('"line":4') && !twice.stdout.includes('"scanned":false,"text":"import') && twice.stderr.includes('1 file moved since the scan'),
  'the same file edited a second time, the question after --json', `exit ${twice.status}, ${JSON.stringify(twice.stdout)}${twice.stderr.slice(0, 300)}`);
writeFileSync(path.join(pkg, 'src/more.js'), "import { greet } from '#lib/greet';\ngreet('once more');\n");
const short = run('rofl', ['ask', 'callers[code]("greet", Site)'], pkg, env);
said(short.status === 4 && short.stdout.includes('callers is read with 2 arguments') && !short.stderr.includes('kept world'), 'a question an argument short is refused from the files, no world raised for it', `exit ${short.status}, ${short.stdout.slice(0, 300)}${short.stderr.slice(0, 300)}`);
const open = run('rofl', ['why', 'callers[code]("greet", Site, Caller)'], pkg, env);
said(open.status === 4 && open.stderr.includes('leaves a variable open'), 'a why with a variable open is refused before the world is evaluated', `exit ${open.status}, ${open.stderr.slice(0, 300)}`);

// packages of one repository, none built: `main` names a file of dist/, and the source is what is there; the settings object one
// exports as default is read through its index in the other
const mono = path.join(work, 'mono');
for (const d of ['core', 'app']) mkdirSync(path.join(mono, 'packages', d, 'src'), { recursive: true });
writeFileSync(path.join(mono, 'packages/core/package.json'), '{ "name": "@x/core", "exports": { ".": { "types": "./dist/src/index.d.ts", "default": "./dist/index.js" }, "./*": "./dist/*.js" } }');
writeFileSync(path.join(mono, 'packages/core/src/environment.ts'), 'const environment = { KEY: process.env.KEY }\nexport default environment\n');
writeFileSync(path.join(mono, 'packages/core/src/index.ts'), 'export { default as env } from "./environment"\n');
writeFileSync(path.join(mono, 'packages/core/src/db.ts'), 'export function connect() { return 1 }\n');
writeFileSync(path.join(mono, 'packages/app/package.json'), '{ "name": "@x/app" }');
writeFileSync(path.join(mono, 'packages/app/src/index.ts'), 'import { env } from "@x/core"\nimport { connect } from "@x/core/db"\nexport const has = () => !!env.KEY\nexport const start = () => connect()\n');
spawnSync('git', ['init', '-q'], { cwd: mono });
// (what git ignores is left out and a component is not read, and each is said; 300 callers are more than anyone reads)
mkdirSync(path.join(mono, 'packages/app/dist'), { recursive: true });
writeFileSync(path.join(mono, '.gitignore'), 'dist/\n');
writeFileSync(path.join(mono, 'packages/app/dist/index.js'), 'export const built = () => 1\n');
writeFileSync(path.join(mono, 'packages/app/src/Page.svelte'), '<script>let a = 1</script>\n');
writeFileSync(path.join(mono, 'packages/app/src/many.ts'), `export function often(o: any) { return o }\n${Array.from({ length: 400 }, (_, i) => `export function caller${i}(row: any) { return often({ row, told: ${JSON.stringify('x'.repeat(60))}, at: row }) }`).join('\n')}\n`);
const monoScan = run('rofl', ['scan', '.', '--out', '.rofl/code.rofl'], mono, env);
said(monoScan.stderr.includes('1 files of code left out, git ignores them: packages/app/dist') && monoScan.stderr.includes('1 .svelte'), 'rofl scan leaves out what git ignores and says what it does not read', JSON.stringify(monoScan.stderr.slice(0, 600)));
const wide = run('rofl', ['ask', 'callers[code]("often", Site, Caller)'], mono, env);
said(wide.stdout.startsWith('400 rows') && wide.stdout.includes('CUT: ') && wide.stdout.length < 20000, 'an answer too long to read is said by its folders and its first rows', JSON.stringify(wide.stdout.slice(0, 400)));
const handed = run('rofl', ['ask', 'passes[field]("often", "o", Call, Value)', '--json'], mono, env);
said(handed.stdout.includes('"text":"{ row, told: '), 'a value handed to a call is said by its own text', JSON.stringify(handed.stdout.slice(0, 400)));
const checksOf = run('rofl', ['ask', 'check[check](What, At, With)'], mono, env);
said(checksOf.status === 0 && checksOf.stderr.includes('nothing evaluated'), 'the checks of code are ready with the first question', `exit ${checksOf.status}, ${JSON.stringify(checksOf.stderr.slice(0, 300))}`);
const used = run('rofl', ['ask', 'config_use[taint]("KEY", Read, Use)'], mono, env), over = run('rofl', ['ask', 'module_target[code](D, "packages/core/src/db.ts")'], mono, env);
said(used.stdout.includes('app/src/index.ts:3  export const has') && over.stdout.includes('app/src/index.ts:2'), 'an import of a package of the repository whose dist/ is not built', `exit ${used.status} ${over.status}, ${JSON.stringify(used.stdout)} ${JSON.stringify(over.stdout)}`);

// a crate: rs_tree beside the engine, the crate's name from its Cargo.toml
const crate = path.join(work, 'crate');
mkdirSync(path.join(crate, 'src'), { recursive: true });
writeFileSync(path.join(crate, 'Cargo.toml'), '[package]\nname = "crate"\n');
writeFileSync(path.join(crate, 'src/lib.rs'), 'pub fn f() -> u32 { 1 }\npub fn g() -> u32 { f() }\n');
const crateScan = run('rofl', ['scan', 'src', '--out', '.rofl/code.rofl', '@rust'], crate, env);
const calls = run('rofl', ['ask', 'callers[rust]("f", Site, Caller)'], crate, env);
said(calls.status === 0 && calls.stdout.includes('lib.rs:2  pub fn g()'), 'rofl scan src @rust, then callers[rust]', `exit ${crateScan.status} ${calls.status}, ${JSON.stringify(calls.stdout)}${calls.stderr.slice(0, 300)}`);

// the checks of code (docs/cli.md, *Checks of code*) read the model and lists of their own: each library whole in the package,
// a place that breaks named by file and line, and the same code mended named no more
const js = path.join(work, 'checked');
mkdirSync(path.join(js, 'src'), { recursive: true });
const checked = (flag: string) => {
  writeFileSync(path.join(js, 'src/name.js'), `const NAME = /^[a-z]+$/${flag};\nexport function named(s) {\n  return NAME.test(s);\n}\n`);
  run('rofl', ['scan', 'src', '--out', '.rofl/code.rofl'], js, env);
  return run('rofl', ['ask', 'check[check](What, At, With)', '@js_checks', '.rofl/code.rofl'], js, env);
};
const broken = checked('g'), mended = checked('');
said(broken.status === 0 && broken.stdout.includes('pattern_remembers') && broken.stdout.includes('name.js:3') && mended.status === 0 && !mended.stdout.includes('pattern_remembers'),
  '@js_checks names a /g pattern asked by .test, and not the same without /g', `exit ${broken.status} ${mended.status}, ${JSON.stringify(broken.stdout)} then ${JSON.stringify(mended.stdout)}${(broken.stderr + mended.stderr).slice(0, 300)}`);
writeFileSync(path.join(crate, 'src/lib.rs'), 'use std::collections::HashMap;\npub fn any(m: &HashMap<String, u32>) -> Option<&String> {\n    m.keys().next()\n}\n');
run('rofl', ['scan', 'src', '--out', '.rofl/code.rofl', '@rust'], crate, env);
const byHash = run('rofl', ['ask', 'check[check](What, At, With)', '@rust_checks', '.rofl/code.rofl'], crate, env);
said(byHash.status === 0 && byHash.stdout.includes('one_by_hash') && byHash.stdout.includes('lib.rs:3'), '@rust_checks names one element taken of a HashMap', `exit ${byHash.status}, ${JSON.stringify(byHash.stdout)}${byHash.stderr.slice(0, 300)}`);

// a world that scans for itself, `scanner(js, "rofl scan src")` as docs/cli.md says: with rofl on PATH it answers; called by its full path
// with no rofl on PATH, the scanner cannot be started, and the answer is partial with the failure said, never whole and empty
writeFileSync(path.join(work, 'w.rofl'), 'scanner(js, "rofl scan src").\nscan_request(js, "main.js").\nscan_request(js, F) :- depends[code](_, F).\n');
const selfScan = run('rofl', ['ask', 'depends[code](F, G)', '@js', 'w.rofl'], work, env);
said(selfScan.status === 0 && selfScan.stdout === rows, 'a world that scans with `rofl scan src` answers', `exit ${selfScan.status}, ${JSON.stringify(selfScan.stdout)}${selfScan.stderr ? ` stderr ${JSON.stringify(selfScan.stderr.slice(0, 300))}` : ''}`);
const noPath = { ...user(prefix, path.join(tmp, 'home-nopath')), PATH: [tools, '/usr/bin', '/bin'].join(path.delimiter) };
const unstarted = run(rofl, ['ask', 'depends[code](F, G)', '@js', 'w.rofl'], work, noPath);
said(unstarted.status === 5 && unstarted.stdout.includes('[partial: a scan failed') && unstarted.stderr.includes('a scan failed') && unstarted.stderr.includes('rofl: '),
  'FAULT the same world with no rofl on PATH: its scanner cannot start, the answer is partial (exit 5), the failure said', `exit ${unstarted.status}, ${JSON.stringify(unstarted.stdout)}, stderr ${JSON.stringify(unstarted.stderr.slice(0, 300))}`);

// the code graph of any language (@cs/software/code/graph): its world file scans a Python folder with ts_tree, which the
// platform package lays beside the engine, with no ts_tree on PATH
const py = path.join(work, 'py');
mkdirSync(path.join(py, 'src'), { recursive: true });
writeFileSync(path.join(py, 'src/a.py'), 'import os\n\ndef f():\n    return os.getcwd()\n\ndef g():\n    return f()\n');
writeFileSync(path.join(py, 'world.rofl'), 'uses("cs/software/code/graph").\nscan_root(graph, "src").\n');
const graph = run('rofl', ['ask', 'symbol[graph](D, function, N)', 'world.rofl'], py, env);
said(graph.status === 0 && graph.stdout.includes('N = "f"') && graph.stdout.includes('N = "g"'), 'a world of @cs/software/code/graph scans Python with the ts_tree beside the engine',
  `exit ${graph.status}, ${JSON.stringify(graph.stdout)}${graph.stderr ? ` stderr ${JSON.stringify(graph.stderr.slice(0, 300))}` : ''}`);
// two crates in one folder (@rust, rs_tree beside the engine): a call from one to the other is named by what their
// Cargo.toml say, and what `skip` names is not read
const rs = path.join(work, 'rs');
for (const [f, text] of [['a-lib/Cargo.toml', '[package]\nname = "a-lib"\n'], ['a-lib/src/lib.rs', 'pub fn f() {}\n'], ['b/Cargo.toml', '[package]\nname = "b"\n'],
  ['b/src/main.rs', 'fn main() {\n    a_lib::f();\n}\n'], ['gen/x.rs', 'fn made() {\n    a_lib::f();\n}\n'], ['world.rofl', 'uses(rust).\nscan_root(rust, ".").\nskip(rust, "gen/**").\n']]) {
  mkdirSync(path.dirname(path.join(rs, f)), { recursive: true });
  writeFileSync(path.join(rs, f), text);
}
const crates = run('rofl', ['ask', 'callers[rust]("f", Site, F)', 'world.rofl'], rs, env);
said(crates.status === 0 && crates.stdout.includes('b/src/main.rs:2') && !crates.stdout.includes('gen/x.rs'), 'a world of @rust names a call from one crate to another and leaves out what it skips',
  `exit ${crates.status}, ${JSON.stringify(crates.stdout)}${crates.stderr ? ` stderr ${JSON.stringify(crates.stderr.slice(0, 300))}` : ''}`);
// a slice beside the outline of another: the declarations of the one asked about and none of the calls in their bodies
mkdirSync(path.join(py, 'lib')); writeFileSync(path.join(py, 'lib/b.py'), 'from a import g\n\ndef h():\n    return g()\n');
for (const [dir, ...more] of [['src'], ['lib', '--outline']]) run('rofl', ['scan', dir, `${dir}/`, '--out', `${dir}.rofl`, ...more, '@cs/software/code/graph'], py, env);
const outline = run('rofl', ['ask', 'call_named[graph](A, B, How, Line)', '@cs/software/code/graph', 'src.rofl', 'lib.rofl'], py, env);
const declared = run('rofl', ['ask', 'defined[graph]("h", D)', '@cs/software/code/graph', 'src.rofl', 'lib.rofl'], py, env);
said(outline.stdout.includes('src/a.py:g') && !outline.stdout.includes('lib/b.py:h') && declared.stdout.includes('lib/b.py:3'), 'rofl scan --outline keeps a declaration and leaves out what its body calls',
  `calls ${JSON.stringify(outline.stdout)}, defined ${JSON.stringify(declared.stdout)}, stderr ${JSON.stringify((outline.stderr + declared.stderr).slice(0, 300))}`);

// what the command costs in front of the engine: one question from the kept world, ten times through it and ten times to the binary itself
const pkgDir = path.join(prefix, 'lib/node_modules/@grafema/rofl'), engineBin = path.join(prefix, `lib/node_modules/@grafema/rofl-${own}/bin/rofl`);
const same = ['ask', 'depends[code](F, G)', `@${path.join(pkgDir, 'domains/cs/software/code/roles/roles.files')}`, `@${path.join(pkgDir, 'domains/cs/software/code/js/js.files')}`, 'code.rofl'];
const median = (cmd: string) => { const ms: number[] = []; for (let i = 0; i < 10; i++) { const t = performance.now(), r = run(cmd, same, work, env); ms.push(performance.now() - t); if (r.stdout !== rows) return NaN; } return ms.sort((x, y) => x - y)[5]; };
run(rofl, same, work, env);
const viaShim = median(rofl), viaBin = median(engineBin);
said(viaShim - viaBin < 250, 'the command in front of the engine, one kept-world question, median of 10', `${viaShim.toFixed(0)} ms through rofl, ${viaBin.toFixed(0)} ms to the binary itself: ${(viaShim - viaBin).toFixed(0)} ms more`);

// the notebook, copied out of the package
cpSync(path.join(pkgDir, 'examples/notebook'), path.join(work, 'nb'), { recursive: true });
const nb = run('rofl-nb', ['small.rofl.md'], path.join(work, 'nb'), env);
said(nb.status === 0 && /answers?/.test(nb.stdout), 'rofl-nb small.rofl.md (a notebook over small.js, model: js)', `exit ${nb.status}, ${nb.stdout.split('\n').length} lines${nb.status ? `: ${(nb.stdout + nb.stderr).slice(-300)}` : ''}`);

// the library, from a project of its own; and its rofl through npx
const proj = path.join(tmp, 'proj');
mkdirSync(proj);
writeFileSync(path.join(proj, 'package.json'), '{"name":"proj","private":true,"type":"module"}\n');
const local = run('npm', ['install', '--offline', path.join(DIST, main), path.join(DIST, plat)], proj, env);
const lib = run('node', ['--input-type=module', '-e', "const { Rofl } = await import('@grafema/rofl'); const r = new Rofl(); r.load('edge(a, b). edge(b, c). path(X, Y) :- edge(X, Y). path(X, Z) :- path(X, Y), edge(Y, Z).', 'p.rofl'); r.evaluate(); console.log(r.query('path(a, X)').rows.length);"], proj, env);
said(local.status === 0 && lib.status === 0 && lib.stdout === '2\n', "import('@grafema/rofl') in a project that installed the tarballs", `npm install exit ${local.status}, node exit ${lib.status}, ${JSON.stringify(lib.stdout + lib.stderr.slice(0, 300))}`);
// every file or directory the exports name is in the package; ./port imports; a TypeScript project gets the types
const installed = path.join(proj, 'node_modules/@grafema/rofl'), exported: Record<string, string | Record<string, string>> = JSON.parse(readFileSync(path.join(installed, 'package.json'), 'utf8')).exports;
const named = Object.values(exported).flatMap((e) => typeof e === 'string' ? [e] : Object.values(e)), missing = named.filter((f) => !existsSync(path.join(installed, f.split('*')[0])));
const port = run('node', ['--input-type=module', '-e', "console.log(Object.keys(await import('@grafema/rofl/port')).length > 0)"], proj, env);
said(missing.length === 0 && port.stdout === 'true\n', "every path the package's exports name is in it, and import('@grafema/rofl/port')", `${missing.length ? `missing ${missing.join(', ')}` : `${named.length} paths`}; port ${JSON.stringify(port.stdout + port.stderr.slice(0, 300))}`);
writeFileSync(path.join(proj, 'use.ts'), "import { Rofl } from '@grafema/rofl';\nexport const rows: number = new Rofl().query('path(a, X)').rows.length;\n");
writeFileSync(path.join(proj, 'tsconfig.json'), JSON.stringify({ compilerOptions: { strict: true, module: 'nodenext', moduleResolution: 'nodenext', noEmit: true, skipLibCheck: true, types: [] }, files: ['use.ts'] }));
const typed = run(process.execPath, [path.join(ROOT, 'node_modules/typescript/bin/tsc'), '-p', proj], proj, env);
said(typed.status === 0, "a TypeScript project's import of '@grafema/rofl' has its types (tsc --strict)", `exit ${typed.status}${typed.status ? `: ${typed.stdout.slice(0, 300)}` : ''}`);
const npx = run('npx', ['--no-install', 'rofl', 'ask', 'path(a, X)', path.join(work, 'world.rofl')], proj, env);
said(npx.status === 0 && npx.stdout === 'X = b\nX = c\n\n', 'npx rofl ask in that project', `exit ${npx.status}, ${JSON.stringify(npx.stdout + npx.stderr.slice(0, 300))}`);

// FAULT: no platform package
const bare = path.join(tmp, 'bare'), noPlat = install(bare, [main]);
const absent = run(path.join(bare, 'bin', 'rofl'), ['ask', 'path(a, X)', 'world.rofl'], work, user(bare));
said(noPlat.status === 0 && absent.status === 127 && absent.stderr.includes(`@grafema/rofl-${own}@${version} is missing`) && absent.stderr.includes(`npm install @grafema/rofl-${own}@${version}`),
  'FAULT no platform package: exit 127, naming the package to install', `install exit ${noPlat.status}; rofl exit ${absent.status}: ${absent.stderr.trim()}`);

// a copy of a tarball at another version, its manifest and files changed as `edit` says
const repacked = (tgz: string, v: string, edit: (dir: string, m: Record<string, any>) => void = () => {}) => {
  const dir = mkdtempSync(path.join(tmp, 'repack-')), pkg = path.join(dir, 'package'), pj = path.join(pkg, 'package.json');
  run('tar', ['-xzf', path.join(DIST, tgz), '-C', dir], tmp, env);
  const m = { ...JSON.parse(readFileSync(pj, 'utf8')), version: v };
  edit(pkg, m);
  writeFileSync(pj, JSON.stringify(m));
  const r = run('npm', ['pack', '--json', '--pack-destination', dir], pkg, env);
  return path.join(dir, JSON.parse(r.stdout)[0].filename);
};

// FAULT: a platform package of another version
const other = path.join(tmp, 'other'), otherTgz = repacked(plat, `${version}-other`);
const mixed = run('npm', ['install', '-g', '--offline', '--prefix', other, path.join(DIST, main), otherTgz], tmp, user(other));
const skew = run(path.join(other, 'bin', 'rofl'), ['ask', 'path(a, X)', 'world.rofl'], work, user(other));
said(mixed.status === 0 && skew.status === 127 && skew.stderr.includes(`@grafema/rofl-${own}@${version}-other, and this is @grafema/rofl@${version}`),
  'FAULT a platform package of another version: exit 127, naming both versions', `install exit ${mixed.status}; rofl exit ${skew.status}: ${skew.stderr.trim()}`);

// an upgrade: an older release installed, then this one over it into the same prefix, as `npm i -g @grafema/rofl@latest` does. The older engine
// is a script that says so and exits 3, so the run tells which binary answered
const old = `${version.replace(/^(\d+)\.(\d+)\.(\d+).*/, (_, a, b, c) => `${a}.${b}.${Number(c) > 0 ? Number(c) - 1 : 0}`)}-old`;
const oldMain = repacked(main, old, (_, m) => { m.optionalDependencies = Object.fromEntries(Object.keys(m.optionalDependencies).map((k) => [k, old])); });
const oldPlat = repacked(plat, old, (dir) => { const b = path.join(dir, 'bin/rofl'); writeFileSync(b, '#!/bin/sh\necho "the old engine" >&2\nexit 3\n'); chmodSync(b, 0o755); });
const up = path.join(tmp, 'up'), upEnv = user(up), upRofl = path.join(up, 'bin', 'rofl');
const installedOld = run('npm', ['install', '-g', '--offline', '--prefix', up, oldMain, oldPlat], tmp, upEnv), v0 = run(upRofl, ['--version'], work, upEnv), a0 = run(upRofl, ['ask', 'path(a, X)', 'world.rofl'], work, upEnv);
const installedNew = run('npm', ['install', '-g', '--offline', '--prefix', up, path.join(DIST, main), path.join(DIST, plat)], tmp, upEnv), v1 = run(upRofl, ['--version'], work, upEnv), a1 = run(upRofl, ['ask', 'path(a, X)', 'world.rofl'], work, upEnv);
said(installedOld.status === 0 && v0.stdout.startsWith(`rofl ${old} (`) && a0.status === 3 && a0.stderr.includes('the old engine')
  && installedNew.status === 0 && v1.stdout.startsWith(`rofl ${version} (`) && v1.stdout.includes(`@grafema/rofl-${own}`) && a1.status === 0 && a1.stdout === 'X = b\nX = c\n\n' && !a1.stderr.includes('the old engine'),
  `an upgrade from ${old} to ${version} in the same prefix runs the new engine`, `before: ${v0.stdout.trim()}, ask exit ${a0.status} ${a0.stderr.trim()}; after: ${v1.stdout.trim()}, ask exit ${a1.status} ${JSON.stringify(a1.stdout)}`);

// FAULT: a release tag of another version
const wrongTag = run('node', ['--experimental-strip-types', path.join(ROOT, 'scripts/npm_check.ts'), '--dist', DIST, '--tag', `rofl-nb-${version}.1`], ROOT, process.env);
const rightTag = run('node', ['--experimental-strip-types', path.join(ROOT, 'scripts/npm_check.ts'), '--dist', DIST, '--tag', `rofl-nb-${version}`], ROOT, process.env);
said(!rightTag.stdout.includes('the tag '), `the tag rofl-nb-${version} itself is not refused for its version`, rightTag.stdout.trim().split('\n').slice(0, 2).join(' '));
said(wrongTag.status === 1 && wrongTag.stdout.includes(`the tag rofl-nb-${version}.1 is version ${version}.1, and package.json is ${version}`), 'FAULT a tag of another version is refused before anything is published', wrongTag.stdout.trim().split('\n')[0]);

// FAULT: the engine killed by a signal, and the command killed while the engine runs (`rofl serve` waits on its input)
// its input is a FIFO this process holds open, not a pipe of the child: Node closes a child's pipes when the child exits, and an engine that
// outlived the command would then end at once on the end of its input, unseen
const fifo = path.join(tmp, 'serve.in');
run('mkfifo', [fifo], tmp, env);
const input = openSync(fifo, 'r+');
process.on('exit', () => closeSync(input));
const serving = () => new Promise<{ pid: number; exit: Promise<{ code: number | null; signal: NodeJS.Signals | null; stderr: string }> }>((ready) => {
  const p = spawn(rofl, ['serve'], { cwd: work, env, stdio: [input, 'ignore', 'pipe'] });
  let stderr = '';
  p.stderr!.on('data', (d) => { stderr += d; });
  const exit = new Promise<{ code: number | null; signal: NodeJS.Signals | null; stderr: string }>((done) => p.on('exit', (code, signal) => done({ code, signal, stderr })));
  setTimeout(() => ready({ pid: p.pid!, exit }), 1500);
});
const engines = (pid: number) => run('ps', ['-axo', 'pid=,ppid=,comm='], tmp, env).stdout.split('\n').map((l) => l.trim().split(/\s+/)).filter(([p, pp, c]) => (Number(p) === pid || Number(pp) === pid) && (c === 'rofl' || c?.endsWith('/rofl'))).map(([p]) => Number(p));
{
  const s = await serving(), [engine] = engines(s.pid);
  if (engine) process.kill(engine, 'SIGKILL');
  const e = await s.exit;
  said(!!engine && (e.signal === 'SIGKILL' || e.code === 137), 'FAULT the engine killed by SIGKILL: the command ends by SIGKILL too', `engine pid ${engine} (the command's ${s.pid}${engine === s.pid ? ': the engine replaced it' : ''}), the command's exit ${e.code ?? e.signal}${e.stderr ? `, ${e.stderr.trim()}` : ''}`);
}
{
  const s = await serving(), [engine] = engines(s.pid);
  process.kill(s.pid, 'SIGTERM');
  const e = await s.exit;
  await new Promise((r) => setTimeout(r, 300));
  const leftover = engine ? engines(engine) : [], left = engine ? leftover.length : -1;
  for (const pid of leftover) process.kill(pid, 'SIGKILL');
  said(!!engine && left === 0 && (e.signal === 'SIGTERM' || e.code === 143), 'FAULT the command killed by SIGTERM: no engine is left running', `engine pid ${engine}, ${left} left, the command's exit ${e.code ?? e.signal}`);
}

console.log(`${bad.length ? `FAIL ${bad.length}: ${bad.join('; ')}` : 'ok'}, ${((performance.now() - t0) / 1000).toFixed(1)} s`);
process.exit(bad.length ? 1 : 0);
