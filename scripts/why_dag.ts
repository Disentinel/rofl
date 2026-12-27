// scripts/why_dag.ts — the rule by which a `K [above]` reference of `why` and `whynot` is read, as code
// (f_why_is_a_dag_and_a_proof_is_its_distinct_positions), so that an answer can be expanded back into the tree
// it stands for and compared with the tree the engine writes with the DAG off.
//
//   A FACT OR CELL reference `H [above]` or `H [above] (cell N)` stands for the block of the ONE line before it that
//   begins with `H ` (or is `H`), is not itself a reference, `[cycle]`, `[axiom]` or `[past tick]` line, and ends
//   with the same `(cell N)` or none. A past-tick premise (`K  <= r @tick t [past tick]`) is not a block.
//   A WHYNOT reference, the only child of a line `failed premise: K`, stands for the child lines of the first
//   earlier `failed premise: K` line AT THE SAME INDENT (the same level, so the same depth below it) whose first
//   child is a rule line or a `no rule concludes` line, not a `[depth limit ..]`, `[node limit ..]`, `[cycle]` or
//   `[above]` line.

const ind = (l: string): number => l.length - l.trimStart().length;
const CUT = /^\[(depth limit|node limit)|\[cycle\]$|\[above\]$/;

/** The text the references stand for, or why it cannot be read; null when it is longer than `max` lines. */
export function expandRefs(text: string, max = 400_000): string[] | string | null {
  const lines = text.split('\n');
  const deep = lines.map(ind), said = lines.map((l) => l.trimStart());
  const parts = said.map((t): [string, string] => { const m = /^(.*?)( \(cell \d+\))?$/.exec(t)!; return [m[1], m[2] ?? '']; });
  const end = (i: number): number => { let j = i + 1; while (j < lines.length && deep[j] > deep[i]) j++; return j; };
  const parentOf = (i: number): number | null => { for (let j = i - 1; j >= 0; j--) if (deep[j] < deep[i]) return j; return null; };
  const out: string[] = [];
  let err: string | null = null;
  /** What a line stands for: itself (null), the lines [from, to) of a block above it, or nothing that can be read. */
  type Block = { from: number; to: number } | string | null;
  const resolve = (i: number): Block => {
    const [bare, cell] = parts[i];
    if (!bare.endsWith(' [above]')) return null;
    const head = bare.slice(0, -' [above]'.length);
    const parent = parentOf(i);
    if (parent !== null && said[parent] === `failed premise: ${head}`) {
      for (let j = 0; j < parent; j++) {
        if (said[j] !== said[parent] || deep[j] !== deep[parent] || deep[j + 1] <= deep[j]) continue;
        if (!CUT.test(said[j + 1])) return { from: j + 1, to: end(j) };
      }
      return `no demonstration for ${head} at line ${i}`;
    }
    const cands: number[] = [];
    for (let j = 0; j < i; j++) {
      const u = said[j], [ub, uc] = parts[j];
      if (!(u === head || u.startsWith(head + ' ')) || uc !== cell) continue;
      if (ub.endsWith(' [above]') || ub.endsWith(' [cycle]') || ub.endsWith(' [axiom]') || ub.endsWith(' [past tick]')) continue;
      cands.push(j);
    }
    return cands.length === 1 ? { from: cands[0], to: end(cands[0]) } : `${cands.length} blocks for ${head}${cell} at line ${i}`;
  };
  // (a line is written many times in the tree and stands for the same block each time)
  const blocks: Block[] = [];
  const emit = (i: number, shift: number): boolean => {
    if (out.length > max) return false;
    const b = blocks[i] === undefined ? (blocks[i] = resolve(i)) : blocks[i];
    if (typeof b === 'string') { err = b; return true; }
    if (b === null) { out.push(' '.repeat(Math.max(0, deep[i] + shift)) + said[i]); return true; }
    const sh = deep[i] + shift - deep[b.from];
    for (let j = b.from; j < b.to; j++) if (!emit(j, sh)) return false;
    return true;
  };
  for (let i = 0; i < lines.length; i++) if (!emit(i, 0)) return null;
  return err ?? out;
}

/** Does the answer, expanded by the rule, equal the tree `tree` (the same engine with the DAG off)? null: fine. */
export function dagProblem(dag: string, tree: () => string): string | null {
  if (!dag.includes(' [above]')) return null;
  const x = expandRefs(dag);
  if (x === null) return null;
  if (typeof x === 'string') return x;
  const nz = (s: string): string => s.replace(/(\?[\w$]+)#\d+/g, '$1#N');
  const t = tree();
  // the DAG spends no node on a literal it refers to, so it can demonstrate what the tree's node limit cut
  if (t.includes('[node limit ')) return null;
  return nz(x.join('\n')) === nz(t) ? null : 'the references do not expand to the tree';
}
