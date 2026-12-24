// A lesson: a small system on an isometric floor as of one step, read from lesson_node, lesson_link and the meters (domains/cs/hci/visual/lesson/lesson.rofl.md),
// and written as text: the meters, what changed, then the parts and their links.
import { unquote, type Backend, type View, type Word } from './draw.ts';

export type Part = { m: string; body: string; x: number; y: number; badge?: string; acts: string[] };
export type Wire = { from: string; to: string; kind: string; says?: string };
export type Meter = { k: string; label: string; v: number; unit: string; was?: number };
export type Lesson = { parts: Part[]; wires: Wire[]; meters: Meter[]; appeared: string[] };

export function lesson(v: View): Lesson {
  const rows = (rel: Word) => v.facts.filter((f) => f.rel === rel).map((f) => f.args);
  const badge = new Map(rows('badge').map(([m, s]) => [m, unquote(s)]));
  const says = new Map(rows('link_says').map(([a, b, s]) => [`${a} ${b}`, unquote(s)]));
  const unit = new Map(rows('meter_unit').map(([k, u]) => [k, unquote(u)]));
  const order = new Map(rows('meter_order').map(([k, i]) => [k, Number(i)]));
  const was = new Map(rows('changed').map(([k, a]) => [k, Number(a)]));
  const acts = (m: string) => rows('doing').filter(([n]) => n === m).map(([, a]) => unquote(a)).sort();
  const label = new Map(rows('labelled').map(([k, s]) => [k, unquote(s)]));
  return {
    parts: rows('lesson_node').map(([m, b, x, y]) => ({ m, body: unquote(b), x: Number(x), y: Number(y), badge: badge.get(m), acts: acts(m) })),
    wires: rows('lesson_link').map(([from, to, k]) => ({ from, to, kind: unquote(k), says: says.get(`${from} ${to}`) })),
    meters: rows('meter').map(([k, val]) => ({ k, label: label.get(k) ?? unquote(k), v: Number(val), unit: unit.get(k) ?? '', was: was.get(k) }))
      .sort((a, b) => (order.get(a.k) ?? 99) - (order.get(b.k) ?? 99) || a.k.localeCompare(b.k)),
    appeared: rows('appeared').map(([m]) => m),
  };
}

const name = (v: View, m: string) => v.marks[m]?.label ?? unquote(m);
export const backends: Backend[] = [{ kind: 'lesson', format: 'text', fence: 'text', write: (v) => {
  const l = lesson(v);
  return [
    l.meters.map((m) => `${m.label} ${m.v}${m.unit ? ` ${m.unit}` : ''}${m.was !== undefined ? ` (was ${m.was})` : ''}`).join(' · '),
    ...l.parts.map((p) => `${name(v, p.m)}: ${p.body}${p.badge ? ` [${p.badge}]` : ''}${p.acts.length ? ` (${p.acts.join(', ')})` : ''}${l.appeared.includes(p.m) ? ' (new)' : ''}`),
    ...l.wires.map((w) => `${name(v, w.from)} -> ${name(v, w.to)}${w.kind !== 'still' ? ` (${w.kind})` : ''}${w.says ? `: ${w.says}` : ''}`),
  ].filter(Boolean).join('\n');
} }];
