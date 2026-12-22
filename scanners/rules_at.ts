// scanners/rules_at.ts FILE...: where each rule is written: `rule_at(R, File, Line, End)`, R its id in the kernel's
// reflection, so the rows join with `concludes(R, H)` and `premise_lit(R, K, L)` of a world that loads the same files.
import fs from 'node:fs';
import { parseProgram } from '../src/parser.ts';
import { ruleIdOf } from '../src/reflect.ts';

console.log('edb(rule_at).');
for (const file of process.argv.slice(2)) {
  const lines = fs.readFileSync(file, 'utf8').split('\n');
  let from = -1;
  for (let i = 0; i < lines.length; i++) {
    if (from < 0 && /^\s*(--.*)?$/.test(lines[i])) continue;
    if (from < 0) from = i;
    let clauses;
    try { clauses = parseProgram(lines.slice(from, i + 1).join('\n')); } catch { continue; }
    for (const c of clauses) if (c.body.length > 0) console.log(`rule_at(${ruleIdOf(c)}, "${file}", ${from + 1}, ${i + 1}).`);
    from = -1;
  }
  if (from >= 0) throw new Error(`${file}:${from + 1}: a clause that does not parse to the end of the file`);
}
