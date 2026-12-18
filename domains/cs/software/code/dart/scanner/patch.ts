// patch.ts — THE LIBRARIES AS THE VM'S COMPILER SEES THEM: each library of sdk/lib with its patches applied
// (sdk/lib/libraries.yaml, vm_common). A patch file is a part of the library it patches; a `@patch class X { .. }`
// gives its members to the library's own class X, in place of the `external` declarations they patch; a top-level
// `@patch` function replaces the library's `external` one. What is left of a patch file (the VM's own classes and
// functions) stays a part of the library. patched(sdk, libs) answers each file of the corpus, by its path, and its text.
import * as fs from 'node:fs';
import * as path from 'node:path';

// THE TEXT, its strings and comments skipped: the index past the brace, bracket or parenthesis that closes the one at i
const skipStr = (t: string, i: number): number => {
  let raw = false;
  if (t[i] === 'r') { raw = true; i++; }
  const q = t[i];
  const triple = t.startsWith(q.repeat(3), i);
  const end = triple ? q.repeat(3) : q;
  i += end.length;
  while (i < t.length && !t.startsWith(end, i)) {
    if (!raw && t[i] === '\\') i += 2;
    else if (!raw && t.startsWith('${', i)) i = close(t, i + 1);
    else i++;
  }
  return i + end.length;
};
const skipComment = (t: string, i: number) => t.startsWith('//', i) ? (t.indexOf('\n', i) + 1 || t.length) : t.indexOf('*/', i + 2) + 2;
const isStr = (t: string, i: number) => t[i] === '"' || t[i] === "'" || (t[i] === 'r' && (t[i + 1] === '"' || t[i + 1] === "'") && !/\w/.test(t[i - 1] ?? ''));
export const close = (t: string, i: number): number => {
  let depth = 0;
  while (i < t.length) {
    if (t.startsWith('//', i) || t.startsWith('/*', i)) { i = skipComment(t, i); continue; }
    if (isStr(t, i)) { i = skipStr(t, i); continue; }
    const c = t[i];
    if (c === '{' || c === '(' || c === '[') depth++;
    else if (c === '}' || c === ')' || c === ']') { depth--; if (depth === 0) return i + 1; }
    i++;
  }
  return t.length;
};
// the members of a body (the text between its braces) at its own depth: each ends at a `;`, or at a block's closing brace
// that nothing continues (`=> x;` and `= {..};` end at their `;`)
const members = (b: string): [number, number][] => {
  const out: [number, number][] = [];
  let start = 0, i = 0;
  while (i < b.length) {
    if (b.startsWith('//', i) || b.startsWith('/*', i)) { i = skipComment(b, i); continue; }
    if (isStr(b, i)) { i = skipStr(b, i); continue; }
    const c = b[i];
    if (c === '(' || c === '[') { i = close(b, i); continue; }
    if (c === '{') {
      i = close(b, i);
      const rest = b.slice(i).replace(/^(\s|\/\/[^\n]*\n|\/\*[\s\S]*?\*\/)*/, '');
      if (!/^[;,).?\]]/.test(rest)) { out.push([start, i]); start = i; }
      continue;
    }
    if (c === ';') { out.push([start, i + 1]); start = i + 1; }
    i++;
  }
  return out;
};
// a member's key: `get x`, `set x`, or the name it is declared by before its parameters (`DateTime._now`, `_open`)
const bare = (m: string) => m.replace(/\/\/[^\n]*|\/\*[\s\S]*?\*\//g, ' ').replace(/@\w+(\.\w+)*(\s*\((?:[^()]|\([^()]*\))*\))?/g, ' ');
const key = (m: string): string | undefined => {
  const s = bare(m);
  const g = /\b(get|set)\s+(\w+)/.exec(s.split(/[({;=]/)[0] + '(');
  if (g) return `${g[1]} ${g[2]}`;
  const op = /\boperator\s*([^\s(]+)\s*\(/.exec(s);
  if (op) return `operator ${op[1]}`;
  return /([\w$.]+)\s*(<[^()]*>)?\s*\(/.exec(s)?.[1];
};
const isPatch = (m: string) => /^\s*(\/\/[^\n]*\n\s*|\/\*[\s\S]*?\*\/\s*)*(@pragma\([^)]*\)\s*)*@patch\b/.test(m) || /@patch\b/.test(m.split(/[({;=]/)[0]);
const isExternal = (m: string) => /\bexternal\b/.test(bare(m).split(/[({;=]/)[0]);
const declHead = /\b(class|mixin|extension\s+type|extension)\s+(\w+)/;

// THE LIBRARIES: their files (the main one and its parts) and their patch files (and theirs), from libraries.yaml
const libraries = (sdk: string, names: string[]) => {
  const yaml = fs.readFileSync(path.join(sdk, 'sdk/lib/libraries.yaml'), 'utf8');
  const vm = yaml.slice(yaml.indexOf('\nvm_common:'), yaml.indexOf('\nvm:'));
  const out = new Map<string, { main: string; patches: string[] }>();
  for (const m of vm.matchAll(/\n    (\w+):\n      uri: "([^"]+)"(\n      patches:(\s*"[^"]+"|(\n        - "?[^"\n]+"?)+))?/g)) {
    const name = m[1].replace(/^_/, '');
    if (!names.includes(name) && !names.includes(m[1])) continue;
    const patches = [...(m[4] ?? '').matchAll(/"?([\w/]+\.dart)"?/g)].map(x => path.join('sdk/lib', x[1]));
    out.set(m[1], { main: path.join('sdk/lib', m[2]), patches });
  }
  return out;
};
const parts = (sdk: string, f: string): string[] => {
  const t = fs.readFileSync(path.join(sdk, f), 'utf8');
  return [f, ...[...t.matchAll(/^part\s+["']([^"']+)["']\s*;/gm)].flatMap(m => parts(sdk, path.join(path.dirname(f), m[1])))];
};

export const patched = (sdk: string, names: string[]) => {
  const files = new Map<string, string>();
  const uses = new Map<string, Set<string>>();
  const mains = new Map<string, string>();
  for (const [lib, { main, patches }] of libraries(sdk, names)) {
    const own = parts(sdk, main);
    const text = new Map(own.map(f => [f, fs.readFileSync(path.join(sdk, f), 'utf8')]));
    const dir = path.dirname(main);
    // the patch files become parts of the library: their own directives go, `part of` the library's main file comes
    const pfiles = [...new Set(patches.flatMap(p => parts(sdk, p)))];
    // the libraries it imports (the main file's, its patches'), dart:core always: every file of the library reads them
    const imports = new Set(['core']);
    for (const f of [main, ...patches]) for (const m of fs.readFileSync(path.join(sdk, f), 'utf8').matchAll(/^import\s+["']dart:(\w+)["'](\s+as\s+\w+)?/gm))
      imports.add(m[1].replace(/^_/, '') + (m[2] ?? ''));
    uses.set(lib.replace(/^_/, ''), imports);
    const ptext = new Map(pfiles.map(f => [f, fs.readFileSync(path.join(sdk, f), 'utf8')
      .replace(/^(import|export|part|library)\b[^;]*;/gm, m => m.replace(/[^\n]/g, ''))]));
    // what each patch gives: the members of a patched class, and the patched top-level functions
    const classGives = new Map<string, string[]>();
    const topGives = new Set<string>();
    const held = new Map<string, string>();
    for (const [f, t0] of ptext) {
      let t = t0;
      for (const [a, b] of members(t).reverse()) {
        const m = t.slice(a, b);
        if (!isPatch(m)) continue;
        const h = declHead.exec(bare(m).split('{')[0]);
        if (h && m.includes('{')) {
          const open = m.indexOf('{', h.index);
          const body = m.slice(open + 1, close(m, open) - 1);
          const gives = members(body).map(([x, y]) => body.slice(x, y).replace(/@patch\b/g, ''));
          classGives.set(h[2], [...(classGives.get(h[2]) ?? []), ...gives]);
          t = t.slice(0, a) + `\u0000${h[2]}\u0000` + m.replace(/[^\n]/g, '') + t.slice(b);
          held.set(h[2], m);
        } else {
          const k = key(m);
          if (k) topGives.add(k);
          t = t.slice(0, a) + m.replace(/@patch\b/, '') + t.slice(b);
        }
      }
      ptext.set(f, t);
    }
    // the library's own: a patched class takes the patch's members in place of its `external` ones; a patched `external`
    // function at the top goes
    for (const [f, t0] of text) {
      let t = t0;
      for (const [a, b] of members(t).reverse()) {
        const m = t.slice(a, b);
        const h = declHead.exec(bare(m).split('{')[0]);
        if (h && classGives.has(h[2]) && m.includes('{')) {
          const gives = classGives.get(h[2])!;
          classGives.delete(h[2]);
          const keys = new Set(gives.map(key).filter(Boolean));
          const open = m.indexOf('{', h.index);
          const end = close(m, open) - 1;
          let body = m.slice(open + 1, end);
          for (const [x, y] of members(body).reverse()) {
            const mm = body.slice(x, y);
            if (isExternal(mm) && keys.has(key(mm))) body = body.slice(0, x) + mm.replace(/[^\n]/g, '') + body.slice(y);
          }
          t = t.slice(0, a) + m.slice(0, open + 1) + body + '\n' + gives.join('\n') + '\n' + m.slice(end) + t.slice(b);
        } else if (!h && isExternal(m) && topGives.has(key(m) ?? '')) {
          t = t.slice(0, a) + m.replace(/[^\n]/g, '') + t.slice(b);
        }
      }
      files.set(path.join(lib.replace(/^_/, ''), path.relative(dir, f)), t);
    }
    // a patched class the library does not declare (a patch of a class another patch declares) stays as it was
    const mainName = path.basename(main);
    mains.set(lib.replace(/^_/, ''), mainName);
    for (const [f, t] of ptext) ptext.set(f, t.replace(/\u0000(\w+)\u0000\n*/g, (w, n: string) =>
      classGives.has(n) ? held.get(n)!.replace(/@patch\b/g, '') : w.replace(/\u0000\w+\u0000/, '')));
    for (const [f, t] of ptext)
      files.set(path.join(lib.replace(/^_/, ''), 'patch', path.basename(f)), `part of "../${mainName}";\n` + t);
  }
  // `import "dart:io"` is the corpus's own library: written as its path from each file, in every file of the library
  for (const [f, t] of files) {
    const lib = f.split('/')[0];
    const lines = [...uses.get(lib)!].map(u => /^(\w+)(.*)$/.exec(u)!).filter(([, n]) => mains.has(n) && n !== lib)
      .map(([, n, as]) => `import "${path.relative(path.dirname(f), path.join(n, mains.get(n)!))}"${as};`);
    // and a part is of its library by the main file's path (`part of "dart:io";` names it by its URI)
    const own = path.relative(path.dirname(f), path.join(lib, mains.get(lib)!));
    files.set(f, t.replace(/^part of\s+[^;]*;/m, `part of "${own}";`)
      .replace(/^/, `${lines.join(' ')}\n`));
  }
  return files;
};
