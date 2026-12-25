// shrug.ts — THE SHRUG VOCABULARY, shrug.rofl compiled into src/kernel-dense.ts:
// each reason with its text, and each cause a hole can name with the reason it
// is and its text (docs/aggregates.md, "Shrugs, as built";
// rust/rofl/src/shrug.rs is the same table). One fact extends it.

import { denseFacts } from './dense.ts';
import { SHRUG_DENSE } from './kernel-dense.ts';
import { type Term, type Subst, type Lit, mka, canonTerm, unify, unifyUnknown, walk, resolve, unkParts, byParts } from './unify.ts';
import type { FactStore, FactRec } from './store.ts';
import { MAIN, KERNEL_PERSP } from './reflect.ts';

export const SHRUG = 'shrug';

const text = (t: Term): string =>
  t.k === 'a' ? t.name : t.k === 's' ? t.v : t.k === 'f' && t.args[0]?.k === 's' ? t.args[0].v : '';

const reasons = new Map<string, string>();
const causes = new Map<string, { reason: string; text: string }>();
for (const r of denseFacts(SHRUG_DENSE)) {
  if (r.rel === 'shrug_reason' && r.args.length === 2) reasons.set(text(r.args[0]), text(r.args[1]));
  if (r.rel === 'shrug_cause' && r.args.length === 3) causes.set(text(r.args[0]), { reason: text(r.args[1]), text: text(r.args[2]) });
}

/** The reason a hole's cause is, as shrug.rofl declares it. */
export const reasonOf = (cause: string): string | undefined => causes.get(cause)?.reason;
export const reasonText = (reason: string): string | undefined => reasons.get(reason);
export const causeText = (cause: string): string | undefined => causes.get(cause)?.text;
export const shrugReasons = (): string[] => [...reasons.keys()];


/** The atom a shrug row is about, with its book, or null for a kernel target
 *  (a rule, a cell, a lattice, the evaluation). */
export function shrugAtom(t: Term): { persp: string; rel: string; args: Term[] | null } | null {
  if (t.k === 'f' && t.name === 'in' && t.args.length === 2 && t.args[0].k === 'a') {
    const a = shrugAtom(t.args[1]);
    return a && { ...a, persp: t.args[0].name };
  }
  if (t.k === 'f' && t.name === 'every' && t.args.length === 1 && t.args[0].k === 'a') return { persp: '', rel: t.args[0].name, args: null };
  if (t.k === 'a' && !t.name.startsWith('$')) return { persp: MAIN, rel: t.name, args: [] };
  if (t.k === 'f' && !t.name.startsWith('$')) return { persp: MAIN, rel: t.name, args: t.args };
  return null;
}

/** Every shrug row a literal could name, with the bindings it gives. */
export function shrugsOf(store: FactStore, lit: Lit): { row: FactRec; s: Subst }[] {
  return shrugsNaming(store.relPersp(SHRUG, KERNEL_PERSP), lit).sort((a, b) => (a.row.key < b.row.key ? -1 : a.row.key > b.row.key ? 1 : 0));
}

/** Those of `rows` a literal could name, with the bindings each gives. */
export function shrugsNaming<R extends { args: Term[] }>(rows: Iterable<R>, lit: Lit): { row: R; s: Subst }[] {
  const out: { row: R; s: Subst }[] = [];
  for (const row of rows) {
    const at = shrugAtom(row.args[0]);
    if (!at || at.rel !== lit.rel) continue;
    let s: Subst | null = at.persp === '' ? new Map() : unify(lit.persp, mka(at.persp), new Map());
    if (s && at.args !== null) {
      if (at.args.length !== lit.args.length) continue;
      for (let i = 0; s && i < lit.args.length; i++) s = unifyUnknown(lit.args[i], at.args[i], s);
    }
    if (s) out.push({ row, s });
  }
  return out;
}

/** Whether what `u` leaves unknown may be `t`: the same term but where `u` is not known. */
export function covered(u: Term, t: Term): boolean {
  if (u.k === 'a' && u.name === '$unknown_value') return true;
  if (u.k === 'f' && t.k === 'f') return u.name === t.name && u.args.length === t.args.length && u.args.every((x, i) => covered(x, t.args[i]));
  return canonTerm(u) === canonTerm(t);
}

/** The roots a shrug row rests on; a row with a cause of its own is a root. */
export function rootsOf([t, , m]: Term[]): Term[] {
  if (m.k !== 'f' || m.name !== 'from' || m.args.length !== 1) return [t];
  const out: Term[] = [];
  for (let l = m.args[0]; l.k === 'f' && l.name === '$cons'; l = l.args[1]) out.push(l.args[0]);
  return out;
}

/** A label as it is written: the missing fact, then the position. */
export function labelText(l: Term): string {
  return l.k === 'f' && l.name === '$lbl' ? `${shown(l.args[0])}.${l.args[1].k === 'i' ? l.args[1].v : 0}` : shown(l);
}

/** A term as a reader writes it: a list in brackets, `_` where a value is not known. */
export function shown(t: Term): string {
  if (t.k === 'a' && t.name === '$unknown_value') return '_';
  if (t.k === 'f' && t.name === '$lbl') return `_[${labelText(t)}]`;
  const u = unkParts(t);
  if (u !== null) return `_[${labelText(u.label)}${u.ex.length ? ` != ${u.ex.map(shown).join(', ')}` : ''}]`;
  const b = byParts(t);
  if (b !== null) return `[${labelText(b.label)}: ${b.cases.map(([c, v]) => `${shown(c)} -> ${shown(v)}`).join(', ')}, else ${shown(b.dflt)}]`;
  if (t.k === 'a' && t.name === '$nil') return '[]';
  if (t.k === 'f' && t.name === '$cons') {
    const xs: string[] = [];
    let l: Term = t;
    for (; l.k === 'f' && l.name === '$cons'; l = l.args[1]) xs.push(shown(l.args[0]));
    return `[${xs.join(', ')}]`;
  }
  if (t.k === 'f') return `${t.name}(${t.args.map(shown).join(', ')})`;
  return canonTerm(t);
}

/** One shrug row as a line: its target, reason, the reason's text, its meta. */
export function shrugLine([t, r, m]: Term[]): string {
  const reason = r.k === 'a' ? r.name : canonTerm(r);
  const cause = m.k === 'a' ? causeText(m.name) : undefined;
  return `${shown(t)} is a shrug: ${reason}, ${reasonText(reason) ?? ''}; ${cause ? `${shown(m)}, ${cause}` : shown(m)}`;
}

/** A term with every value not known in it as `$unknown_value`, whichever unknown it is. */
export function unlabelled(t: Term): Term {
  if (t.k !== 'f') return t.k === 'v' ? mka('$unknown_value') : t;
  return t.name === '$unk' || t.name === '$lbl' || t.name === '$by' ? mka('$unknown_value') : { ...t, args: t.args.map(unlabelled) };
}

/** The atom a question asks as a shrug's line names it, `_` at each place it leaves open. */
export function shownAsked(lit: Lit, s: Subst): string {
  const p = walk(lit.persp, s), args = lit.args.map((a) => shown(unlabelled(resolve(a, s))));
  const atom = args.length === 0 ? lit.rel : `${lit.rel}(${args.join(', ')})`;
  return p.k === 'a' && p.name !== MAIN ? `in(${p.name}, ${atom})` : atom;
}

/** THE ROWS THAT NAME A QUESTION, AS IT IS TOLD: those that rest on other shrugs are one, the question's own, with every
 *  root of theirs (which of a tuple's readings the evaluation kept is not the answer's); a row with a cause of its own is
 *  itself. What follows each is its target, or its roots. */
export function askedShrugs(rows: Term[][], asked: string): { reason: string; line: string; target?: Term; roots?: Term[] }[] {
  const out: { reason: string; line: string; target?: Term; roots?: Term[] }[] = [];
  const roots = new Map<string, Term>();
  let from: string | null = null;
  for (const [t, r, m] of rows) {
    const reason = r.k === 'a' ? r.name : canonTerm(r);
    if (m.k === 'f' && m.name === 'from' && m.args.length === 1) {
      from ??= reason;
      for (let l = m.args[0]; l.k === 'f' && l.name === '$cons'; l = l.args[1]) roots.set(shown(l.args[0]), l.args[0]);
      continue;
    }
    const line = shrugLine([t, r, m]);
    if (!out.some((x) => x.line === line)) out.push({ reason, line, target: t });
  }
  if (from !== null) {
    const names = [...roots.keys()].sort();
    out.unshift({ reason: from, line: `${asked} is a shrug: ${from}, ${reasonText(from) ?? ''}; from([${names.join(', ')}])`, roots: names.map((n) => roots.get(n)!) });
  }
  return out;
}
