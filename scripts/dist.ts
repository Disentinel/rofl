// npm run dist — ROFL without a checkout, all at ROFL's version (package.json):
// dist/grafema-rofl-<v>.tgz, the npm package @grafema/rofl: the `rofl` command (npm/rofl.ts, which runs the engine of its platform package), `rofl-nb`,
// the `rofl-lsp` language server and the library; dist/grafema-rofl-<os>-<cpu>-<v>.tgz, each platform package @grafema/rofl-<os>-<cpu>, the engine binary
// alone, one for each binary found (rust/target/rofl-<os>-<cpu>/, as CI lays them out, else this machine's rust/target/release for its own platform);
// and dist/rofl-<v>.vsix (the editor), all plain JS.
// One tree serves both: the modules the command line and the extension import, transpiled in place, the model's .rofl files beside them, oxc_scan.wasm (the scanner of a notebook) beside the modules.
// The extension is that tree under rofl-nb/, entered through a CommonJS main, so an editor that loads extensions with require runs it too.
// `-- --target <vsce target>` (linux-x64, darwin-arm64, win32-x64, ...): the VSIX for that platform, carrying the Rust engine built for it
// (rust/target/rofl-<target>/rofl, else this machine's rust/target/release/rofl) in rofl-nb/bin; without one, the VSIX for every platform, which evaluates on the TypeScript engine.
import { chmodSync, cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import * as path from 'node:path';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';
import { NB_MODEL_FILES, PHRASE_FILES, SHIPPED } from '../notebook/front.ts';
import { buildRenderer } from './renderer.ts';
import { emitAll, wasmScanner } from './emit.ts';
import { FILES } from '../workbench/bench.ts';
import { PLATFORMS } from '../npm/platform.ts';

const ROOT = fileURLToPath(new URL('..', import.meta.url)), OUT = path.join(ROOT, 'dist');
const root = JSON.parse(readFileSync(path.join(ROOT, 'package.json'), 'utf8')), version: string = root.version;
const ext = JSON.parse(readFileSync(path.join(ROOT, 'vscode/package.json'), 'utf8')), vsix = `${ext.name}-${version}.vsix`;
const NODE = '>=22.0.0', VSCODE = '^1.101.0';   // fs.globSync is Node 22; VS Code 1.101 is the first on Node 22 (Electron 35)
const PKG = path.join(OUT, 'rofl-nb'), VSIX = path.join(OUT, 'vsix');
// THE LIBRARIES OF THE TREE, every one shipped (owner, 2026-12-04): a folder of domains/ with a library.rofl, the list its
// files(NAME, LIST) names, and the scanners it builds (scanner/<name>/Cargo.toml), each laid beside the engine of a platform
const LIBRARIES = (readdirSync(path.join(ROOT, 'domains'), { recursive: true }) as string[]).filter((f) => path.basename(f) === 'library.rofl').sort().map((f) => {
  const dir = path.join('domains', path.dirname(f)), text = readFileSync(path.join(ROOT, dir, 'library.rofl'), 'utf8');
  const list = /^files\([a-z_0-9]+, "([^"]+)"\)/m.exec(text)?.[1];
  if (!list) throw new Error(`${dir}/library.rofl names no files(NAME, LIST)`);
  const crates = existsSync(path.join(ROOT, dir, 'scanner')) ? readdirSync(path.join(ROOT, dir, 'scanner')).filter((c) => existsSync(path.join(ROOT, dir, 'scanner', c, 'Cargo.toml'))) : [];
  return { dir, list, crates };
});
// each scanner a library builds, for the platform p: CI lays it beside that platform's engine (rust/target/rofl-<p>/), and this
// machine's own build is taken from its crate
const scanners = (p: string, own: boolean): [string, string][] => LIBRARIES.flatMap((lib) => lib.crates.map((c): [string, string] => {
  const exe = `${c}${p.startsWith('win32') ? '.exe' : ''}`;
  const from = [path.join(ROOT, 'rust/target', `rofl-${p}`, exe), ...(own ? [path.join(ROOT, lib.dir, 'scanner', c, 'target/release', exe)] : [])].find(existsSync);
  if (!from) throw new Error(`${p}: the engine is built and ${lib.dir}/scanner/${c} is not (cargo build --release --manifest-path ${lib.dir}/scanner/${c}/Cargo.toml; CI lays it out beside the engine, rust/target/rofl-${p}/)`);
  return [exe, from];
}));
// ROFL_DIST_BREAK, for vscode/test/dist.ts --break: `vocab` leaves out what `rofl:` names, `resolver` makes a `rofl:` name read as a path
const BREAK = process.env.ROFL_DIST_BREAK;
const TARGET = process.argv.includes('--target') ? process.argv[process.argv.indexOf('--target') + 1] : undefined;
rmSync(OUT, { recursive: true, force: true });
// the guide shows the tool's own output; a stale block is a build error, not a doc that lies
execFileSync(process.execPath, ['--experimental-strip-types', path.join(ROOT, 'scripts/guide.ts'), '--check'], { stdio: 'inherit' });

// every module the command line, the kept kernel, the extension and the library's exports reach by relative imports
const ENTRIES = ['notebook/cli.ts', 'notebook/serve.ts', 'lsp/server.ts', 'vscode/extension.ts', 'vscode/worker.ts', 'npm/rofl.ts', 'domains/cs/software/code/js/scanner/cli.ts', 'src/api.ts', 'runtime/port.ts'];
const seen = new Set<string>();
for (const q = [...ENTRIES]; q.length;) {
  const f = q.pop()!;
  if (seen.has(f)) continue;
  seen.add(f);
  for (const m of readFileSync(path.join(ROOT, f), 'utf8').matchAll(/(?:from|import)\s*\(?\s*'(\.\.?\/[^']+\.ts)'|new URL\('(\.\.?\/[^']+\.ts)'/g)) q.push(path.normalize(path.join(path.dirname(f), m[1] ?? m[2])));
}
for (const f of seen) {
  let js = ts.transpileModule(readFileSync(path.join(ROOT, f), 'utf8'), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext } }).outputText
    .replace(/'(\.\.?\/[^']*)\.ts'/g, "'$1.js'")
    .replace(/npm run nb -- /g, 'rofl-nb ').replace(/npm run scan -- /g, 'rofl scan ');
  // an extension host that predates ES module extensions resolves `vscode` only for require
  if (f === 'vscode/extension.ts' || f === 'vscode/lsp.ts') js = js.replace("import * as vscode from 'vscode';", "import { createRequire } from 'node:module';\nconst vscode = createRequire(import.meta.url)('vscode');");
  if (f === 'notebook/cli.ts') {
    const help = "Then: examples/notebook/review.rofl.md, examples/notebook/self.rofl.md.";
    if (!js.includes(help)) throw new Error(`${f}: the help no longer names the examples as the build expects`);
    js = js.replace(help, 'Then copy and read ${path.join(ROOT, "examples/notebook")}: review.rofl.md (no code) and small.rofl.md (over small.js).');
    const play = 'Play examples/tutorial (6 levels), from examples/tutorial/1-what-ships.rofl.md.';
    if (!js.includes(play)) throw new Error(`${f}: the help no longer names the tutorial as the build expects`);
    js = js.replace(play, 'Copy and play ${path.join(ROOT, "examples/tutorial")} (6 short levels), from 1-what-ships.rofl.md.');
  }
  if (BREAK === 'resolver' && f === 'notebook/front.ts') { const broken = js.replace("name.startsWith('rofl:')", 'false'); if (broken === js) throw new Error(`${f}: no resolver to break`); js = broken; }
  if (/from '(?!node:|\.)/.test(js)) throw new Error(`${f} imports a package the build does not carry`);
  mkdirSync(path.dirname(path.join(PKG, f)), { recursive: true });
  writeFileSync(path.join(PKG, f.replace(/\.ts$/, '.js')), js);
}
// each command's entry asks for Node 22 before any import that needs it, then runs its module as the main one
for (const [bin, main] of [['notebook/rofl-nb.js', './cli.js'], ['lsp/rofl-lsp.js', './server.js']]) writeFileSync(path.join(PKG, bin), `#!/usr/bin/env node
const major = Number(process.versions.node.split('.')[0]);
if (major < 22) { console.error(\`${path.basename(bin, '.js')} needs Node 22 or later; this is Node \${process.versions.node} — install Node 22 (nvm install 22)\`); process.exit(2); }
const { fileURLToPath } = await import('node:url');
process.argv[1] = fileURLToPath(new URL('${main}', import.meta.url));
await import('${main}');
`);
cpSync(wasmScanner(ROOT + '/'), path.join(PKG, 'oxc_scan.wasm'));
const OXC_NOTICE = `oxc_scan.wasm is domains/cs/software/code/js/scanner/oxc_scan built with the oxc crates (oxc_parser, oxc_ast, oxc_span, oxc_allocator, https://github.com/oxc-project/oxc), under the MIT license:

MIT License

Copyright (c) 2024-present VoidZero Inc. & Contributors

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
`;
// ts_tree and rs_tree, the scanners of @cs/software/code/graph and @rust, in each platform package
const TREE_SITTER_NOTICE = `
ts_tree (domains/cs/software/code/graph/scanner/ts_tree) and rs_tree (domains/cs/software/code/rust/scanner/rs_tree) are built with
tree-sitter (https://github.com/tree-sitter/tree-sitter, MIT) and its grammars for Python, Go, Java, C, C++, C#, Ruby, PHP, JavaScript,
TypeScript, Rust, Kotlin (tree-sitter-kotlin-ng), Scala, Bash, Lua, Swift, Dart, Haskell, OCaml, Zig and Objective-C, each under the MIT
license, and Elixir (tree-sitter-elixir, https://github.com/elixir-lang/tree-sitter-elixir) under the Apache License 2.0
(https://www.apache.org/licenses/LICENSE-2.0). The MIT license's text is above, with each project's own copyright.
`;
writeFileSync(path.join(PKG, 'THIRD_PARTY_NOTICES'), OXC_NOTICE + TREE_SITTER_NOTICE);
for (const f of [...NB_MODEL_FILES, ...PHRASE_FILES, 'facts/kernel-phrases.rofl', 'facts/ring1-phrases.rofl', 'LICENSE']) cpSync(path.join(ROOT, f), path.join(PKG, f));
const tutorial = (readdirSync(path.join(ROOT, 'examples/tutorial'), { recursive: true }) as string[]).filter((f) => f.endsWith('.md')).map((f) => `examples/tutorial/${f}`);
const start = readdirSync(path.join(ROOT, 'examples/start')).map((f) => `examples/start/${f}`);
// the pictures a notebook draws: what `reads: ['"@graph"']` names (front.ts SHIPPED), the matrix beside the vocabularies, and the examples
const visual = [...readdirSync(path.join(ROOT, 'visual')).filter((f) => f.endsWith('.rofl.md')).map((f) => `visual/${f}`),
  ...readdirSync(path.join(ROOT, 'domains/cs/hci/visual'), { withFileTypes: true }).flatMap((e) => e.isDirectory() ? readdirSync(path.join(ROOT, 'domains/cs/hci/visual', e.name)).map((f) => `domains/cs/hci/visual/${e.name}/${f}`) : [`domains/cs/hci/visual/${e.name}`])];
const drawn = readdirSync(path.join(ROOT, 'examples/visual')).map((f) => `examples/visual/${f}`);
const spat = ['examples/spat/spat.rofl', 'examples/spat/week.example.rofl'];
for (const f of BREAK === 'vocab' ? [] : new Set([...SHIPPED, ...visual])) cpSync(path.join(ROOT, f), path.join(PKG, f));
for (const f of ['examples/review.rofl.md', 'examples/notebook/review.rofl.md', 'examples/notebook/small.rofl.md', 'examples/notebook/small.js', ...tutorial, ...start, ...drawn, ...spat]) {
  // a shipped notebook still tells the reader to run it from the checkout; point it at the installed command instead
  const text = f.endsWith('.md') ? readFileSync(path.join(ROOT, f), 'utf8').replace(/npm run nb -- (translate )?examples\/(notebook|tutorial)\//g, 'rofl-nb $1') : null;
  for (const dst of [path.join(PKG, f), path.join(OUT, f)]) {
    if (text !== null) { mkdirSync(path.dirname(dst), { recursive: true }); writeFileSync(dst, text); }
    else cpSync(path.join(ROOT, f), dst);
  }
}
const guide = (f: string) => readFileSync(path.join(ROOT, 'guide', f), 'utf8').replace(/<!-- (BEGIN|END) [^>]*-->\n/g, '').replaceAll('](../docs/cli.md)', '](CLI.md)');
if (!guide('INSTALL.md').includes(`Node ${NODE.match(/\d+/)![0]} or later`) || !guide('INSTALL.md').includes(`VS Code ${VSCODE.slice(1).replace(/\.0$/, '')} or later`)) throw new Error(`guide/INSTALL.md does not ask for Node ${NODE} and VS Code ${VSCODE}`);
for (const f of ['WHAT.md', 'ASKING.md', 'QUICKSTART.md', 'CONCEPTS.md', 'WRITING.md', 'AGENTS.md', 'CHEATSHEET.md', 'INSTALL.md', 'MODELS.md', 'CUSTOMIZING.md', 'BUGREPORT.md']) writeFileSync(path.join(PKG, f), guide(f));
// the engine's manual: every verb and flag; the guides point at it
writeFileSync(path.join(PKG, 'CLI.md'), readFileSync(path.join(ROOT, 'docs/cli.md'), 'utf8').replace(/<!-- (BEGIN|END) [^>]*-->\n/g, ''));
writeFileSync(path.join(PKG, 'DRAWING.md'), guide('DRAWING.md').replace(/\]\(\.\.\//g, ']('));
cpSync(path.join(ROOT, 'guide/pictures'), path.join(PKG, 'pictures'), { recursive: true });
writeFileSync(path.join(PKG, 'README.md'), guide('README-npm.md'));
writeFileSync(path.join(OUT, 'INSTALL.md'), guide('INSTALL.md'));
// the engine a platform package carries: one exact version, so the package and its engine never disagree (npm/platform.ts refuses them when they do)
const optionalDependencies = Object.fromEntries(PLATFORMS.map((p) => [`@grafema/rofl-${p}`, version]));
writeFileSync(path.join(PKG, 'package.json'), JSON.stringify({
  name: '@grafema/rofl', version, description: root.description, license: root.license, type: 'module',
  bin: { rofl: 'npm/rofl.js', 'rofl-nb': 'notebook/rofl-nb.js', 'rofl-lsp': 'lsp/rofl-lsp.js' },
  exports: root.exports, main: root.main, types: root.types, engines: { node: NODE }, optionalDependencies,
  repository: root.repository, homepage: root.homepage, bugs: root.bugs,
}, null, 2) + '\n');

cpSync(PKG, path.join(VSIX, 'rofl-nb'), { recursive: true });
// the editor's modules ship in the VSIX alone: no command of the npm package reaches them
rmSync(path.join(PKG, 'vscode'), { recursive: true });
// @grafema/rofl-visual, the browser part at the same version: a notebook drawn in any page from a CDN, one line,
// `import { mount } from 'https://cdn.jsdelivr.net/npm/@grafema/rofl-visual@<v>/lib/embed.js'`; it fetches the vocabularies and ROFL's grammar
// from the package's root, one level above itself (workbench/embed.ts). The vocabularies stay in @grafema/rofl too: the command line reads them there.
const VISUAL = path.join(OUT, 'visual');
mkdirSync(path.join(VISUAL, 'lib'), { recursive: true });
emitAll(ROOT.endsWith('/') ? ROOT : `${ROOT}/`, path.join(VISUAL, 'lib'), ['workbench/embed.ts']);
for (const f of [...FILES, 'vscode/rofl.tmLanguage.json']) { mkdirSync(path.dirname(path.join(VISUAL, f)), { recursive: true }); cpSync(path.join(ROOT, f), path.join(VISUAL, f)); }
cpSync(path.join(ROOT, 'LICENSE'), path.join(VISUAL, 'LICENSE'));
writeFileSync(path.join(VISUAL, 'README.md'), guide('README-visual.md'));
writeFileSync(path.join(VISUAL, 'CUSTOMIZING.md'), guide('CUSTOMIZING.md').replace(/\]\(\.\.\//g, '](https://github.com/Disentinel/rofl/tree/main/').replace(/\]\(([A-Z]+\.md)/g, '](https://disentinel.github.io/rofl/guide/$1').replace(/\]\(pictures\//g, '](https://raw.githubusercontent.com/Disentinel/rofl/main/guide/pictures/'));
writeFileSync(path.join(VISUAL, 'package.json'), JSON.stringify({
  name: '@grafema/rofl-visual', version, description: 'ROFL notebooks drawn in a web page: mount(el, text), pictures and styles of your own', license: root.license, type: 'module',
  exports: { '.': './lib/embed.js' }, repository: root.repository, homepage: root.homepage, bugs: root.bugs,
}, null, 2) + '\n');

// the library's types (its JavaScript is the commands' own, above) and what the engine reads from its tree: domains/cs/software/code/js/js.files names the model from domains/cs/software/code/js/
execFileSync(process.execPath, [path.join(ROOT, 'node_modules/typescript/bin/tsc'), '-p', path.join(ROOT, 'tsconfig.build.json'), '--outDir', path.join(PKG, 'dist')], { stdio: 'inherit' });
for (const f of root.files.filter((f: string) => f !== 'dist/' && f !== 'README.md')) cpSync(path.join(ROOT, f), path.join(PKG, f), { recursive: true });
// every library of the tree whole: each .rofl, .rofl.md and list of its folder and its agent glossary/ but the scanners' sources (the tables a library
// keeps beside its list, as graph/effects/, are loaded by a path), and each file its list names, wherever it is
for (const lib of LIBRARIES) {
  for (const f of (readdirSync(path.join(ROOT, lib.dir), { recursive: true }) as string[]).filter((f) => !f.split(path.sep).includes('scanner') && (/\.(rofl|rofl\.md|files)$/.test(f) || f.startsWith(`glossary${path.sep}`)))) {
    mkdirSync(path.dirname(path.join(PKG, lib.dir, f)), { recursive: true });
    cpSync(path.join(ROOT, lib.dir, f), path.join(PKG, lib.dir, f));
  }
  for (const f of readFileSync(path.join(ROOT, lib.dir, lib.list), 'utf8').split('\n').map((l) => l.trim()).filter((l) => l && !l.startsWith('#'))) {
    const at = path.normalize(path.join(lib.dir, f));
    if (!existsSync(path.join(ROOT, at))) throw new Error(`${lib.dir}/${lib.list} names ${f}, which the tree does not hold`);
    mkdirSync(path.dirname(path.join(PKG, at)), { recursive: true });
    cpSync(path.join(ROOT, at), path.join(PKG, at));
  }
}
execFileSync('npm', ['pack', '--silent', '--pack-destination', OUT], { cwd: PKG, stdio: ['ignore', 'ignore', 'inherit'] });
execFileSync('npm', ['pack', '--silent', '--pack-destination', OUT], { cwd: VISUAL, stdio: ['ignore', 'ignore', 'inherit'] });
const packed = [`grafema-rofl-${version}.tgz`, `grafema-rofl-visual-${version}.tgz`];
for (const p of PLATFORMS) {
  const exe = `rofl${p.startsWith('win32') ? '.exe' : ''}`, own = p === `${process.platform}-${process.arch}`;
  const built = [path.join(ROOT, 'rust/target', `rofl-${p}`, exe), ...(own ? [path.join(ROOT, 'rust/target/release', exe)] : [])].find(existsSync);
  if (!built) continue;
  const dir = path.join(OUT, 'platform', p), [os, cpu] = p.split('-');
  mkdirSync(path.join(dir, 'bin'), { recursive: true });
  cpSync(built, path.join(dir, 'bin', exe));
  chmodSync(path.join(dir, 'bin', exe), 0o755);
  // the scanner `rofl scan` runs (domains/cs/software/code/js/scanner/cli.ts looks for it beside the engine), built for the same platform
  for (const [scan, from] of scanners(p, own)) {
    cpSync(from, path.join(dir, 'bin', scan));
    chmodSync(path.join(dir, 'bin', scan), 0o755);
  }
  cpSync(path.join(ROOT, 'LICENSE'), path.join(dir, 'LICENSE'));
  writeFileSync(path.join(dir, 'README.md'), `# @grafema/rofl-${p}\n\nThe ROFL engine for ${p}, installed by [@grafema/rofl](https://www.npmjs.com/package/@grafema/rofl), whose \`rofl\` command runs it.\n`);
  writeFileSync(path.join(dir, 'package.json'), JSON.stringify({
    name: `@grafema/rofl-${p}`, version, description: `The ROFL engine binary for ${p}; install @grafema/rofl`, license: root.license,
    os: [os], cpu: [cpu], files: ['bin/'], repository: root.repository, homepage: root.homepage,
  }, null, 2) + '\n');
  execFileSync('npm', ['pack', '--silent', '--pack-destination', OUT], { cwd: dir, stdio: ['ignore', 'ignore', 'inherit'] });
  packed.push(`grafema-rofl-${p}-${version}.tgz`);
}
for (const f of ['rofl.tmLanguage.json', 'datalog.tmLanguage.json', 'language-configuration.json', 'icon.png', 'file-light.png', 'file-dark.png', 'CHANGELOG.md']) cpSync(path.join(ROOT, 'vscode', f), path.join(VSIX, f));
for (const f of ['LICENSE', 'THIRD_PARTY_NOTICES']) cpSync(path.join(PKG, f), path.join(VSIX, f));
writeFileSync(path.join(VSIX, 'README.md'), guide('README-marketplace.md'));
// a Marketplace or npm page shows its images from GitHub: each names a file on the pushed branch it points at
for (const f of [path.join(VSIX, 'README.md'), path.join(PKG, 'README.md')]) for (const [, url] of readFileSync(f, 'utf8').matchAll(/!\[[^\]]*\]\(([^)\s]+)/g)) {
  const [, ref, file] = /^https:\/\/raw\.githubusercontent\.com\/Disentinel\/rofl\/([^/]+)\/(.+)$/.exec(url) ?? [];
  try { execFileSync('git', ['cat-file', '-e', `origin/${ref}:${file}`], { cwd: ROOT, stdio: 'ignore' }); } catch { throw new Error(`${path.relative(OUT, f)}: the image ${url} is no file of the repository's pushed branches`); }
}
// the notebook renderer, browser JS the extension's pictures are drawn with
buildRenderer(path.join(VSIX, 'rofl-nb/vscode/visual/out'));
if (TARGET) {
  const exe = `rofl${TARGET.startsWith('win32') ? '.exe' : ''}`;
  mkdirSync(path.join(VSIX, 'rofl-nb/bin'), { recursive: true });
  const built = [`rofl-${TARGET}`, 'release'].map((d) => path.join(ROOT, 'rust/target', d, exe)).find(existsSync)!;
  cpSync(built, path.join(VSIX, 'rofl-nb/bin', exe));
  for (const [scan, from] of scanners(TARGET, true)) cpSync(from, path.join(VSIX, 'rofl-nb/bin', scan));
}
writeFileSync(path.join(VSIX, 'main.js'), "exports.activate = async (ctx) => (await import('./rofl-nb/vscode/extension.js')).activate(ctx);\n");
const { type: _, devDependencies: __, ...manifest } = ext;
manifest.contributes.notebookRenderer = manifest.contributes.notebookRenderer.map((r: { entrypoint: string }) => ({ ...r, entrypoint: r.entrypoint.replace(/^\.\//, './rofl-nb/vscode/') }));
writeFileSync(path.join(VSIX, 'package.json'), JSON.stringify({ ...manifest, version,
  main: './main.js', files: ['main.js', 'rofl-nb', '*.tmLanguage.json', 'language-configuration.json', '*.png', 'CHANGELOG.md', 'LICENSE', 'THIRD_PARTY_NOTICES'], engines: { vscode: VSCODE } }, null, 2) + '\n');
execFileSync(path.join(ROOT, 'vscode/node_modules/.bin/vsce'), ['package', '--no-dependencies', ...(TARGET ? ['--target', TARGET] : []), '--out', path.join(OUT, vsix)], { cwd: VSIX, stdio: ['ignore', 'ignore', 'inherit'] });

for (const f of [...packed, vsix]) console.log(`dist/${f}: ${Math.round(readFileSync(path.join(OUT, f)).length / 1024)} KB`);
