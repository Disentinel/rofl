// The host facts of the JS scanner: the paths, which no AST can see.


/** What the host tells the module graph and a scanner cannot: the files and directories there are. A string a file
 *  holds is cut by the rules themselves (domains/cs/software/code/js/rules/js-modules.rofl), so it stays a fact of that file. */
export function hostFacts(paths: string[]): string[] {
  // quoted the way the scanner quotes: ROFL has five escapes, and JSON's `\u0000` for a control character refuses the whole batch
  const q = (x: string) => '"' + x.replace(/\\/g, '\\\\').replace(/"/g, '\\"') + '"', out: string[] = [], dirs = new Set(['.']);
  const dirOf = (p: string) => { const i = p.lastIndexOf('/'); return i < 0 ? '.' : p.slice(0, i); };
  for (const p of paths) for (let d = dirOf(p); d !== '.'; d = dirOf(d)) dirs.add(d);
  // the disk is a ledger of its own, [fs]: a directory, named by its path, has a file or a directory by its name
  const base = (p: string) => p.slice(p.lastIndexOf('/') + 1);
  for (const d of dirs) if (d !== '.') out.push(`has_dir[fs](${q(dirOf(d))}, ${q(base(d))}).`);
  for (const p of paths) out.push(`has_file[fs](${q(dirOf(p))}, ${q(base(p))}).`);
  return out;
}

/** What the manifests under the root say about bare specifiers, which no file of code can: a package's name and the
 *  files its `exports` (else `source`, `module`, `main`) name, a subpath without its leading `.` (`.` is "", `./x` is `/x`), and the `paths` of a tsconfig.json or jsconfig.json
 *  (with `extends` followed), and a package.json's `imports` (`#x`) with the package that holds each file. Every target is a path from the root, a `*` kept for the rules to fill
 *  (domains/cs/software/code/js/rules/js-modules.rofl, section 3c); a rank keeps the order the manifest wrote them in.
 *  A manifest above the root (`../package.json`) speaks for the root: `rofl scan src` reads what the package of src says.
 *  `above` is the path from the directory of such a manifest down to the root, by which its targets become paths from the root. */
export function manifestFacts(root: string, manifests: string[], read: (p: string) => string | undefined, files: string[] = [], above: (dir: string) => string = () => ''): string[] {
  const q = (x: string) => '"' + x.replace(/\\/g, '\\\\').replace(/"/g, '\\"') + '"', out: string[] = [];
  const norm = (p: string) => { const n = normalize(p); return n === '' ? '.' : n; };
  const dirOf = (p: string) => { const i = p.lastIndexOf('/'); return i < 0 ? '.' : p.slice(0, i); };
  const under = (d: string, t: string) => {
    const p = norm(d === '.' ? t : `${d}/${t}`), up = /^\.\.(?:\/\.\.)*(?=\/|$)/.exec(p)?.[0];
    if (up === undefined) return p;
    const down = above(up), rest = p.slice(up.length + 1);
    return rest === down ? '.' : down && rest.startsWith(`${down}/`) ? rest.slice(down.length + 1) : p;
  };
  const joined = (d: string, t: string) => norm(d === '.' ? t : `${d}/${t}`);
  const json = (p: string): any => { const t = read(p); if (t === undefined) return undefined;
    try { return JSON.parse(t); } catch { try { return JSON.parse(t.replace(/\/\*[\s\S]*?\*\/|(^|[^:"])\/\/.*$/gm, '$1').replace(/,(\s*[}\]])/g, '$1')); } catch { return undefined; } } };
  const configs = new Set<string>(), packages = new Set<string>(), imports = new Set<string>();
  // where a tsconfig says its files are built: `outDir`, and the folder they are built from, `rootDir`, else what `include` has in common
  const built: [string, string][] = [];
  for (const m of manifests) if (!m.endsWith('package.json')) {
    const c = json(m), o = c?.compilerOptions ?? {}, dir = dirOf(m);
    if (typeof o.outDir !== 'string') continue;
    const heads = (Array.isArray(c.include) ? c.include : ['']).filter((g: unknown) => typeof g === 'string')
      .map((g: string) => under(dir, /[*?]/.test(g) ? g.slice(0, g.search(/[*?]/)).replace(/[^/]*$/, '') : /\.\w+$/.test(g) ? dirOf(g) : g).split('/'));
    let n = 0;
    while (heads.length && heads.every((h: string[]) => n < h.length && h[n] === heads[0][n])) n++;
    const to = under(dir, o.outDir), from = typeof o.rootDir === 'string' ? under(dir, o.rootDir) : heads[0]?.slice(0, n).join('/') || dir;
    if (to === from || to === '.' || to.startsWith('..')) continue;
    built.push([to, from]);
    out.push(`built_dir[fs](${q(dirOf(to))}, ${q(to.slice(to.lastIndexOf('/') + 1))}, ${q(from)}).`);
    for (let d = dirOf(to); d !== '.' && d !== dir; d = dirOf(d)) out.push(`built_dir[fs](${q(dirOf(d))}, ${q(d.slice(d.lastIndexOf('/') + 1))}, ${q(d)}).`);
  }
  // a path a manifest names, and the source it is built from
  const both = (p: string) => [p, ...built.filter(([to]) => p.startsWith(`${to}/`)).map(([to, from]) => under(from, p.slice(to.length + 1)))];
  // ...and where no tsconfig says so and the built file is not in the scan (`dist/index.js` of a package esbuild bundles, an
  // `outDir` that a tsconfig.build.json holds), the source of the same path under the package's `src`, or under the package,
  // where there is one
  const stem = (p: string) => p.replace(/(\.d)?\.[mc]?[jt]sx?$/, ''), stems = new Set(files.flatMap((f) => [stem(f), stem(f).replace(/\/index$/, '')]));
  const there = (p: string) => (p.includes('*') ? files.some((f) => f.startsWith(p.slice(0, p.indexOf('*')))) : stems.has(stem(p)));
  const source = (dir: string, p: string) => {
    const own = dir === '.' ? p : p.startsWith(`${dir}/`) ? p.slice(dir.length + 1) : '', cut = own.indexOf('/');
    return cut < 0 ? undefined : [`src/${own.slice(cut + 1)}`, own.slice(cut + 1)].map((t) => joined(dir, t)).find(there);
  };
  for (const m of manifests) {
    // `real` is where the manifest stands, `dir` the directory of the scan it speaks for
    const real = dirOf(m), dir = real.startsWith('..') ? '.' : real, base = m.slice(m.lastIndexOf('/') + 1);
    if (base === 'package.json') {
      const pkg = json(m);
      packages.add(dir);
      // `imports`: the package's own `#` specifiers, for the files under it whether or not it has a name
      if (pkg?.imports && typeof pkg.imports === 'object') {
        let rank = 0;
        const leaves = (v: unknown, key: string) => {
          if (typeof v === 'string') out.push(`pkg_import[fs](${q(dir)}, ${q(key)}, ${rank++}, ${q(under(real, v))}).`);
          else if (Array.isArray(v)) for (const x of v) leaves(x, key);
          else if (v && typeof v === 'object') for (const x of Object.values(v)) leaves(x, key);
        };
        for (const [k, v] of Object.entries(pkg.imports)) if (k.startsWith('#')) leaves(v, k);
        imports.add(dir);
      }
      if (!pkg || typeof pkg.name !== 'string') continue;
      out.push(`pkg_name[fs](${q(dir)}, ${q(pkg.name)}).`);
      let rank = 0;
      const target = (sub: string, p: string) => out.push(`pkg_target[fs](${q(dir)}, ${q(sub.slice(1))}, ${rank++}, ${q(p)}).`);
      let entry: boolean | undefined;
      const leaves = (v: unknown, sub: string) => {
        if (typeof v === 'string') {
          const ps = both(under(real, v)), src = ps.some(there) ? undefined : source(dir, ps[0]);
          for (const p of src ? [...ps, src] : ps) target(sub, p);
          if (sub === '.') entry ||= src !== undefined || ps.some(there);
        }
        else if (Array.isArray(v)) for (const x of v) leaves(x, sub);
        else if (v && typeof v === 'object') for (const x of Object.values(v)) leaves(x, sub);
      };
      const ex = pkg.exports;
      if (ex && typeof ex === 'object' && !Array.isArray(ex) && Object.keys(ex).some((k) => k.startsWith('.')))
        for (const [k, v] of Object.entries(ex)) { if (k.startsWith('.')) leaves(v, k); }
      else if (ex !== undefined) leaves(ex, '.');
      else {
        for (const f of ['source', 'module', 'main']) if (typeof pkg[f] === 'string') leaves(pkg[f], '.');
        leaves('index', '.');
        leaves('*', './*');
      }
      // (a bundle of another name, `dist/bundle.mjs`: the package is entered at the index of its source)
      if (entry === false && there(joined(dir, 'src/index'))) target('.', joined(dir, 'src/index'));
    } else {
      // a tsconfig's own paths, else the ones it extends, each against the baseUrl of the file that wrote it
      let paths: Record<string, string[]> | undefined, base: string | undefined, at = m;
      for (let hop = 0; hop < 8 && at; hop++) {
        const c = json(at), o = c?.compilerOptions ?? {};
        if (base === undefined && typeof o.baseUrl === 'string') base = joined(dirOf(at), o.baseUrl);
        if (paths === undefined && o.paths && typeof o.paths === 'object') { paths = o.paths; base ??= dirOf(at); }
        const ext = typeof c?.extends === 'string' && c.extends.startsWith('.') ? joined(dirOf(at), c.extends) : undefined;
        at = ext && !ext.endsWith('.json') ? `${ext}.json` : ext as string;
      }
      out.push(`ts_config[fs](${q(dir)}).`);
      configs.add(dir);
      let rank = 0;
      for (const [pat, ts] of Object.entries(paths ?? {})) for (const t of Array.isArray(ts) ? ts : [])
        if (typeof t === 'string') out.push(`ts_path[fs](${q(dir)}, ${q(pat)}, ${rank++}, ${q(under(base ?? real, t))}).`);
      // a baseUrl alone names a module by its path from there, after every pattern
      if (base !== undefined) out.push(`ts_path[fs](${q(dir)}, "*", ${rank++}, ${q(under(base, '*'))}).`);
    }
  }
  // the tsconfig that holds a file: the deepest whose directory is above it; likewise its package, where that has `imports`
  const scope = (held: Set<string>, rel: string, kept = held) => { if (kept.size) for (const f of files) for (let d = dirOf(f); ; d = dirOf(d)) {
    if (held.has(d)) { if (kept.has(d)) out.push(`${rel}[fs](${q(f)}, ${q(d)}).`); break; }
    if (d === '.') break;
  } };
  scope(configs, 'ts_scope');
  scope(packages, 'pkg_scope', imports);
  return out;
}

function normalize(p: string): string {
  const out: string[] = [];
  for (const part of p.split('/')) {
    if (part === '' || part === '.') continue;
    if (part === '..' && out.length && out[out.length - 1] !== '..') out.pop();
    else out.push(part);
  }
  return out.join('/');
}
