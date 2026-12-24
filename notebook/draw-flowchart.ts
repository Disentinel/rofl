// A flowchart: steps in swimlanes at the columns the rules gave them, read from flowchart_step, flowchart_link and flowchart_lane
// (domains/cs/hci/visual/flowchart/flowchart.rofl.md), and written as text: each lane, its steps by column, then the ways.
import { unquote, type Backend, type View, type Word } from './draw.ts';

export type Step = { m: string; lane: string; col: number; kind: string; sub?: string };
export type Way = { from: string; to: string; says: string; main: boolean; back: boolean };
export type Lane = { l: string; name: string; at: number };
export type Flowchart = { steps: Step[]; ways: Way[]; lanes: Lane[] };

export function flowchart(v: View): Flowchart {
  const rows = (rel: Word) => v.facts.filter((f) => f.rel === rel).map((f) => f.args);
  const sub = new Map(rows('subtitled').map(([m, s]) => [m, unquote(s)]));
  const main = new Set(rows('flowchart_main').map(([a, b]) => `${a} ${b}`)), back = new Set(rows('flowchart_back').map(([a, b]) => `${a} ${b}`));
  const steps = rows('flowchart_step').map(([m, l, c, k]) => ({ m, lane: l, col: Number(c), kind: unquote(k), sub: sub.get(m) }));
  const first = (l: string) => Math.min(...steps.filter((s) => s.lane === l).map((s) => s.col));
  return {
    steps,
    ways: rows('flowchart_link').map(([from, to, s]) => ({ from, to, says: unquote(s), main: main.has(`${from} ${to}`), back: back.has(`${from} ${to}`) })),
    lanes: rows('flowchart_lane').map(([l, s, i]) => ({ l, name: unquote(s), at: Number(i) }))
      .sort((a, b) => a.at - b.at || first(a.l) - first(b.l) || a.l.localeCompare(b.l)),
  };
}

const name = (v: View, m: string) => v.marks[m]?.label ?? unquote(m);
export const backends: Backend[] = [{ kind: 'flowchart', format: 'text', fence: 'text', write: (v) => {
  const f = flowchart(v);
  return [
    ...f.lanes.map((l) => `${l.name || unquote(l.l)}: ${f.steps.filter((s) => s.lane === l.l).sort((a, b) => a.col - b.col).map((s) => `${name(v, s.m)} (${s.col}${s.kind !== 'action' ? `, ${s.kind}` : ''})`).join(', ')}`),
    ...f.ways.map((w) => `${name(v, w.from)} ${w.main ? '=>' : '->'} ${name(v, w.to)}${w.says ? `: ${w.says}` : ''}${w.back ? ' (back)' : ''}`),
  ].join('\n');
} }];
