// random.ts — programs nobody wrote, for `npm run js:v8 -- --random N [--seed S]`: small, of one seed always the same,
// typed enough to run to the end. What each expression is worth V8 says (foreign.ts).
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';

type T = { t: 'num' | 'str' | 'bool' } | { t: 'obj'; keys: [string, T][] } | { t: 'arr'; of: T } | { t: 'fn'; args: T[]; to: T } | { t: 'inst'; c: Class };
type Class = { name: string; ctor: T[]; fields: [string, T][]; methods: [string, T[], T][] };

export function program(seed: number): string {
  let s = seed * 2654435761 >>> 0, n = 0, deep = 0;
  const rnd = (k: number): number => { s = Math.imul(s ^ s >>> 15, 2246822519) + 0x9e3779b9 >>> 0; const x = Math.imul(s ^ s >>> 13, 3266489917) >>> 0; return ((x ^ x >>> 16) >>> 0) % k; };
  const pick = <X>(xs: X[]): X => xs[rnd(xs.length)];
  const some = <X>(k: number, f: (i: number) => X): X[] => Array.from({ length: k }, (_, i) => f(i));
  const fresh = (p: string): string => p + n++;
  const KEYS = ['a', 'b', 'c', 'id', 'name', 'kind', 'next'];
  type Var = { name: string; type: T; fixed: boolean };
  let scope: Var[] = [];
  const classes: Class[] = [], num: T = { t: 'num' }, str: T = { t: 'str' }, bool: T = { t: 'bool' };
  const same = (a: T, b: T): boolean => JSON.stringify(a) === JSON.stringify(b);
  const flat = (): T => pick([num, num, str, str, bool]);
  const type = (d = 0): T => {
    const k = rnd(d > 1 ? 5 : 10);
    if (k < 5) return flat();
    if (k < 7) { const ks = KEYS.filter(() => rnd(3) === 0).slice(0, 3); return { t: 'obj', keys: (ks.length ? ks : ['a']).map((x) => [x, type(d + 1)]) }; }
    if (k < 9) return { t: 'arr', of: type(d + 1) };
    return classes.length ? { t: 'inst', c: pick(classes) } : flat();
  };
  const args = (ts: T[]): string => ts.map((t) => expr(t)).join(', ');
  const inner = <X>(f: () => X): X => { const kept = scope; scope = [...scope]; try { return f(); } finally { scope = kept; } };
  const fn = (ts: T[], to: T): string => inner(() => {
    const ps = ts.map((t) => ({ name: fresh('p'), type: t, fixed: false }));
    scope.push(...ps);
    const shown = ps.map((p) => (p.type.t === 'obj' && rnd(4) === 0 ? pattern(p.type) : p.type.t !== 'obj' && rnd(6) === 0 ? `${p.name} = ${expr(p.type)}` : p.name));
    ps.forEach((p, i) => { if (shown[i][0] === '{') scope.splice(scope.indexOf(p), 1); });
    return rnd(2) ? `(${shown.join(', ')}) => (${expr(to)})` : `function (${shown.join(', ')}) { ${block(1 + rnd(2))} ${rnd(4) === 0 ? `if (${expr(bool)}) return ${expr(to)};` : ''} return ${expr(to)}; }`;
  });
  const pattern = (o: Extract<T, { t: 'obj' }>): string => {
    const xs = o.keys.map(([k, t]) => { const v = fresh('d'); scope.push({ name: v, type: t, fixed: false }); return `${k}: ${v}${rnd(4) === 0 ? ` = ${expr(t)}` : ''}`; });
    return `{ ${xs.join(', ')} }`;
  };
  /** Ways to reach a value of the type through what is in scope. */
  const reach = (t: T): string[] => scope.flatMap((v): string[] => {
    const go = (e: string, u: T, d: number): string[] => [
      ...(same(u, t) ? [e] : []),
      ...(d > 2 ? [] : u.t === 'obj' ? u.keys.flatMap(([k, w]) => go(rnd(5) ? `${e}.${k}` : `${e}['${k}']`, w, d + 1))
        : u.t === 'inst' ? [...u.c.fields.flatMap(([k, w]) => go(`${e}.${k}`, w, d + 1)), ...(deep < 3 ? u.c.methods.filter(([, , to]) => same(to, t)).map(([k, as]) => `${e}.${k}(${args(as)})`) : [])]
          : u.t === 'fn' ? (deep < 3 && same(u.to, t) ? [`${e}(${args(u.args)})`] : []) : []),
    ];
    return go(v.name, v.type, 0);
  });
  const expr = (t: T): string => {
    deep++;
    try {
      const near = deep > 5 ? [] : rnd(4) ? reach(t) : [];
      if (near.length && rnd(4)) return pick(near);
      const e = deep > 4 ? 0 : rnd(10);
      if (e === 9) return `(${expr(bool)} ? ${expr(t)} : ${expr(t)})`;
      if (e === 8 && t.t !== 'fn') return `(${fn([], t)})()`;
      if (e === 7) { const u = flat(); return `[${expr(t)}, ${expr(t)}][${pick(['0', '1'])}]${u ? '' : ''}`; }
      if (e === 6 && t.t !== 'fn') { const u = type(1); return `[${expr(u)}, ${expr(u)}].map(${fn([u], t)})[${rnd(2)}]`; }
      switch (t.t) {
        case 'num': return e < 3 ? String(rnd(9)) : e === 3 ? `(${expr(num)} ${pick(['+', '-', '*'])} ${expr(num)})` : e === 4 ? `[${expr(num)}, ${expr(num)}].length` : `${expr(str)}.length`;
        case 'str': return e < 3 ? `'${pick(['x', 'yy', 'z-z', '', 'on'])}'` : e === 3 ? `(${expr(str)} + ${expr(str)})` : e === 4 ? `\`${pick(['k', 'n='])}\${${expr(flat())}}\`` : `${pick(['typeof ' + expr(flat()), expr(str) + '.slice(1)', `String(${expr(num)})`])}`;
        case 'bool': return e < 2 ? pick(['true', 'false']) : e < 4 ? `(${expr(num)} ${pick(['<', '>', '===', '!=='])} ${expr(num)})` : e === 4 ? `!${expr(bool)}` : `(${expr(bool)} ${pick(['&&', '||'])} ${expr(bool)})`;
        case 'obj': {
          const near2 = reach(t);
          if (near2.length && rnd(3) === 0) { const [k, w] = pick(t.keys); return `{ ...${pick(near2)}, ${k}: ${expr(w)} }`; }
          return `{ ${t.keys.map(([k, w]) => (rnd(8) === 0 ? `get ${k}() { return ${expr(w)}; }` : `${k}: ${expr(w)}`)).join(', ')} }`;
        }
        case 'arr': return e < 6 ? `[${some(1 + rnd(3), () => expr(t.of)).join(', ')}]` : `[...${expr(t)}, ${expr(t.of)}]`;
        case 'fn': return fn(t.args, t.to);
        case 'inst': return `new ${t.c.name}(${args(t.c.ctor)})`;
      }
    } finally { deep--; }
  };
  const bind = (t: T, how = pick(['const', 'let', 'let', 'var'])): string => { const e = expr(t), name = fresh('v'); scope.push({ name, type: t, fixed: how === 'const' }); return `${how} ${name} = ${e};`; };
  const block = (k: number): string => some(k, () => stmt()).join(' ');
  const stmt = (): string => {
    deep++;
    try {
      const free = scope.filter((v) => !v.fixed && v.type.t !== 'fn'), objs = scope.filter((v) => v.type.t === 'obj'), arrs = scope.filter((v) => v.type.t === 'arr');
      switch (deep > 3 ? 0 : rnd(12)) {
        case 1: if (free.length) { const v = pick(free); return `${v.name} = ${expr(v.type)};`; } break;
        case 2: if (objs.length) { const v = pick(objs), [k, t] = pick((v.type as any).keys as [string, T][]); return `${v.name}.${k} = ${expr(t)};`; } break;
        case 3: return `if (${expr(bool)}) { ${inner(() => block(1 + rnd(2)))} }${rnd(2) ? ` else { ${inner(() => block(1))} }` : ''}`;
        case 4: if (arrs.length) { const v = pick(arrs), x = fresh('x'); return `for (const ${x} of ${v.name}) { ${inner(() => { scope.push({ name: x, type: (v.type as any).of, fixed: true }); return block(1 + rnd(2)); })} }`; } break;
        case 5: { const ts = some(1 + rnd(2), () => type(1)), to = type(1), f = fn(ts, to), name = fresh('f'); scope.push({ name, type: { t: 'fn', args: ts, to }, fixed: true }); return `const ${name} = ${f};`; }
        case 6: if (objs.length) { const v = pick(objs); return `const ${pattern(v.type as any)} = ${v.name};`; } break;
        case 7: { const e = fresh('e'); return `try { ${inner(() => block(1))} if (${expr(bool)}) throw new Error(${expr(str)}); } catch (${e}) { ${e}.message; ${inner(() => block(1))} }`; }
        case 8: { const v = fresh('i'); return `for (let ${v} = 0; ${v} < ${1 + rnd(3)}; ${v}++) { ${inner(() => { scope.push({ name: v, type: num, fixed: true }); return block(1); })} }`; }
        case 9: return `switch (${expr(num)}) { case ${rnd(5)}: ${inner(() => `{ ${block(1)} }`)} ${rnd(2) ? 'break; ' : ''}default: ${inner(() => `{ ${block(1)} }`)} }`;
        case 10: if (deep === 1) return klass(); break;
        case 11: if (arrs.length) { const v = pick(arrs); return `${v.name}.push(${expr((v.type as any).of)});`; } break;
      }
      return bind(type());
    } finally { deep--; }
  };
  const klass = (): string => {
    const ctor = some(rnd(3), () => type(1)), base = classes.length && rnd(3) === 0 ? pick(classes) : undefined;
    const c: Class = { name: fresh('C'), ctor, fields: [...(base?.fields ?? [])], methods: [...(base?.methods ?? [])] };
    const ps = ctor.map((t) => ({ name: fresh('p'), type: t, fixed: false }));
    const own = inner(() => {
      scope.push(...ps);
      const up = base ? `super(${args(base.ctor)}); ` : '';
      return up + some(1 + rnd(2), () => { const t = type(1), k = fresh('g'), e = expr(t); c.fields.push([k, t]); return `this.${k} = ${e};`; }).join(' ');
    });
    const ms = some(1 + rnd(2), () => {
      const as = some(rnd(2), () => type(1)), to = type(1), k = fresh('m');
      const body = fnBody(as, to, { name: 'this', type: { t: 'inst', c: { ...c, methods: [] } }, fixed: true });
      c.methods.push([k, as, to]);
      return `${k}${body}`;
    });
    classes.push(c);
    return `class ${c.name}${base ? ` extends ${base.name}` : ''} { constructor(${ps.map((p) => p.name).join(', ')}) { ${own} } ${ms.join(' ')} }`;
  };
  const fnBody = (as: T[], to: T, self: Var): string => inner(() => {
    const ps = as.map((t) => ({ name: fresh('p'), type: t, fixed: false }));
    scope.push(self, ...ps);
    return `(${ps.map((p) => p.name).join(', ')}) { ${block(1)} return ${expr(to)}; }`;
  });
  return some(14, () => stmt()).join('\n') + '\n';
}

/** The first `n` programs from `seed` on that run to their end, each a file of `dir`. */
export function programs(dir: string, n: number, seed: number): void {
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
  for (let i = seed, kept = 0; kept < n; i++) {
    const text = program(i);
    try { vm.runInNewContext(text, {}, { timeout: 200 }); } catch { continue; }
    fs.writeFileSync(path.join(dir, `p${i}.js`), text.replaceAll('; ', ';\n'));
    kept++;
  }
}
