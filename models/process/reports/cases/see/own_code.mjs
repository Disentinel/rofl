// real(ENTRY, keep): a file of the project itself, bundled; a module `keep` does not match is an empty stand-in.
//   AT=~/clones node NAME.mjs      AT holds the clones, each by the name of its repository
export const AT = process.env.AT ?? ".";
import * as esbuild from "esbuild"; import { pathToFileURL } from "node:url"; import path from "node:path"; import { createRequire } from "node:module";
export async function real(entry, keep, stand = {}) {
  globalThis.__stand = stand; const out = path.resolve("out", entry.replace(/\W/g, "_") + ".cjs");
  await esbuild.build({ entryPoints: [entry], bundle: true, platform: "node", define: { "import.meta.env": "process.env" }, format: "cjs", outfile: out, logLevel: "error", tsconfigRaw: "{}",
    plugins: [{ name: "s", setup(b) {
      b.onResolve({ filter: /.*/ }, a => { if (a.kind === "entry-point" || a.path.startsWith("node:") ) return;
        if (stand[a.path]) return { path: a.path, namespace: "stand" };
        if (keep.some(k => k.test(a.path))) return a.path.startsWith(".") ? undefined : { path: a.path, external: true };
        return { path: a.path, namespace: "none" }; });
      b.onLoad({ filter: /.*/, namespace: "stand" }, a => ({ contents: `module.exports = globalThis.__stand[${JSON.stringify(a.path)}]`, loader: "js" }));
      b.onLoad({ filter: /.*/, namespace: "none" }, () => ({ contents: `const p = () => new Proxy(function(){}, { get: (t,k) => k === "__esModule" ? undefined : k === Symbol.toPrimitive ? () => "" : k === "then" ? undefined : k === "prototype" ? t.prototype : p(), apply: () => p(), construct: () => p() }); module.exports = p();`, loader: "js" }));
    } }] });
  return createRequire(import.meta.url)(out);
}
