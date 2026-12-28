// seen.ts — callgrind's record read against the tree of the same sources: which function called which, at which line.
import * as fs from 'node:fs';
import * as path from 'node:path';
import { execFileSync } from 'node:child_process';

type Fn = { id: string; file: string; from: number; to: number; name: string; of?: string; by?: string; tr?: string; home?: string; within?: string; self?: string };

// the binaries that ran, there still or read once already
// a script the run started has no code of the compiler in it
const compiled = (f: string) => { const h = Buffer.alloc(4), d = fs.openSync(f, 'r'); fs.readSync(d, h, 0, 4, 0); fs.closeSync(d); return h.toString('latin1') === '\x7fELF'; };
export const bins = (log: string) => new Set(fs.readdirSync(log).flatMap((p) => /^cmd: *(\S+)/m.exec(fs.readFileSync(path.join(log, p), 'latin1').slice(0, 4000))?.[1] ?? []).filter((f) => (fs.existsSync(f) ? compiled(f) : fs.existsSync(path.join(log, '../asm', path.basename(f))))));

export function seen(log: string, dir: string, tree: string) {
  // the functions of the sources, by file and line
  const file = new Map<string, string>(), line = new Map<string, number>(), last = new Map<string, number>(), nameOf = new Map<string, string>(), text = new Map<string, string>();
  for (const m of tree.matchAll(/^(?:node\[ast_rs\]\("([^"]+)", function_item, "([^"]+)"\)|(line|last)\[ast_rs\]\("([^"]+)", (\d+)\)|child\[ast_rs\]\("([^"]+)", name, 0, "([^"]+)"\)|attr\[ast_rs\]\("([^"]+)", text, "([^"]*)"\))\.$/gm)) {
    if (m[1]) file.set(m[1], m[2]);
    else if (m[3]) (m[3] === 'line' ? line : last).set(m[4], +m[5]);
    else if (m[6]) nameOf.set(m[6], m[7]);
    else text.set(m[8], m[9]);
  }
  const code = new Map<string, string[]>();
  const source = (f: string, l: number, to = l) => {
    if (!code.has(f)) code.set(f, fs.readFileSync(path.join(dir, f), 'utf8').split('\n'));
    return code.get(f)!.slice(l - 1, to).join('\n').trim();
  };
  const fns = new Map<string, Fn[]>(), byId = new Map<string, Fn>();
  for (const [id, f] of file) {
    const fn = { id, file: f, from: line.get(id)!, to: last.get(id) ?? line.get(id)!, name: text.get(nameOf.get(id)!)?.replace("r#", "") ?? '?' };
    byId.set(id, fn);
    // one a macro of another package wrote stands at the call and is no function of these lines
    if (source(f, fn.from, fn.to).match(/\w+/g)?.includes(fn.name)) (fns.get(f) ?? fns.set(f, []).get(f)!).push(fn);
  }
  // a function a macro wrote has, to the compiler, the lines of the macro's body, the same for each call of the macro: `of` is the type it is written for
  const macros: [string, number, number][] = [], up = new Map<string, string>(), typeOf = new Map<string, string>(), traitOf = new Map<string, string>(), argsOf = new Map<string, string>(), usual = new Map<string, string>(), kids = new Map<string, string[]>();
  for (const m of tree.matchAll(/^(?:child\[ast_rs\]\("([^"]+)", (\w+), \d+, "([^"]+)"\)|node\[ast_rs\]\("([^"]+)", macro_definition, "([^"]+)"\))\.$/gm)) {
    if (m[4]) macros.push([m[5], line.get(m[4])!, last.get(m[4]) ?? line.get(m[4])!]);
    else { up.set(m[3], m[1]); (kids.get(m[1]) ?? kids.set(m[1], []).get(m[1])!).push(m[3]); if (m[2] === 'type') typeOf.set(m[1], m[3]); if (m[2] === 'trait') traitOf.set(m[1], m[3]); if (m[2] === 'type_arguments') argsOf.set(m[1], m[3]); if (m[2] === 'default_type') usual.set(m[1], m[3]); }
  }
  // the type an impl is for, in one word, as the tree writes it and as a symbol does: `Rc<T>` is Rc, `(A, B)` is (2, `&mut T` is &mut T
  const kind = new Map<string, string>(), under = new Map<string, number>();
  for (const [, id, k] of tree.matchAll(/^node\[ast_rs\]\("([^"]+)", (tuple_type|reference_type|pointer_type|array_type|mutable_specifier), /gm)) kind.set(id, k);
  const mut = new Set([...kind].filter(([, k]) => k === 'mutable_specifier').map(([id]) => up.get(id)));
  for (const c of up.values()) if (kind.has(c)) under.set(c, (under.get(c) ?? 0) + 1);
  const word = (id: string | undefined): string | undefined => id && (kind.get(id) === 'reference_type' ? `&${mut.has(id) ? 'mut ' : ''}${word(typeOf.get(id)) ?? ''}` : kind.get(id) === 'pointer_type' ? '*' : kind.get(id) === 'array_type' ? '[' : kind.has(id) ? `(${under.get(id) ?? 0}` : text.get(id) ?? word(typeOf.get(id)));
  const impls = new Set([...tree.matchAll(/^node\[ast_rs\]\("([^"]+)", (?:impl|trait)_item, /gm)].map((m) => m[1]));
  // and what it is given to the trait: `Index<StateID>`
  const life = new Set([...tree.matchAll(/^node\[ast_rs\]\("([^"]+)", lifetime, /gm)].map((m) => m[1]));
  const words = (id: string | undefined): string => (id && !life.has(id) ? text.get(id) ?? (kids.get(id) ?? []).map(words).join(' ') : ''), lent = (id: string | undefined): string => (id && !life.has(id) ? (kind.get(id) === 'reference_type' ? '& ' : '') + (text.get(id) ?? (kids.get(id) ?? []).map(lent).join(' ')) : '');
  const byWord = (sym: string) => (/ as [\w:]+<(.*)>>::\w+(::h[0-9a-f]{16})?$/.exec(sym.replace(/\[[0-9a-f]{16}\]/g, ''))?.[1] ?? '').replace(/\w+::/g, '').match(/&|\w+/g)?.join(' ') ?? '';
  // the type written whole, `Reg u8` of `<bits::Reg<u8>>::new`; `Reg` alone is of what its parameter is by default
  const wholeWord = (sym: string) => {
    const t = (/^<(.*?)>+(?: as .*)?::\w+(?:<.*)?$/.exec(sym)?.[1] ?? '').replace(/ as .*/, '').replace(/\[[0-9a-f]{16}\]/g, '').replace(/\w+::/g, '').match(/\w+/g) ?? [];
    return (t.length === 1 ? [t[0], ...byDefault.get(t[0]) ?? []] : t).join(' ');
  };
  const byDefault = new Map<string, string[]>();
  for (const [p, d] of usual) { const of = text.get(nameOf.get(up.get(up.get(p)!)!) ?? ''); if (of) byDefault.set(of, [...byDefault.get(of) ?? [], words(d)]); }
  const selfWord = (sym: string) => {
    if (sym[0] !== '<') return '';
    let d = 0, commas = 0, i = 1;
    for (; i < sym.length && !(d === 0 && (sym[i] === '>' || sym.startsWith(' as ', i))); i++) {
      if ('<([{'.includes(sym[i])) d++; else if (')]}'.includes(sym[i]) || (sym[i] === '>' && sym[i - 1] !== '-')) d--; else if (sym[i] === ',' && d === 1) commas++;
    }
    const ref = /^(&(mut )?)*/.exec(sym.slice(1, i))![0], t = sym.slice(1 + ref.length, i);
    return ref + ('*['.includes(t[0]) ? t[0] : t[0] === '(' ? `(${commas + (/,\)$/.test(t) || t === '()' ? 0 : 1)}` : t.replace(/<.*/, '').split('::').pop()!);
  };
  const implOf = (id: string) => { let impl = up.get(id)!; while (up.has(impl) && !impls.has(impl)) impl = up.get(impl)!; return impl; };
  const givenTo = (impl: string) => lent(argsOf.get(traitOf.get(impl) ?? '')).split(' ').map((w) => w.split('::').pop()).join(' ').trim();
  // the trait an impl is of, by its last word: `visit::EdgeIndexable`, `From<T>`
  const traitName = (impl: string) => { const n = traitOf.get(impl), t = typeOf.get(n ?? '') ?? n; return t && (text.get(t) ?? text.get(nameOf.get(t) ?? '')); };
  // a function declared in another's body is of no impl
  for (const fn of byId.values()) { const over = up.get(up.get(fn.id)!); if (over && impls.has(over)) { fn.by = givenTo(over); fn.tr = traitName(over); } else fn.by = ''; }
  // the function or the module it is declared in: a macro called in thirty tests writes one `Inner` into each
  const mods = new Set([...tree.matchAll(/^node\[ast_rs\]\("([^"]+)", mod_item,/gm)].map((m) => m[1]));
  for (const fn of byId.values()) { let p = up.get(fn.id); while (p && !byId.has(p) && !mods.has(p)) p = up.get(p); if (p) fn.within = byId.get(p)?.name ?? text.get(nameOf.get(p) ?? ''); }
  for (const [, id, f, from, to] of tree.matchAll(/^written\[ast_rs\]\("([^"]+)", "([^"]+)", (\d+), (\d+)\)\.$/gm)) {
    const fn = byId.get(id); if (!fn) continue;
    const impl = implOf(id);
    (fns.get(f) ?? fns.set(f, []).get(f)!).push({ ...fn, home: fn.file.replace(/^(src|tests)\//, '').replace(/(\/mod|\/?lib)?\.rs$/, '').replace(/\//g, '::'), file: f, from: +from, to: +to, of: word(typeOf.get(impl)) ?? '', self: (words(typeOf.get(impl)).match(/\w+/g) ?? []).join(' '), by: givenTo(impl), tr: traitName(impl) });
  }
  const inners = (f: string, l: number) => { const all = fns.get(f)?.filter((x) => x.from <= l && l <= x.to).sort((a, b) => b.from - a.from || a.to - b.to) ?? []; return all.filter((x) => x.from === all[0].from && x.to === all[0].to); };
  const inner = (f: string, l: number, sym: string) => { const all = inners(f, l); return all.length < 2 ? all[0] : named(all, sym); };
  // `AtomicU8` is `Atomic<u8>` to the compiler, and `_` the constant a macro of another package writes its items into
  const plainly = (sym: string) => sym.replace(/\bAtomic<(\w)(\w*)>/g, (_, a, b) => `Atomic${a.toUpperCase()}${b}`).replace(/::_(?=::)/g, '');
  const named = (every: Fn[], symbol: string) => { const whole = plainly(symbol); const at = every.filter((x) => x.within && whole.includes(`::${x.within}::`)), some = at.length ? at : /-\d+\.\d/.test(every[0].file) ? every.filter((x) => !x.within) : every, sym = whole.replace(/(>::\w+)::<.*>$/, '$1'), tr = / as (?:\w+(?:\[[0-9a-f]{16}\])?::)*(\w+)(?:<.*>)?>::\w+(?:::h[0-9a-f]{16})?$/.exec(sym)?.[1], ofTr = some.filter((x) => tr && x.tr === tr), all = ofTr.length ? ofTr : some; const w = selfWord(sym), by = byWord(sym), byName = all.filter((x) => new RegExp(`(^|::)${x.name}(::|<|$)`).test(sym)), same = all.filter((x) => x.by === by), of = same.length ? byName.filter((x) => same.includes(x)) : byName; const ref = /^(&mut |&)?/.exec(w)![0], open = (x: Fn) => /^(&mut |&)?[A-Z]\d?$/.test(x.of!);
    // two types of one name are told apart by the module
    const there = of.filter((x) => x.of === w && x.home && sym.replace(/\[[0-9a-f]{16}\]/g, '').includes(`${x.home}::${w}`)), full = wholeWord(sym);
    return (full && (there.length ? there : of).find((x) => x.of === w && x.self === full)) || (there[0] ?? of.find((x) => x.of === w) ?? of.find((x) => !x.of) ?? of.find((x) => open(x) && x.of!.startsWith(ref) && (ref || x.of![0] !== '&')) ?? of.find(open) ?? of[0]); };
  const inMacro = (f: string | undefined, l: number) => macros.some(([g, a, b]) => g === f && a <= l && l <= b);

  // `f::{closure#0}` is a closure, `f::<g::{closure#0}>` a function that was handed one
  const isClosure = (key: string) => /\{closure(#\d+)?\}('\d+)?$/.test(key);
  const real = fs.realpathSync(dir) + '/', local = (f: string) => (f.startsWith(real) ? f.slice(real.length) : /\/registry\/src\/[^/]+\/(.*)/.exec(f)?.[1] ?? (f.startsWith('/') ? undefined : f));
  const pairs = new Map<string, number>(), entered = new Set<string>(), dropped = new Set<string>(), through = new Set<string>();
  for (const p of fs.readdirSync(log)) {
    const ids = { f: new Map<string, string>(), n: new Map<string, string>() }, lines = new Map<string, Set<number>>(), calls: [string, number, string, number, string][] = [], goes = new Map<string, Set<string>>();
    const read = (k: 'f' | 'n', s: string) => { const m = /^(\(\d+\))(?: (.*))?$/.exec(s); if (!m) return s; if (m[2]) ids[k].set(m[1], m[2]); return ids[k].get(m[1]) ?? '?'; };
    let fl = '', fn = '', at = '', cfl = '', cfn = '', n = 0, l = 0;
    for (const s of fs.readFileSync(path.join(log, p), 'latin1').split('\n')) {
      if (/^[\d+*-]/.test(s)) {
        const w = s.split(' ', 1)[0];
        l = w === '*' ? l : w[0] === '+' ? l + +w.slice(1) : w[0] === '-' ? l - +w.slice(1) : +w;
        const key = fl + '\0' + fn;
        if (n) { (goes.get(key) ?? goes.set(key, new Set()).get(key)!).add(cfl + '\0' + cfn); if (at === fl || inMacro(local(at), l)) calls.push([key, l, cfl + '\0' + cfn, n, at]); n = 0; cfl = ''; }
        else if ((at === fl || inMacro(local(at), l)) && l > 0) (lines.get(key) ?? lines.set(key, new Set()).get(key)!).add(l);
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
    // two calls of `bitflags!` in one file write two `InternalBitFlags` that the compiler names alike
    const alike = new Map<string, Fn[]>(), lineOf = (x: Fn) => byId.get(x.id)?.from;
    const near = (key: string, f: Fn) => { const g = own(key); return g && ((alike.get(key) ?? []).find((x) => lineOf(x) === lineOf(f)) ?? g); };
    const own = (key: string) => {
      if (!which.has(key)) {
        // a line of it may be another's, written into it by the compiler: the function is the one of its name;
        // what a derive wrote for a type declared in a function stands at that function's lines and is code of no source
        const [at, path] = key.replace(/'\d+$/, '').split('\0'), f = local(at), all = f ? [...lines.get(key) ?? []].flatMap((l) => inners(f, l)) : [];
        const name = path.replace(/(::\{+[^}]*\}+)+/g, '').replace(/::h[0-9a-f]{16}$/, '').replace(/(::)?<[^<>]*(<[^<>]*(<[^<>]*(<[^<>]*>[^<>]*)*>[^<>]*)*>[^<>]*)*>$/, '').split('::').pop();
        // `forward!(bool map)` writes every function from one line of the macro on, and to the compiler each ends where its own arguments do
        const same = all.filter((x) => x.name === name), some = same.length || !f ? same : (fns.get(f) ?? []).filter((x) => x.name === name && all.some((y) => y.from === x.from));
        which.set(key, some.length > 1 ? named(some, path) : some[0] ?? ((all[0] && new RegExp(`(^|::)${all[0].name}(<.*?>)?::(_::)?(\\w|\\{impl)`).test(path.replace(/::\{+closure[^}]*\}+/g, ''))) || (f && all[0] && new Set(inners(f, all[0].from).map((x) => x.name)).size > 1) ? undefined : all[0]));
        const g = which.get(key);
        if (g && some.length > 1) alike.set(key, some.filter((x) => (['of', 'home', 'self', 'by', 'tr', 'within', 'file', 'from', 'to'] as const).every((k) => x[k] === g[k])));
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
    // and what a call into the library, or into what a derive wrote, comes to: every function of the sources it enters from there.
    // Formatting is one function for every type that is shown, so what lies behind it is of no one call
    const behind = new Map<string, Set<string>>();
    const reach = (key: string) => {
      if (!behind.has(key)) {
        const found = new Set<string>(), met = new Set([key]), todo = [key];
        while (todo.length) {
          const k = todo.pop()!; if (/^<?(core::fmt::write|alloc::fmt::format|std::io::stdio|std::panicking|std::thread|test::|core::fmt::builders|hashbrown::raw::(RawTableInner|inner::RawTableInner))/.test(k.split('\0')[1])) continue;
          for (const b of goes.get(k) ?? []) {
            const g = own(b);
            if (g) { if (!isClosure(b)) found.add(g.id); }
            else if (!met.has(b)) { met.add(b); todo.push(b); }
          }
        }
        behind.set(key, found);
      }
      return behind.get(key)!;
    };
    for (const [a, l, b, n, at] of calls) {
      const file = local(at), f = own(a) && ((file && inner(file, l, a.split('\0')[1])) ?? (inMacro(file, l) && !source(file!, l).startsWith('#[') ? own(a) : undefined)), g = f && near(b, f);
      if (f && !g && !/^core::(ptr::drop_in_place|ptr::drop_glue|mem::drop)/.test(b.split('\0')[1])) for (const h of reach(b)) through.add(`"${f.id}", ${l}, "${h}"`);
      // a line of no function is an attribute's, `#[export_module]`: what it wrote is code of no source
      // a closure entered is the function that holds it running on, which no call is written for
      if (!f || !g || isClosure(b)) continue;
      if (f.id === g.id && (l === f.from || l === g.from)) continue;                    // the shim `#[test]` starts its function by
      const k = `"${f.id}", ${l}, "${g.id}"`;
      pairs.set(k, (pairs.get(k) ?? 0) + n);
    }
  }
  // what the compiler wrote into the binaries that ran, run or not: which function calls which, for the types it made it for
  const built = new Set<string>(), compiled = new Set<string>();
  for (const bin of bins(log)) {
    const calls: [Fn, string, number, string][] = [], start = new Map<string, Fn | undefined>();
    // built.ts wrote it
    const kept = path.join(log, '../asm', path.basename(bin));
    const text = fs.readFileSync(kept, 'latin1').split('\n');
    // demangled apart: in place the names of a crate full of generics are more than one string holds
    const syms = [...new Set(text.flatMap((s) => /^[0-9a-f]+ <(.+)>:$/.exec(s)?.[1] ?? []))];
    const plain = new Map(execFileSync('c++filt', { input: syms.join('\n'), encoding: 'latin1', maxBuffer: 2 ** 31 - 1 }).split('\n').map((n, i) => [syms[i], n]));
    let sym = '', at0 = '', f: Fn | undefined, file = '', l = 0, fresh = false;
    for (const s of text) {
      if (s[0] === '/') {
        const c = s.lastIndexOf(':'); file = s.slice(0, c); l = parseInt(s.slice(c + 1));
        if (l > 1) compiled.add(file);
        if (fresh) { const at = local(file); f = at ? inner(at, l, sym) : undefined; start.set(at0, f); fresh = false; }
      } else if (s[0] === ' ') {
        const m = f && /\tcall\s+([0-9a-f]+) <(.*)>$/.exec(s), at = m && local(file);
        if (m && at) calls.push([inner(at, l, sym) ?? f!, plain.get(m[2]) ?? m[2], l, m[1]]);
      } else { const m = /^0*([0-9a-f]+) <(.+)>:$/.exec(s); if (m) { at0 = m[1]; sym = plain.get(m[2]) ?? m[2]; fresh = true; f = undefined; } }
    }
    for (const [f, name, l, to] of calls) { const g = start.get(to); if (g && !/\{closure#\d+\}(::h[0-9a-f]{16})?$/.test(name) && !(f.id === g.id && (l === f.from || l === g.from))) built.add(`"${f.id}", ${l}, "${g.id}"`); }
  }
  const facts = [...built].map((k) => `built[ran](${k}).\n`).join('') + [...pairs].map(([k, n]) => `run[ran](${k}, ${n}).\n`).join('') + [...dropped].map((k) => `dropped[ran](${k}).\n`).join('') + [...through].map((k) => `through[ran](${k}).\n`).join('') + [...entered].map((f) => `entered[ran]("${f}").\n`).join('');
  const show = (id: string, l?: number) => {
    const f = byId.get(id); if (!f) return id;
    if (!l) return `${f.file}:${f.from} ${f.name}`;
    return `${f.file}:${l} ${f.name}: ${source(f.file, l).slice(0, 140)}`;
  };
  // `#![cfg(feature = "quickcheck")]` and the feature off: a file the run knows nothing of. A record whose binaries are
  // gone says nothing of what was compiled, so no file is left out for it
  if (!compiled.size) console.error('the binaries of this run are gone: what the compiler wrote into them is not known, and more is counted as false');
  const here = new Set([...compiled].map(local)), left = !compiled.size ? [] : [...fns.keys()].filter((f) => !here.has(f) && fs.existsSync(path.join(dir, f)) && /^#!\[cfg\(/m.test(fs.readFileSync(path.join(dir, f), 'utf8')));
  return { facts, show, left };
}
