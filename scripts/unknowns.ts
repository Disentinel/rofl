// What a state says it does not know, in a form the two engines can be held to: each `hole` with its cause and each
// `shrug` with its reason and what it rests on. A label is a name one engine gives an unknown value and is read as the
// unknown value, and the rows that differ in labels alone are one, resting on what each of them does.
import { createHash } from 'node:crypto';

const UNKNOWN = '$unknown_value';

/** The arguments of a term's text, cut at the commas of its own level. */
function args(inner: string): string[] {
  const out: string[] = [];
  let depth = 0, quoted = false, from = 0;
  for (let i = 0; i < inner.length; i++) {
    const c = inner[i];
    if (quoted) { if (c === '\\') i++; else if (c === '"') quoted = false; }
    else if (c === '"') quoted = true;
    else if (c === '(' || c === '[') depth++;
    else if (c === ')' || c === ']') depth--;
    else if (c === ',' && depth === 0) { out.push(inner.slice(from, i)); from = i + 1; }
  }
  if (inner !== '') out.push(inner.slice(from));
  return out;
}

const LABELED = /\$(unk|by|firing)\(/;
function plain(term: string): string {
  if (!LABELED.test(term)) return term;
  const at = term.indexOf('(');
  const name = term.slice(0, at);
  if (name === '$unk' || name === '$by') return UNKNOWN;
  if (at < 0 || !term.endsWith(')') || term.startsWith('"')) return term;
  const xs = args(term.slice(at + 1, -1)).map(plain);
  // a firing named by a value not known is no name
  return name === '$firing' && xs.some((x) => x.includes(UNKNOWN)) ? UNKNOWN : `${name}(${xs.join(',')})`;
}

function listed(term: string): string[] {
  const out: string[] = [];
  for (let t = term; t.startsWith('$cons(');) { const [head, rest] = args(t.slice(6, -1)); out.push(head); t = rest; }
  return out;
}

export function unknownsOf(state: string): string[] {
  const rows = new Set<string>(), rests = new Map<string, Set<string>>();
  for (const l of state.split('\n')) {
    const m = /^(hole|shrug)\[\$kernel\]\((.*)\) (?:timeless|tick)\b/.exec(l) ?? /^(hole|shrug)\[\$kernel\]\((.*)\)$/.exec(l);
    if (!m) continue;
    const xs = args(m[2]).map(plain);
    if (m[1] === 'shrug' && xs[2]?.startsWith('from(')) {
      const row = `shrug ${xs[1]} ${xs[0]}`;
      if (!rests.has(row)) rests.set(row, new Set());
      for (const x of listed(xs[2].slice(5, -1))) rests.get(row)!.add(x);
    } else rows.add(`${m[1]} ${xs[1]} ${[xs[0], ...xs.slice(2)].join(' ')}`);
  }
  for (const [row, roots] of rests) rows.add(`${row} from ${[...roots].sort().join(' ')}`);
  return [...rows].sort();
}

/** How many rows of each kind (`shrug inherited`, `hole budget_exhausted`), and the hash of them all. */
export interface Unknowns { hash: string; census: Map<string, number> }
export function pinned(rows: string[]): Unknowns {
  const census = new Map<string, number>();
  for (const r of rows) { const k = r.split(' ', 2).join(' '); census.set(k, (census.get(k) ?? 0) + 1); }
  return { hash: createHash('sha256').update(rows.join('\n')).digest('hex').slice(0, 16), census };
}

/** What moved between two of them, in words; null where nothing did. */
export function unknownsMoved(g: Unknowns, a: string[], beside?: string[]): string | null {
  const now = pinned(a);
  if (now.hash === g.hash) return null;
  const kinds = [...new Set([...g.census.keys(), ...now.census.keys()])].sort().filter((k) => (g.census.get(k) ?? 0) !== (now.census.get(k) ?? 0))
    .map((k) => `${k} ${g.census.get(k) ?? 0}->${now.census.get(k) ?? 0}`);
  const lost = beside?.find((x) => !a.includes(x)), came = beside && a.find((x) => !beside.includes(x));
  return `unknowns: ${kinds.join(', ') || 'as many of each kind, other names or roots'}${lost ? `; lost: ${lost.slice(0, 160)}` : ''}${came ? `; came: ${came.slice(0, 160)}` : ''}`;
}
