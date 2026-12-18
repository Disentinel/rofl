// pages.ts — THE PAGES OF @react's ORACLE: each SRC/<page>.jsx bundled with React into OUT/<page>.html, the bundle
// inline, so that ../../html/scanner/chromium.ts opens them as it opens @html's pages and records what each element did.
// Run from a directory where react, react-dom (the release facts/react-dom-surface.rofl was read from) and esbuild are
// installed:
//
//   node --experimental-strip-types pages.ts SRC OUT
import { mkdirSync, readdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { createRequire } from 'node:module';

const need = createRequire(join(process.cwd(), 'package.json'));
const esbuild = need('esbuild');
const [src, out] = process.argv.slice(2).map((p) => resolve(p));
mkdirSync(out, { recursive: true });
for (const f of readdirSync(src).filter((f) => f.endsWith('.jsx'))) {
  const r = await esbuild.build({
    entryPoints: [join(src, f)], bundle: true, write: false, minify: true, format: 'iife', jsx: 'automatic',
    define: { 'process.env.NODE_ENV': '"production"' }, nodePaths: [join(process.cwd(), 'node_modules')],
  });
  const js = r.outputFiles[0].text.replace(/<\/script/g, '<\\/script');
  writeFileSync(join(out, f.replace(/\.jsx$/, '.html')), `<!doctype html><html><head><meta charset="utf-8"></head><body><div id="root"></div><script>${js}</script></body></html>\n`);
}
