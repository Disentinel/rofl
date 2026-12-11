// A kind of a notebook's own (domains/cs/hci/visual/kind) drawn like no shipped kind, as text: each mark a line, the facts about it under it.
import { unquote, type Backend, type View } from './draw.ts';

/** Each mark with the facts of its own kind's words that name it first, in the order of its label. */
export function owned(v: View): { id: string; label: string; tags: string[]; facts: string[] }[] {
  const words = new Set(v.facts.map((f) => f.rel).filter((r) => !['tagged', 'labelled', 'tag_colour', 'frame', 'icon', 'icon_drawing', 'style_of'].includes(r)));
  return Object.entries(v.marks).map(([id, m]) => ({ id, label: m.label, tags: m.tags,
    facts: v.facts.filter((f) => words.has(f.rel) && f.args[0] === id).map((f) => `${f.rel}: ${f.args.slice(1).map(unquote).join(', ')}`) }))
    .sort((a, b) => a.label.localeCompare(b.label));
}

export const backends: Backend[] = [{ kind: 'own', format: 'text', fence: 'text',
  write: (v) => owned(v).map((m) => [`${m.label}${m.tags.length ? ` [${m.tags.join(', ')}]` : ''}`, ...m.facts.map((f) => `  ${f}`)].join('\n')).join('\n') }];
