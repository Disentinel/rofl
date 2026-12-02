// scanners/rule_shape.ts — WHAT DOES A BODY ACTUALLY ASK THE STORE FOR?
//
// Two questions over one fold, because they are the same fold and a second
// implementation of it is how two answers drift apart.
//
//   NEGATIONS — what is bound when the plan reaches a `not`, which decides
//   whether a book can stay on disk (see below).
//   POSITIVE PREMISES — whether each one shares a variable with anything bound
//   before it. One that shares nothing is a CROSS PRODUCT by construction: the
//   engine consumes positive premises in the order written (`planBodyAgg`,
//   src/engine.ts:298, "ONLY NEGATIONS MOVE"), so `fn_node(F), ast_node(R, ...)`
//   lays every R beside every F and only then filters. Measured on the JS model
//   of branch modeljs: 272 functions against 291 return statements is 79152
//   intermediate rows for a few hundred answers, and the same three premises
//   reordered peak at 291 with the answer identical to the digit.
//
// The owner's question, and it decides whether most of a graph can stay on
// disk: he touches ten services out of seven hundred, the rest belong to other
// teams and other languages, so he wants the cold ones cold and a book lifted
// into memory only when something reaches into it.
//
// `docs/medium-and-large.md` says a body of facts may move "exactly when
// nothing is negated under it", and `main` is negated in every program — so
// nothing moves. That verdict was derived for the REMOTE case, where a point
// query is a network round trip. It is too strong for a COLD LOCAL one, and
// the reason is in `planBodyAgg` (src/engine.ts:294): a negation is admitted only
// when every variable of it is already BOUND or is EXISTENTIAL to that literal,
// and `addClause` refuses a body that cannot be so ordered. Measured over 3555
// rules, that refusal never fires — so every negation this kernel will ever
// run is a question about a KEY, not about a relation.
//
// Which leaves exactly one shape that still needs a whole relation resident:
//   not p(Z)   with Z existential and NOTHING bound  —  "is p empty?"
//
// This scanner does not decide that. It emits, per negative premise, which
// argument positions stand ground at the point the plan reaches it, which are
// existential, and whether the book itself is a variable.
// `rules/rule-shape.rofl` classifies; `npm run ruleshape` renders.
//
// THE FOLD IS A SECOND IMPLEMENTATION AND IS TREATED AS ONE. Binding order is
// `planBodyAgg`'s judgement, and this file re-walks it to learn what was bound
// WHERE, which `planBodyAgg` does not report. A second implementation of a rule
// this repository already owns is the classic way to get a disagreement instead
// of an answer, so the fold is checked against `planBodyAgg`'s own `headGround`
// and `stuck` on every clause it walks, and any disagreement is printed and
// counted rather than absorbed.
import { readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { parseProgram } from '../src/parser.ts';
import { planBodyAgg } from '../src/aggeval.ts';
import { resolveBook } from '../src/reflect.ts';
import { varsOf } from '../src/unify.ts';
import type { BodyElem, Clause, Lit, PlainElem, Term } from '../src/unify.ts';

const ROOT = join(import.meta.dirname, '..');

/** The book a literal lands in, after the kernel's own rewrite. */
function bookOf(l: Lit): string {
  const r = resolveBook(l);
  return r.persp.k === 'a' ? r.persp.name : '$var';
}

const q = (s: string) => JSON.stringify(s);

/** Every .rofl the tree owns, as (label, path). Programs the kernel runs on
 *  itself are labelled apart from the demo corpus, because they are written to
 *  different constraints and averaging them would hide both. */
function programs(): { group: string; path: string }[] {
  const out: { group: string; path: string }[] = [];
  for (const f of ['boot.rofl', 'safety.rofl', 'policy.rofl']) out.push({ group: 'kernel', path: join(ROOT, f) });
  const walk = (dir: string, group: string) => {
    for (const e of readdirSync(dir).sort()) {
      const p = join(dir, e);
      if (statSync(p).isDirectory()) walk(p, group);
      else if (e.endsWith('.rofl')) out.push({ group, path: p });
    }
  };
  walk(join(ROOT, 'examples'), 'examples');
  walk(join(ROOT, 'rules'), 'rules');
  return out;
}

/** One cross-product premise, named the way a reader repairs it: the file, the
 *  relation the rule concludes, and the relation the premise reads. Rule ids
 *  are hashes and line numbers move, so neither is part of the identity — the
 *  line-anchor trap this repository has recorded twice. */
export interface Cross {
  group: string; file: string; head: string; premise: string;
  /** Every positive premise of the rule, in PLAN order. The cost model
   *  (domains/cs/software/code/lang/js/facts/js-cost.rofl) keys rules by an opaque hash and this scanner keys
   *  them by file and index, so neither id joins to the other; the ordered
   *  relation list does, exactly. Matching on the HEAD alone conflates rules
   *  that share one — `may_be_node` has nine — and a sum taken that way
   *  credits a cross product with the cost of its innocent namesakes. */
  body: string[];
}

export interface Analysis {
  facts: string[];
  clauses: number;
  rules: number;
  negSites: number;
  posSites: number;
  /** disagreements between this fold and `planBodyAgg`'s own `headGround` */
  disagreements: number;
  /** rules with an aggregate, counted and not shaped (the Rust engine's) */
  aggregates: number;
  cross: Cross[];
}

/** THE WHOLE MEASUREMENT, as a function, so `test/rule-shape.test.ts` can
 *  re-derive it from source rather than reading `facts/rule-shape.rofl`. A gate
 *  that reads generated facts is green by construction the moment somebody adds
 *  a rule without re-running the scanner — the shape `kernel_grep`'s hand-copied
 *  list already fell into, and the one `test/permission-doc.test.ts` was built
 *  to avoid. */
export function analyse(): Analysis {
const facts: string[] = [];
const cross: Cross[] = [];
let sites = 0;
let posSites = 0;
let clauses = 0;
let rules = 0;
let disagreements = 0;
let aggregates = 0;

for (const { group, path } of programs()) {
  const rel = relative(ROOT, path);
  let prog: Clause[];
  try { prog = parseProgram(readFileSync(path, 'utf8')); } catch { continue; }
  for (const [ci, c] of prog.entries()) {
    clauses++;
    const headBook = bookOf(c.head);
    if (c.body.length === 0) {
      facts.push(`base_clause(${q(c.head.rel)}, ${q(headBook)}).`);
      continue;
    }
    rules++;
    // an aggregate's rule is planned by src/aggeval.ts and not by the plain
    // planner this scanner shapes with, so it is counted and not shaped
    if (c.body.some((b) => b.t === 'agg')) { aggregates++; continue; }
    const rid = `${rel}#${ci}`;
    facts.push(`concl(${q(rid)}, ${q(c.head.rel)}, ${q(headBook)}, ${q(group)}, ${q(rel)}).`);
    // THE READ SIDE, because "the relation is derived" is not yet a blocker.
    // What decides whether a book can be evaluated once and then left cold is
    // whether the rules writing it read anything OUTSIDE it.
    for (const b of c.body) {
      if (b.t === 'pos' || b.t === 'neg') {
        facts.push(`reads(${q(rid)}, ${q(b.lit.rel)}, ${q(bookOf(b.lit))}).`);
      }
    }

    const { plan, stuck, ground: headGround } = planBodyAgg(c, true);

    // Which body element each variable occurs in — `planBodyAgg`'s own notion of
    // existential: a variable confined to ONE negative literal.
    const seenIn = new Map<string, Set<number>>();
    const note = (t: Term, where: number) => {
      for (const v of varsOf(t)) {
        let s = seenIn.get(v);
        if (!s) { s = new Set(); seenIn.set(v, s); }
        s.add(where);
      }
    };
    for (const a of c.head.args) note(a, -1);
    note(c.head.persp, -1);
    (c.body as PlainElem[]).forEach((b, i) => {
      if (b.t === 'bi') { note(b.l, i); note(b.r, i); }
      else { for (const a of b.lit.args) note(a, i); note(b.lit.persp, i); }
    });
    const bodyIndex = new Map<BodyElem, number>();
    c.body.forEach((b, i) => bodyIndex.set(b, i));

    // The engine orders positive premises itself, so a product is not a matter
    // of the written order: it is a premise whose variables never meet those of
    // the first positive premise, through any chain of positive premises and
    // builtins.
    const comp = new Map<string, string>();
    const root = (v: string): string => { while (comp.get(v) !== v) v = comp.get(v)!; return v; };
    const link = (vs: string[]) => {
      for (const v of vs) if (!comp.has(v)) comp.set(v, v);
      for (const v of vs.slice(1)) comp.set(root(v), root(vs[0]));
    };
    const elemVars = (b: PlainElem): string[] => b.t === 'bi'
      ? [...varsOf(b.l), ...varsOf(b.r)]
      : [...b.lit.args.flatMap((a) => [...varsOf(a)]), ...varsOf(b.lit.persp)];
    for (const b of c.body as PlainElem[]) if (b.t !== 'neg') link(elemVars(b));
    const firstLit = (c.body as PlainElem[]).find((b) => b.t === 'pos' && elemVars(b).length > 0);
    const mainComp = firstLit ? root(elemVars(firstLit)[0]) : undefined;

    // The fold, in PLAN order. Mirrors src/engine.ts:319-326.
    const bound = new Set<string>();
    let firstPos = true;
    const groundIn = (t: Term) => [...varsOf(t)].every((v) => bound.has(v));
    const bindAll = (t: Term) => { for (const v of varsOf(t)) bound.add(v); };

    for (const b of plan as PlainElem[]) {
      if (b.t === 'neg') {
        const i = bodyIndex.get(b)!;
        const site = `${rid}@${i}`;
        sites++;
        const book = bookOf(b.lit);
        const perspVar = b.lit.persp.k !== 'a';
        facts.push(`neg_site(${q(site)}, ${q(rid)}, ${q(b.lit.rel)}, ${q(book)}, ${q(group)}).`);
        facts.push(`neg_arity(${q(site)}, ${b.lit.args.length}).`);
        if (perspVar) facts.push(`neg_persp_var(${q(site)}).`);
        let nbound = 0;
        let leftRun = 0;
        let runOpen = true;
        for (const [pos, a] of b.lit.args.entries()) {
          const vs = [...varsOf(a)];
          const isGround = vs.every((v) => bound.has(v));
          const isExist = !isGround && vs.every((v) => seenIn.get(v)!.size === 1 && seenIn.get(v)!.has(i));
          if (isGround) {
            nbound++;
            facts.push(`neg_bound(${q(site)}, ${pos}).`);
            if (runOpen) leftRun++;
          } else {
            runOpen = false;
            if (isExist) facts.push(`neg_exist(${q(site)}, ${pos}).`);
            else facts.push(`neg_free(${q(site)}, ${pos}).`);
          }
        }
        facts.push(`neg_nbound(${q(site)}, ${nbound}).`);
        facts.push(`neg_left_run(${q(site)}, ${leftRun}).`);
        continue;
      }
      if (b.t === 'pos') {
        // THE JOIN SIDE. A positive premise apart from the first premise's
        // variables is a cross product, in any order the engine picks; a
        // premise carrying no variables at all is a lookup.
        const i = bodyIndex.get(b)!;
        const site = `${rid}@${i}`;
        const vs = new Set<string>();
        for (const a of b.lit.args) for (const v of varsOf(a)) vs.add(v);
        for (const v of varsOf(b.lit.persp)) vs.add(v);
        posSites++;
        facts.push(`pos_site(${q(site)}, ${q(rid)}, ${q(b.lit.rel)}, ${q(bookOf(b.lit))}, ${q(group)}).`);
        facts.push(`pos_nvars(${q(site)}, ${vs.size}).`);
        if (firstPos) facts.push(`pos_first(${q(site)}).`);
        const shares = [...vs].some((v) => root(v) === mainComp);
        if (shares) facts.push(`pos_shares(${q(site)}).`);
        if (!shares && !firstPos && vs.size > 0) {
          cross.push({
            group, file: rel, head: c.head.rel, premise: b.lit.rel,
            body: plan.flatMap((e) => (e.t === 'pos' ? [e.lit.rel] : [])),
          });
        }
        firstPos = false;
        for (const a of b.lit.args) bindAll(a);
        bindAll(b.lit.persp);
      }
      else if (b.op === '=') { if (groundIn(b.l)) bindAll(b.r); else if (groundIn(b.r)) bindAll(b.l); }
      else if (b.op === 'is') { if (groundIn(b.r)) bindAll(b.l); }
    }

    // THE CONTROL. `planBodyAgg` computes `headGround` with the same fold over the
    // same order; if this walk disagrees, this file's binding notion has
    // drifted from the kernel's and every number above is suspect.
    const mine = c.head.args.every(groundIn) && groundIn(c.head.persp);
    if (mine !== headGround && stuck === null) {
      disagreements++;
      console.error(`DISAGREEMENT ${rid}: planBody headGround=${headGround} this fold=${mine}`);
    }
  }
}

  return { facts, clauses, rules, negSites: sites, posSites, disagreements, aggregates, cross };
}

export function render(a: Analysis): string {
  return [
    '-- facts/rule-shape.rofl — GENERATED by scanners/rule_shape.ts.',
    '-- Do not edit. `npm run ruleshape` rebuilds it.',
    '--',
    '-- neg_site(Site, Rule, Rel, Book, Group)  a negative premise, where it reads',
    '-- neg_arity(Site, N)                      how many arguments it has',
    '-- neg_nbound(Site, K)                     how many stood GROUND when the plan reached it',
    '-- neg_left_run(Site, K)                   length of the leading run of ground positions',
    '-- neg_bound/exist/free(Site, Pos)         per position: ground, existential, or neither',
    '-- neg_persp_var(Site)                     the BOOK itself is a variable',
    '-- pos_site(Site, Rule, Rel, Book, Group)  a POSITIVE premise, in plan order',
    '-- pos_nvars(Site, N)                      how many distinct variables it names',
    '-- pos_first(Site)                         it is the first positive premise',
    '-- pos_shares(Site)                        its variables meet the first premise\'s',
    '-- concl(Rule, Rel, Book, Group, File)     a rule, and what it concludes where',
    '-- reads(Rule, Rel, Book)                  a premise of that rule, and its book',
    '-- base_clause(Rel, Book)                  a fact asserted with no body',
    'edb(neg_site).      edb(neg_arity).   edb(neg_nbound).  edb(neg_left_run).',
    'edb(neg_bound).     edb(neg_exist).   edb(neg_free).    edb(neg_persp_var).',
    'edb(concl).         edb(base_clause).  edb(reads).',
    'edb(pos_site).      edb(pos_nvars).   edb(pos_first).   edb(pos_shares).',
    '',
    ...a.facts,
  ].join('\n') + '\n';
}

function isMain(): boolean {
  const entry = process.argv[1];
  return entry !== undefined && import.meta.url === new URL(`file://${entry}`).href;
}

if (isMain()) {
  const a = analyse();
  writeFileSync(join(ROOT, 'facts/rule-shape.rofl'), render(a));
  console.log(
    `clauses ${a.clauses}, rules ${a.rules}, negative premises ${a.negSites}, ` +
    `positive premises ${a.posSites}, cross products ${a.cross.length}; ` +
    `fold disagreements with planBody: ${a.disagreements}; ${a.aggregates} rules with an aggregate not shaped`,
  );
}
