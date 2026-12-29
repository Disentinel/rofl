// The column form of facts (docs/cli.md, Model libraries; rust/rofl/src/rofl_parse.rs `columns`): what `rofl scan` writes.

export { COLUMNS } from '../../../../../../src/parser.ts';

const radix36 = (n: number) => n.toString(36);
const esc = (s: string) => s.replace(/\\/g, '\\\\').replace(/\n/g, '\\n').replace(/\r/g, '\\r');

/** Facts of the text form whose arguments are strings, integers and atoms, as one table and a block a relation. */
export function toColumns(facts: string[]): string {
  const terms: string[] = [], index = new Map<string, number>();
  const blocks = new Map<string, number[][]>();
  const term = (t: string) => { let k = index.get(t); if (k === undefined) { k = terms.length; terms.push(t); index.set(t, k); } return k; };
  for (const f of facts) {
    const m = /^(\w+)(?:\[(\w+)\])?\((.*)\)\.$/s.exec(f);
    if (!m) throw new Error(`toColumns: not a fact: ${f}`);
    const args = [...m[3].matchAll(/"((?:[^"\\]|\\.)*)"|(-?\d+)|(\w+)/gs)].map((a) => (a[1] !== undefined ? `s ${esc(a[1].replace(/\\(["\\])/g, '$1'))}` : a[2] !== undefined ? `i ${a[2]}` : `a ${a[3]}`));
    const key = `${m[1]} ${m[2] ?? '-'} ${args.length}`;
    let cols = blocks.get(key);
    if (!cols) blocks.set(key, (cols = args.map(() => [])));
    args.forEach((a, i) => cols![i].push(term(a)));
  }
  const out = [`T ${terms.length}`, ...terms];
  for (const [key, cols] of blocks) out.push(`R ${key} ${cols[0]?.length ?? 0}`, ...cols.map((c) => c.map(radix36).join(' ')));
  return out.join('\n') + '\n';
}

const TABLE = Buffer.from('\nT ');

/** The blocks of a column text, each from its table to the next, handed on once whole, and first what stands above them. Read as bytes: a corpus's scan is longer than a string may be. */
export function blocks(each: (block: Buffer) => Promise<void> | void, above: (text: Buffer) => Promise<void> | void = () => {}) {
  let held: Buffer = Buffer.from('\n'), begun = false;
  const upTo = async (last: boolean) => {
    let at = held.indexOf(TABLE);
    if (!begun && (at >= 0 || last)) { begun = true; await above(held.subarray(1, at < 0 ? held.length : at + 1)); }
    while (at >= 0) {
      const next = held.indexOf(TABLE, at + 1);
      if (next < 0 && !last) break;
      await each(held.subarray(at + 1, next < 0 ? held.length : next + 1));
      at = next;
      if (next >= 0) held = held.subarray(next), at = 0;
    }
  };
  return { read: async (chunk: Buffer) => { held = Buffer.concat([held, chunk]); await upTo(false); }, end: () => upTo(true) };
}

const OF = Buffer.from('\n-- of: ');

/** A scan before as the engine tells it (docs/cli.md, *A scan is kept*): the parts it left out, `-- same: NAME`, and the others by name. */
export function parts(text: Buffer): { same: Set<string>; parts: Map<string, Buffer> } {
  const of = new Map<string, Buffer>();
  let at = text.indexOf(OF);
  const head = text.toString('utf8', 0, at < 0 ? text.length : at);
  while (at >= 0) {
    const next = text.indexOf(OF, at + 1), end = text.indexOf(10, at + 1);
    of.set(text.toString('utf8', at + OF.length, end), text.subarray(end + 1, next < 0 ? text.length : next + 1));
    at = next;
  }
  return { same: new Set(head.split('\n').filter((l) => l.startsWith('-- same: ')).map((l) => l.slice(9))), parts: of };
}

/** What names the file a block is of: the first term of its table, the root of the file's tree. */
export function blockOf(block: Buffer): string {
  const a = block.indexOf(10) + 1;
  return block.toString('utf8', a, block.indexOf(10, a));
}

/** The path of the file a block is of, as its `file[ast_oxc](Root, Path)` says it; undefined where it says none. */
export function fileOf(block: Buffer): string | undefined {
  const at = block.indexOf('\nR file ast_oxc 2 1\n');
  if (at < 0) return undefined;
  const [, , , path] = block.toString('utf8', at, Math.min(block.length, at + 64)).split('\n');
  let from = block.indexOf(10) + 1;
  for (let i = parseInt(path, 36); i > 0; i--) from = block.indexOf(10, from) + 1;
  const term = block.toString('utf8', from, block.indexOf(10, from));
  return term.startsWith('s ') ? term.slice(2).replace(/\\([\\nr])/g, (_, c) => (c === 'n' ? '\n' : c === 'r' ? '\r' : '\\')) : undefined;
}

/** A counter of the facts in the column form, read a whole line at a time. */
export function countRows(counted: (n: number) => void): (text: string) => void {
  let skip = 0;
  return (text: string) => {
    const lines = text.split('\n');
    if (lines[lines.length - 1] === '') lines.pop();
    for (const l of lines) {
      if (skip > 0) { skip--; continue; }
      if (l.startsWith('T ')) skip = Number(l.slice(2));
      else if (l.startsWith('R ')) {
        const [, , , arity, rows] = l.split(' ');
        counted(Number(rows));
        skip = Number(arity);
      }
    }
  };
}
