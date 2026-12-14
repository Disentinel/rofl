// scanners/repo_map.ts — the tree as a map, for atlas/atlas.rofl.md: every tracked file, where it sits, how long it is, and what it uses.
//
//   file(P, R, D, L, N)  P a tracked file: R its first directory ("." at the root), D its second ("." where none), L its language, N its lines
//   uses(F, G, How)      F needs G: an import of TypeScript (scanners/loads.ts: value, type, thread, child), a Rust `mod` or `crate::` path (rust),
//                        a path written in a file that is not Markdown (names: package.json, a workflow, a script that spawns another),
//                        a `reads:` of a notebook (reads)
//   mentions(F, G)       a Markdown link from F to the tracked file G
//
// Regular expressions, as scanners/depends.ts reads; a name built at runtime is not seen. `--out F` writes the facts to F.
import * as fs from 'node:fs';
import * as path from 'node:path';
import { tracked } from './depends.ts';
import { scan as loads } from './loads.ts';

const ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname), '..');
const LANG: Record<string, string> = { '.ts': 'ts', '.js': 'ts', '.mjs': 'ts', '.rs': 'rust', '.rofl': 'rofl', '.md': 'md', '.json': 'data', '.toml': 'data', '.yml': 'data', '.yaml': 'data', '.py': 'python', '.html': 'web', '.css': 'web', '.sh': 'shell' };
const q = JSON.stringify;

const langOf = (f: string) => f.endsWith('.rofl.md') ? 'rofl' : LANG[path.extname(f)] ?? 'other';

export function scan(): string[] {
  const files = tracked().filter((f) => !f.includes('node_modules/') && fs.existsSync(path.join(ROOT, f)));
  const has = new Set(files), out: string[] = [];
  const text = (f: string) => fs.readFileSync(path.join(ROOT, f), 'utf8');
  for (const f of files) {
    const seg = f.split('/'), n = langOf(f) === 'other' ? 0 : text(f).split('\n').length;
    out.push(`file(${q(f)}, ${q(seg.length > 1 ? seg[0] : '.')}, ${q(seg.length > 2 ? seg[1] : '.')}, ${langOf(f)}, ${n}).`);
  }
  for (const l of loads()) { const m = /^loads\((".*?"), (".*?"), (\w+)\)\.$/.exec(l); if (m) out.push(`uses(${m[1]}, ${m[2]}, ${m[3]}).`); }
  const use = (f: string, g: string | undefined, how: string) => { if (g && has.has(g) && g !== f) out.push(`uses(${q(f)}, ${q(g)}, ${how}).`); };
  for (const f of files.filter((x) => x.endsWith('.rs'))) {
    const src = f.slice(0, f.indexOf('/src/') + 5), dir = f.endsWith('/mod.rs') || f.endsWith('/main.rs') || f.endsWith('/lib.rs') ? path.dirname(f) : f.slice(0, -3);
    if (!f.includes('/src/')) continue;
    const mod = (base: string, name: string) => [`${base}/${name}.rs`, `${base}/${name}/mod.rs`].find((p) => has.has(p));
    const code = text(f);
    for (const m of code.matchAll(/^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;/gm)) use(f, mod(dir, m[1]), 'rust');
    for (const m of code.matchAll(/\bcrate::(\w+)/g)) use(f, mod(src.slice(0, -1), m[1]), 'rust');
  }
  for (const f of files.filter((x) => x.endsWith('.md'))) {
    const code = text(f), front = /^---\n([\s\S]*?)\n---/.exec(code)?.[1] ?? '';
    for (const m of front.matchAll(/^\s*-\s*(?:rofl:)?(\S+\.rofl(?:\.md)?)\s*$/gm)) use(f, m[1].startsWith('visual/') || m[1].startsWith('rules/') ? m[1] : path.normalize(path.join(path.dirname(f), m[1])), 'reads');
    const linked = new Set<string>();
    for (const m of code.matchAll(/\]\(([^)#\s]+)(?:#[^)]*)?\)/g)) {
      if (/^[a-z]+:/.test(m[1])) continue;
      const g = path.normalize(path.join(path.dirname(f), m[1]));
      if (has.has(g) && g !== f && !linked.has(g)) { linked.add(g); out.push(`mentions(${q(f)}, ${q(g)}).`); }
    }
  }
  for (const f of files.filter((x) => !x.endsWith('.md') && langOf(x) !== 'other')) {
    for (const m of text(f).matchAll(/[\w@.\/-]+\.(?:ts|js|mjs|rs|py|sh)\b/g)) {
      const p = m[0].replace(/^\.\//, '');
      use(f, has.has(p) ? p : path.normalize(path.join(path.dirname(f), p)), 'names');
    }
  }
  return [...new Set(out)].sort();
}

if (process.argv[1] && path.basename(process.argv[1]) === 'repo_map.ts') {
  const facts = scan().join('\n') + '\n', oi = process.argv.indexOf('--out');
  if (oi >= 0) fs.writeFileSync(process.argv[oi + 1], facts); else process.stdout.write(facts);
}
