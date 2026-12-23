// seen.ts — callgrind's record read against the tree of the same sources: which function called which, at which line.
import * as fs from 'node:fs';
import * as path from 'node:path';
import { execFileSync } from 'node:child_process';

type Fn = { id: string; file: string; from: number; to: number; name: string };

const bins = (log: string) => new Set(fs.readdirSync(log).flatMap((p) => /^cmd: *(\S+)/m.exec(fs.readFileSync(path.join(log, p), 'latin1').slice(0, 4000))?.[1] ?? []).filter((f) => fs.existsSync(f)));

export function seen(log: string, dir: string, tree: string) {
  // the functions of the sources, by file and line
  const file = new Map<string, string>(), line = new Map<string, number>(), last = new Map<string, number>(), nameOf = new Map<string, string>(), text = new Map<string, string>();
  for (const m of tree.matchAll(/^(?:node\[ast_rs\]\("([^"]+)", function_item, "([^"]+)"\)|(line|last)\[ast_rs\]\("([^"]+)", (\d+)\)|child\[ast_rs\]\("([^"]+)", name, 0, "([^"]+)"\)|attr\[ast_rs\]\("([^"]+)", text, "([^"]*)"\))\.$/gm)) {
    if (m[1]) file.set(m[1], m[2]);
    else if (m[3]) (m[3] === 'line' ? line : last).set(m[4], +m[5]);
    else if (m[6]) nameOf.set(m[6], m[7]);
    else text.set(m[8], m[9]);
  }
  const fns = new Map<string, Fn[]>(), byId = new Map<string, Fn>();
  for (const [id, f] of file) {
    const fn = { id, file: f, from: line.get(id)!, to: last.get(id) ?? line.get(id)!, name: text.get(nameOf.get(id)!) ?? '?' };
    byId.set(id, fn); (fns.get(f) ?? fns.set(f, []).get(f)!).push(fn);
  }
  const inner = (f: string, l: number) => fns.get(f)?.filter((x) => x.from <= l && l <= x.to).sort((a, b) => b.from - a.from || a.to - b.to)[0];

  const real = fs.realpathSync(dir) + '/', local = (f: string) => (f.startsWith(real) ? f.slice(real.length) : f.startsWith('/') ? undefined : f);
  const pairs = new Map<string, number>(), entered = new Set<string>(), dropped = new Set<string>();
  for (const p of fs.readdirSync(log)) {
    const ids = { f: new Map<string, string>(), n: new Map<string, string>() }, lines = new Map<string, Set<number>>(), calls: [string, number, string, number][] = [], goes = new Map<string, Set<string>>();
    const read = (k: 'f' | 'n', s: string) => { const m = /^(\(\d+\))(?: (.*))?$/.exec(s); if (!m) return s; if (m[2]) ids[k].set(m[1], m[2]); return ids[k].get(m[1]) ?? '?'; };
    let fl = '', fn = '', at = '', cfl = '', cfn = '', n = 0, l = 0;
    for (const s of fs.readFileSync(path.join(log, p), 'latin1').split('\n')) {
      if (/^[\d+*-]/.test(s)) {
        const w = s.split(' ', 1)[0];
        l = w === '*' ? l : w[0] === '+' ? l + +w.slice(1) : w[0] === '-' ? l - +w.slice(1) : +w;
        const key = fl + '\0' + fn;
        if (n) { (goes.get(key) ?? goes.set(key, new Set()).get(key)!).add(cfl + '\0' + cfn); if (at === fl) calls.push([key, l, cfl + '\0' + cfn, n]); n = 0; }
        else if (at === fl && l > 0) (lines.get(key) ?? lines.set(key, new Set()).get(key)!).add(l);
        continue;
      }
      const e = s.indexOf('='), k = s.slice(0, e), v = s.slice(e + 1);
      if (k === 'fl') fl = at = read('f', v);
      else if (k === 'fi' || k === 'fe') at = read('f', v);
      else if (k === 'fn') { fn = read('n', v); cfl = ''; }
      else if (k === 'cfi' || k === 'cfl') cfl = read('f', v);
      else if (k === 'cfn') cfn = read('n', v);
      else if (k === 'calls') { n = +v.split(' ')[0]; cfl ||= fl; }
      if (k !== 'calls' && k !== 'cfn' && k !== 'cfi' && k !== 'cfl' && k !== 'cob') cfl = '';
    }
    const which = new Map<string, Fn | undefined>();
    const own = (key: string) => {
      if (!which.has(key)) {
        // a line of it may be another's, written into it by the compiler: the function is the one of its name
        const [at, path] = key.split('\0'), f = local(at), all = f ? [...lines.get(key) ?? []].map((l) => inner(f, l)).filter((x) => x) : [];
        const name = path.replace(/(::\{+[^}]*\}+)+/g, '').replace(/::h[0-9a-f]{16}$/, '').replace(/(::)?<[^<>]*(<[^<>]*(<[^<>]*(<[^<>]*>[^<>]*)*>[^<>]*)*>[^<>]*)*>$/, '').split('::').pop();
        which.set(key, all.find((x) => x!.name === name) ?? all[0]);
      }
      return which.get(key);
    };
    for (const key of lines.keys()) { const f = own(key); if (f) entered.add(f.id); }
    // what the end of a scope runs: from the glue the compiler writes, through the library's own drops, to a `drop` of the sources
    const ends = new Map<string, Set<string>>();
    const glue = (key: string) => {
      if (!ends.has(key)) {
        const found = new Set<string>(), met = new Set([key]), todo = [key];
        while (todo.length) for (const b of goes.get(todo.pop()!) ?? []) {
          const g = own(b);
          if (g) { if (g.name === 'drop') found.add(g.id); }
          else if (!met.has(b)) { met.add(b); todo.push(b); }
        }
        ends.set(key, found);
      }
      return ends.get(key)!;
    };
    for (const [a, to] of goes) for (const b of to) {
      const f = /^core::(ptr::drop_in_place|ptr::drop_glue|mem::drop)/.test(b.split('\0')[1]) && own(a);
      if (f) for (const g of glue(b)) dropped.add(`"${f.id}", "${g}"`);
    }
    for (const [a, l, b, n] of calls) {
      const file = local(a.split('\0')[0]), f = (file && inner(file, l)) ?? own(a), g = own(b);
      // a closure entered is the function that holds it running on, which no call is written for
      if (!f || !g || /\{closure/.test(b.split('\0')[1])) continue;
      if (f === g && l === f.from) continue;                    // the shim `#[test]` starts its function by
      const k = `"${f.id}", ${l}, "${g.id}"`;
      pairs.set(k, (pairs.get(k) ?? 0) + n);
    }
  }
  // what the compiler wrote into the binaries that ran, run or not: which function calls which, for the types it made it for
  const built = new Set<string>();
  for (const bin of bins(log)) {
    const calls: [Fn, string, number, string][] = [], start = new Map<string, Fn | undefined>();
    let sym = '', f: Fn | undefined, file = '', l = 0, fresh = false;
    for (const s of execFileSync('objdump', ['-d', '-l', '--no-show-raw-insn', bin], { encoding: 'latin1', maxBuffer: 2 ** 31 - 1 }).split('\n')) {
      if (s[0] === '/') {
        const c = s.lastIndexOf(':'); file = s.slice(0, c); l = parseInt(s.slice(c + 1));
        if (fresh) { const at = local(file); f = at ? inner(at, l) : undefined; start.set(sym, f); fresh = false; }
      } else if (s[0] === ' ') {
        const m = f && /\tcall\s+[0-9a-f]+ <([^>+]+)>/.exec(s), at = m && local(file);
        if (m && at) calls.push([inner(at, l) ?? f!, sym, l, m[1]]);
      } else { const m = /^[0-9a-f]+ <(.+)>:$/.exec(s); if (m) { sym = m[1]; fresh = true; f = undefined; } }
    }
    for (const [f, , l, to] of calls) { const g = start.get(to); if (g && !/^_RNC|7b\$closure/.test(to) && !(f === g && l === f.from)) built.add(`"${f.id}", ${l}, "${g.id}"`); }
  }
  const facts = [...built].map((k) => `built[ran](${k}).\n`).join('') + [...pairs].map(([k, n]) => `run[ran](${k}, ${n}).\n`).join('') + [...dropped].map((k) => `dropped[ran](${k}).\n`).join('') + [...entered].map((f) => `entered[ran]("${f}").\n`).join('');
  const code = new Map<string, string[]>();
  const show = (id: string, l?: number) => {
    const f = byId.get(id); if (!f) return id;
    if (!l) return `${f.file}:${f.from} ${f.name}`;
    if (!code.has(f.file)) code.set(f.file, fs.readFileSync(path.join(dir, f.file), 'utf8').split('\n'));
    return l === undefined ? `${f.file}:${f.from} ${f.name}` : `${f.file}:${l} ${f.name}: ${code.get(f.file)![l - 1]?.trim().slice(0, 140)}`;
  };
  return { facts, show };
}
