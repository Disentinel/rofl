// built.ts BIN HOME DIR TREE OUT: the calls the compiler wrote into BIN, of the functions of the sources alone.
//
// `objdump -l` asks the line of every instruction by a walk over the table of lines: 35 minutes for a binary of 150 MB.
// Here objdump gives the code without lines, readelf the table once, and each call is looked up in it: 15 s, the same
// lines. A function is of the sources when its first line is in a file under DIR or one TREE names. HOME is where the
// paths the compiler wrote begin. In OUT: a function with its symbol, the line it starts at, its calls each after its line.
import * as fs from 'node:fs';
import * as path from 'node:path';
import { execFileSync } from 'node:child_process';

const [bin, home, dir, tree, out] = process.argv.slice(2);
const each = (command: string, f: (line: string) => void) => {
  // the table is longer than one string holds
  const b = execFileSync('sh', ['-c', command, 'sh', bin], { maxBuffer: 2 ** 31 - 1, stdio: ['ignore', 'pipe', 'ignore'] });
  for (let i = 0, e; i < b.length; i = e + 1) { e = b.indexOf(10, i); if (e < 0) e = b.length; f(b.latin1Slice(i, e)); }
};
type Row = [at: number, file: number, line: number];
const files: string[] = [], ids = new Map<string, number>(), passed = new Set<number>(), parts: Row[][] = [];
const id = (f: string) => { if (!ids.has(f)) { ids.set(f, files.length); files.push(path.resolve(home, f)); } return ids.get(f)!; };
let unit = 0, file = 0, part: Row[] = [];
each('readelf -W --debug-dump=decodedline "$1"', (s) => {
  const r = /^\S.*? +(\d+|-) +0x([0-9a-f]+)/.exec(s), h = r ? null : /^(CU: )?(.+?):(\[\+\+\])?$/.exec(s);
  if (h) { file = id(h[2]); if (h[1]) unit = file; }
  if (!r) return;
  if (+r[1] > 1) passed.add(file);
  part.push([parseInt(r[2], 16), file, r[1] === '-' ? 0 : +r[1]]);
  // what the linker threw away stands at the bottom of memory; the next part begins in the unit's own file, said nowhere
  if (r[1] === '-') { if (part[0][0] >= 4096) parts.push(part); part = []; file = unit; }
});
const rows = parts.sort((a, b) => a[0][0] - b[0][0]).flat();
const near = (at: number) => { let a = 0, b = rows.length; while (a < b) { const m = (a + b) >> 1; if (rows[m][0] <= at) a = m + 1; else b = m; } return rows[a - 1]; };
const named = new Set(fs.readFileSync(tree, 'utf8').split('\n')), under = fs.realpathSync(dir) + '/', ours = new Map<number, boolean>();
const mine = (f: number) => {
  if (!ours.has(f)) { const p = files[f], far = /\/registry\/src\/[^/]+\/(.*)/.exec(p)?.[1]; ours.set(f, p.startsWith(under) ? fs.existsSync(p) : !!far && named.has(far)); }
  return ours.get(f)!;
};
const said = [...passed].map((f) => `${files[f]}:2`);
let sym = '', last = '', on = false;
each(`LC_ALL=C objdump -d --no-show-raw-insn "$1" | grep -E '^[0-9a-f]+ <|\tcall +[0-9a-f]+ <'`, (s) => {
  const h = /^([0-9a-f]+) <.+>:$/.exec(s), r = near(parseInt(h ? h[1] : s, 16));
  if (h) { on = !!r && mine(r[1]); sym = s; last = ''; }
  if (!on || !r || !r[2]) return;
  const l = `${files[r[1]]}:${r[2]}`;
  if (sym) { said.push(sym); sym = ''; }
  if (l !== last) said.push(last = l);
  if (!h) said.push(s);
});
fs.writeFileSync(out + '.new', said.join('\n'), 'latin1');
fs.renameSync(out + '.new', out);
