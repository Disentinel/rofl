// A window of code as HTML: its lines numbered, coloured by a TextMate grammar of `match` rules (vscode/rofl.tmLanguage.json is one, the
// grammar VS Code colours ROFL with), the lines a tour names marked. Rust and TypeScript have small grammars of the same form here.
export type Rule = { name: string; match: string };
export type Grammar = { patterns: (Rule | { include: string })[] };

const KW = (ws: string) => `\\b(${ws.split(' ').join('|')})\\b`;
export const GRAMMARS: Record<string, Grammar> = {
  rust: { patterns: [
    { name: 'comment', match: '//.*$' }, { name: 'string', match: '"(?:[^"\\\\]|\\\\.)*"' },
    { name: 'keyword', match: KW('pub fn let mut match if else for while loop return impl struct enum trait use mod crate self Self where as in ref move dyn const static type unsafe') },
    { name: 'number', match: '\\b\\d+\\b' }, { name: 'type', match: '\\b[A-Z][A-Za-z0-9_]*\\b' }, { name: 'macro', match: '\\b[a-z_]+!' }] },
  ts: { patterns: [
    { name: 'comment', match: '//.*$' }, { name: 'string', match: '"(?:[^"\\\\]|\\\\.)*"|\'(?:[^\'\\\\]|\\\\.)*\'|`[^`]*`' },
    { name: 'keyword', match: KW('export import from function async await const let var return if else for of in while new class type interface extends implements this typeof as') },
    { name: 'number', match: '\\b\\d+\\b' }, { name: 'type', match: '\\b[A-Z][A-Za-z0-9_]*\\b' }] },
};

/** The grammar of a file by its name: ROFL's own for .rofl and .rofl.md, else Rust, TypeScript or none. */
export const grammarOf = (file: string, rofl: Grammar): Grammar | undefined =>
  /\.rofl(\.md)?$|\.dl$/.test(file) ? rofl : /\.rs$/.test(file) ? GRAMMARS.rust : /\.[cm]?[jt]sx?$/.test(file) ? GRAMMARS.ts : undefined;

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]!);

/** One line coloured: at each place the rule that matches first, the earlier rule where two match at once. */
export function colour(line: string, g: Grammar | undefined): string {
  const rules = (g?.patterns ?? []).filter((r): r is Rule => 'match' in r).map((r) => ({ cls: r.name.split('.')[0], re: new RegExp(r.match, 'g') }));
  let out = '', at = 0;
  while (at < line.length) {
    let best: { i: number; len: number; cls: string } | undefined;
    for (const r of rules) {
      r.re.lastIndex = at; const m = r.re.exec(line);
      if (m && m[0].length && (!best || m.index < best.i)) best = { i: m.index, len: m[0].length, cls: r.cls };
    }
    if (!best) { out += esc(line.slice(at)); break; }
    out += esc(line.slice(at, best.i)) + `<span class="tok-${best.cls}">${esc(line.slice(best.i, best.i + best.len))}</span>`;
    at = best.i + best.len;
  }
  return out;
}

/** The first line (from 1) that begins with `anchor`, spaces before either aside; 0 when none does. */
export const find = (text: string, anchor: string) => text.split('\n').findIndex((l) => l.trimStart().startsWith(anchor.trimStart())) + 1;

/** Lines `from` to `to` marked, with `around` lines of context on each side. */
export function window(text: string, g: Grammar | undefined, from: number, to: number, around = 3): string {
  const lines = text.split('\n'), a = Math.max(1, from - around), b = Math.min(lines.length, to + around);
  const rows: string[] = [];
  for (let n = a; n <= b; n++) rows.push(`<div class="ln${n >= from && n <= to ? ' on' : ''}" data-line="${n}"><i>${n}</i><code>${colour(lines[n - 1], g) || ' '}</code></div>`);
  return `<div class="code">${rows.join('')}</div>`;
}
