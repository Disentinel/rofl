// scripts/doors_worlds.ts — the worlds scripts/doors.ts asks: small, made at random from a number, the same for the same
// number. Each has its strata (a negation and a fold read below), faults on purpose (arithmetic over an atom, a division
// by 0, a fold over mixed values), and most have one feature more: a declared structure, a lattice, sets, strings, ticks.
const ATOMS = ['a', 'b', 'c', 'd'];
const PLAIN = 'plain';
const FEATURES = [PLAIN, PLAIN, PLAIN, 'tree', 'nearest', 'graph', 'alias', 'view', 'strings', 'ticks', 'ticks', 'holistic', 'function', 'pareto', 'sets', 'guarded'];

export class Random {
  private at: number;
  constructor(seed: number) { this.at = (seed * 0x9e3779b1) >>> 0; }
  next(): number {
    this.at = (this.at + 0x6d2b79f5) >>> 0;
    let t = Math.imul(this.at ^ (this.at >>> 15), 1 | this.at);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  }
  below(n: number): number { return Math.floor(this.next() * n); }
  between(a: number, b: number): number { return a + this.below(b - a + 1); }
  chance(p: number): boolean { return this.next() < p; }
  of<T>(xs: readonly T[]): T { return xs[this.below(xs.length)]; }
  some<T>(xs: readonly T[], n: number): T[] { return this.shuffled(xs).slice(0, n); }
  shuffled<T>(xs: readonly T[]): T[] {
    const a = [...xs];
    for (let i = a.length - 1; i > 0; i--) { const j = this.below(i + 1); [a[i], a[j]] = [a[j], a[i]]; }
    return a;
  }
}

/** A relation: how many arguments, how high its rules may read, the book it stands in (`[b1]`, or none written). */
interface Relation { arity: number; level: number; book: string }
export interface Made {
  seed: number; feature: string; ticks: number;
  heads: string[]; facts: string[]; rules: string[];
  relations: Map<string, Relation>;
  /** makes one more constant, fact or rule of this world */
  more: { constant(): string; fact(): string; rule(): string };
}

const unique = <T>(xs: T[]): T[] => [...new Set(xs)];
export const nameOf = (statement: string): string => /^\w+/.exec(statement)![0];

class Maker {
  readonly r: Random;
  readonly rels = new Map<string, Relation>();
  readonly heads: string[] = [];
  readonly given: string[] = [];
  readonly fixed: string[] = [];
  readonly feature: string;
  readonly seed: number;
  ticks = 0;
  constructor(seed: number) {
    this.seed = seed;
    const r = this.r = new Random(seed);
    this.feature = r.of(FEATURES);
    const books = r.chance(0.4);
    const add = (name: string, arity: number, level: number, book = books && r.chance(0.5) ? '[b1]' : '') => this.rels.set(name, { arity, level, book });
    for (const [n, a] of [['e', 2], ['n', 1], ['w', 2], ['t', 2]] as const) add(n, a, 0);
    for (let i = 0, n = r.between(3, 7); i < n; i++) add(`p${i}`, r.of([1, 2, 2, 2, 3]), (i >> 1) + 1);
    if (r.chance(0.3)) { add('best', 2, 1, ''); this.heads.push(`lattice best(A, ${r.of(['min', 'max'])} C).`); }
    const at = (n: string) => this.at(n), atom = () => r.of(ATOMS);
    if (this.rels.has('best')) this.fixed.push(`best(X, C) :- ${at('w')}(X, C).`, `best(Y, C) :- best(X, C), ${at('e')}(X, Y).`);
    switch (this.feature) {
      case 'tree': case 'nearest': {
        add('par', 2, 0, ''); add('anc', 2, 1, '');
        this.heads.push('tree par(P, C) closure anc.');
        const nodes = r.shuffled([...ATOMS, 'f', 'g']);
        for (let i = 1; i < nodes.length; i++) if (r.chance(0.8)) this.given.push(`par(${nodes[r.below(i)]}, ${nodes[i]}).`);
        if (this.feature === 'nearest') { add('near', 2, 1, ''); this.heads.push(`nearest near(F, X) of anc(F, X) where ${at('n')}(F).`); }
        break;
      }
      case 'graph':
        add('reach', 2, 1, ''); add('g', 2, 0, '');
        this.heads.push('graph g(X, Y) closure reach.');
        for (let i = r.between(2, 6); i > 0; i--) this.given.push(`g(${atom()}, ${atom()}).`);
        break;
      case 'alias': add('al', 1, 1, ''); this.rels.get('t')!.book = ''; this.heads.push(`alias al(X) is t(${r.of(['X, _', '_, X'])}).`); break;
      case 'view': { const p = this.rels.get('p0')!; p.book = ''; this.heads.push(`view p0(${['X', 'Y', 'Z'].slice(0, p.arity).join(', ')}).`); break; }
      case 'function': add('fu', 2, 0, ''); this.heads.push('function fu(K, to V).'); for (const a of ATOMS) if (r.chance(0.7)) this.given.push(`fu(${a}, ${this.constant()}).`); break;
      case 'pareto': add('front', 3, 1, ''); this.heads.push('pareto front(A, min C, max T).'); this.fixed.push(`front(X, C, T) :- ${at('w')}(X, C), ${at('w')}(Y, T), ${at('e')}(X, Y).`); break;
      case 'ticks': this.ticks = r.between(1, 3); break;
    }
  }
  at(rel: string): string { return rel + this.rels.get(rel)!.book; }
  constant(inside = false): string {
    const r = this.r, x = r.next();
    if (this.feature === 'strings' && r.chance(0.5)) return r.of(['"a/b"', '"a/b/c"', '"/"', '"é/x"', '"a\\"b"', '"x-"', '"\\\\"', '"日本"']);
    if (x < 0.6) return r.of(ATOMS);
    if (x < 0.8) return String(r.between(-1, 3));
    if (x < 0.88) return r.of(['"x"', '"a"', '""']);
    return inside ? r.of(ATOMS) : `k(${this.constant(true)}, ${this.constant(true)})`;
  }
  fact(): string {
    const r = this.r, rel = r.of(['e', 'n', 'w', 't']), atom = () => r.of(ATOMS);
    if (rel === 'w') return `${this.at(rel)}(${atom()}, ${r.chance(0.93) ? r.between(-1, 5) : this.constant()}).`;
    if (rel === 't') return `${this.at(rel)}(${this.constant()}, ${this.constant()}).`;
    if (rel === 'n') return `${this.at(rel)}(${r.chance(0.3) ? this.constant() : atom()}).`;
    return `${this.at(rel)}(${atom()}, ${atom()}).`;
  }
  /** An argument of a premise: a variable it binds, a constant, `_` or a term. */
  private binds(vars: string[], bound: Set<string>): string {
    const r = this.r, x = r.next();
    if (x < 0.86) { const v = r.of(vars); bound.add(v); return v; }
    if (x < 0.90) return this.constant(true);
    if (x < 0.95) return '_';
    const [a, b] = [r.of(vars), r.of(vars)];
    bound.add(a).add(b);
    return `k(${a}, ${b})`;
  }
  /** An argument under a `not` or in a fold: what is bound already. */
  private reads(bound: Set<string>): string {
    const x = this.r.next();
    return bound.size && x < 0.75 ? this.r.of([...bound].sort()) : x < 0.85 ? this.r.of(ATOMS) : '_';
  }
  private upTo(level: number): string { return this.r.of([...this.rels].filter(([, x]) => x.level <= level).map(([n]) => n)); }
  private over(rel: string, arg: () => string, counted = false): string {
    const args = Array.from({ length: this.rels.get(rel)!.arity }, arg);
    if (counted) args[this.r.below(args.length)] = 'C';
    return `${this.at(rel)}(${args.join(', ')})`;
  }
  rule(): string {
    const r = this.r, two = [...this.rels].filter(([n, x]) => x.arity === 2 && x.level > 0 && /^p/.test(n)).map(([n]) => n);
    if (two.length && r.chance(0.5)) {
      const h = r.of(two), low = [...this.rels].filter(([, x]) => x.arity === 2 && x.level < this.rels.get(h)!.level).map(([n]) => n);
      const [n, w, e] = ['n', 'w', 'e'].map((x) => this.at(x));
      if (this.feature === 'strings') return `${this.at(h)}(X, S) :- ${this.at(r.of(low))}(X, Y), S is ${r.of(['concat(X, "-")', 'concat(X, Y)', 'str_len(X)', 'str_char(X, 0)', 'str_seg(X, "/", 1)', 'str_segs(X, "/")', 'str_pre(X, "/")', 'str_sub(X, 0, 1)', 'type_of(X)', 'functor_of(X)', 'atom_of(X)', 'hash(X, 100)'])}.`;
      if (this.feature === 'holistic') return `${this.at(h)}(X, M) :- ${n}(X), M is ${r.of([`median(V ; K : ${w}(K, V))`, `median(V ; K : ${w}(K, V), ${e}(X, K))`, `quantile(50, V ; K : ${w}(K, V))`, `rank(X : ${w}(X, _))`, `rank(X : ${e}(_, X))`, `count(K, V : ${w}(K, V))`, `sum(V ; K : ${w}(K, V), ${e}(X, K))`])}.`;
      if (this.feature === 'sets') return r.chance(0.6) ? `${this.at(h)}(X, M) :- ${n}(X), M is union(Y : ${e}(X, Y)).` : `${this.at(h)}(X, Y) :- ${this.at(h)}(X, S), Y in S.`;
      // a negation whose variable only the question may give
      if (this.feature === 'guarded') return `${this.at(h)}(S, X) :- ${this.at(r.of(low))}(X, _), not ${this.over(this.upTo(this.rels.get(h)!.level - 1), () => 'S')}.`;
    }
    const plain = this.plain();
    return this.ticks && r.chance(0.35) ? plain.replace(' :- ', '@next :- ') : plain;
  }
  private plain(): string {
    const r = this.r, head = r.of([...this.rels].filter(([n, x]) => x.level > 0 && /^(p|best)/.test(n)).map(([n]) => n)), { level, arity } = this.rels.get(head)!;
    const vars = ['X', 'Y', 'Z', 'V'].slice(0, r.between(2, 4)), bound = new Set<string>();
    const what = r.of(['', '', '', 'not', 'not', 'not', 'than', 'math', 'fold', 'fold', 'quorum', 'term']);
    // (what makes a value reads below only, so that no world makes them without end)
    const from = ['math', 'fold', 'term'].includes(what) ? level - 1 : level;
    const body = Array.from({ length: r.of([1, 1, 2, 2, 3]) }, () => this.over(this.upTo(from), () => this.binds(vars, bound)));
    if (!bound.size) { bound.add('X'); body.push(`${this.at('n')}(X)`); }
    const v = r.of([...bound].sort()), other = (...more: string[]) => r.of([...bound].sort().concat(more)), below = this.upTo(level - 1);
    let made = '';
    if (what === 'not') body.push(`not ${this.over(below, () => this.reads(bound))}`);
    if (what === 'than') body.push(`${v} ${r.of(['!=', '<', '<=', '>', '>=', '='])} ${other(this.constant())}`);
    if (what === 'math') body.push(`${made = 'N'} is ${v} ${r.of(['+', '-', '*', '/', 'mod'])} ${other('1', '2', '0')}`);
    if (what === 'fold') body.push(`${made = 'M'} is ${r.of(['count', 'sum', 'min', 'max', 'count'])}(C : ${this.over(below, () => this.reads(bound), true)})`);
    if (what === 'quorum') body.push(`at_least(${r.between(1, 3)}, C : ${this.over(below, () => this.reads(bound), true)})`);
    if (what === 'term') body.push(`${made = 'T'} = k(${v}, ${other(r.of(ATOMS))})`);
    const args = Array.from({ length: arity }, () => r.chance(0.9) ? r.of([...bound].sort()) : this.constant(true));
    if (made && r.chance(0.8)) args[arity - 1] = made;
    return `${this.at(head)}(${args.join(', ')}) :- ${body.join(', ')}.`;
  }
  world(): Made {
    const many = (n: number, one: () => string) => Array.from({ length: n }, one);
    const facts = unique([...many(this.r.between(6, 24), () => this.fact()), ...this.given]);
    const rules = unique([...many(this.r.between(3, 10), () => this.rule()), ...this.fixed]);
    const heads = [...unique(facts.map((f) => /^\w+(\[\w+\])?/.exec(f)![0])).filter((f) => !f.includes('[')).map((f) => `edb(${f}).`), ...this.heads];
    return { seed: this.seed, feature: this.feature, ticks: this.ticks, heads, facts, rules, relations: this.rels, more: this };
  }
}

export const made = (seed: number): Made => new Maker(seed).world();
