// A stage (domains/cs/hci/visual/stage/stage.rofl.md): the same pieces in the view a step shows, lines of text or blocks on a floor, read from the view facts,
// and written as text: the view, then its lines with each piece in brackets, or its blocks and arrows.
import { unquote, type Backend, type View, type Word } from './draw.ts';

export type Piece = { m: string; text: string; thing?: string; at: Map<string, [number, number]> };
export type Cell = { view: string; line: number; place: number; text: string };
export type Stage = {
  view: string; kinds: Map<string, string>; gaps: Map<string, number>; pieces: Piece[]; cells: Cell[];
  blocks: Map<string, [number, number]>; arrows: { from: string; to: string; kind: string }[]; boxed: Set<string>; says: Map<string, string>;
  motion: Map<string, string>; order: Map<string, number>;
};

export function stage(v: View): Stage {
  const rows = (rel: Word) => v.facts.filter((f) => f.rel === rel).map((f) => f.args);
  const thing = new Map(rows('stands_for').map(([m, e]) => [m, e]));
  const pieces = rows('piece_text').map(([m, t]) => ({ m, text: unquote(t), thing: thing.get(m), at: new Map<string, [number, number]>() }));
  const by = new Map(pieces.map((p) => [p.m, p]));
  for (const [m, w, l, n] of rows('piece_at')) by.get(m)?.at.set(w, [Number(l), Number(n)]);
  return {
    view: rows('stage_view').map(([w]) => w)[0] ?? '',
    kinds: new Map(rows('view_kind').map(([w, k]) => [w, unquote(k)])),
    gaps: new Map(rows('view_gap').map(([w, n]) => [w, Number(n)])),
    pieces: pieces.sort((a, b) => a.m.localeCompare(b.m)),
    cells: rows('cell_at').map(([w, l, n, t]) => ({ view: w, line: Number(l), place: Number(n), text: unquote(t) })),
    blocks: new Map(rows('block_at').map(([e, x, y]) => [e, [Number(x), Number(y)]])),
    arrows: rows('arrow').map(([from, to, k]) => ({ from, to, kind: unquote(k) })),
    boxed: new Set(rows('boxed').map(([m]) => m)),
    says: new Map(rows('says').map(([m, s]) => [m, unquote(s)])),
    motion: new Map(rows('motion_of').map(([m, p, x]) => [`${m} ${p}`, unquote(x)])),
    order: new Map(rows('motion_order').map(([m, i]) => [m, Number(i)])),
  };
}

/** The cells of one line of a text view, pieces and text in the order of their places. */
export function lineOf(s: Stage, view: string, line: number): ({ piece: Piece } | { cell: Cell })[] {
  const out: [number, { piece: Piece } | { cell: Cell }][] = [
    ...s.pieces.flatMap((p) => { const a = p.at.get(view); return a && a[0] === line ? [[a[1], { piece: p }] as [number, { piece: Piece }]] : []; }),
    ...s.cells.filter((c) => c.view === view && c.line === line).map((c) => [c.place, { cell: c }] as [number, { cell: Cell }]),
  ];
  return out.sort((a, b) => a[0] - b[0]).map(([, c]) => c);
}
export const linesOf = (s: Stage, view: string) => [...new Set([...s.pieces.flatMap((p) => p.at.has(view) ? [p.at.get(view)![0]] : []), ...s.cells.filter((c) => c.view === view).map((c) => c.line)])].sort((a, b) => a - b);

export const backends: Backend[] = [{ kind: 'stage', format: 'text', fence: 'text', write: (v) => {
  const s = stage(v), name = (m: string) => v.marks[m]?.label ?? unquote(m);
  if (s.kinds.get(s.view) === 'scheme') {
    const things = [...s.blocks].sort((a, b) => a[1][1] - b[1][1] || a[1][0] - b[1][0]);
    return [`view ${s.view} (scheme)`, ...things.map(([e, [x, y]]) => `${name(e)} at ${x},${y}${s.says.has(e) ? ` [${s.says.get(e)}]` : ''}: ${s.pieces.filter((p) => p.thing === e).map((p) => p.text).join(' ')}`),
      ...s.arrows.map((a) => `${name(a.from)} -> ${name(a.to)} (${a.kind})`)].join('\n');
  }
  return [`view ${s.view}`, ...linesOf(s, s.view).map((l) => lineOf(s, s.view, l).map((c) => 'piece' in c ? (s.boxed.has(c.piece.m) ? `[${c.piece.text}]` : c.piece.text) : c.cell.text).join(''))].join('\n');
} }];
