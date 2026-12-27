// scripts/alarms.ts — the declared worlds (facts/checks.rofl) as facts for models/engine/alarms.rofl: which count of missing
// answers no alarm hears. `npm test` runs it beside the worlds; `--facts` prints the facts. The rules are the model's.
import * as fs from 'node:fs';
import * as path from 'node:path';
import { Rofl } from '../src/api.ts';
import { parseProgram } from '../src/parser.ts';
import { declared, expectedRefusals } from './goldens.ts';

const ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname), '..');
const read = (f: string): string => fs.readFileSync(path.join(ROOT, f), 'utf8');
const checks = (f: string): boolean => f.startsWith('examples/') || f.endsWith('oracle.rofl');

/** Every relation a body reads, under a `not`, an aggregate or a term too. */
function named(x: unknown, out: Set<string>): Set<string> {
  if (Array.isArray(x)) for (const y of x) named(y, out);
  else if (x && typeof x === 'object') {
    const o = x as Record<string, unknown>;
    if (typeof o.rel === 'string') out.add(o.rel);
    if (o.k === 'f') out.add(o.name as string);
    for (const v of Object.values(o)) named(v, out);
  }
  return out;
}

export function alarmFacts(): string {
  const refused = new Set([...expectedRefusals()].map((x) => x.split('\t')[1]));
  const q = JSON.stringify, out = new Set<string>(), seen = new Set<string>();
  for (const w of declared()) {
    for (const f of w.files.map((x) => path.relative(ROOT, x)).filter((x) => checks(x) && x.endsWith('.rofl') && fs.existsSync(path.join(ROOT, x)))) {
      out.add(`loads(${q(w.name)}, ${q(f)}).`);
      if (seen.has(f)) continue;
      seen.add(f);
      const text = read(f);
      let clauses;
      try { clauses = parseProgram(text); } catch (e) {
        // a file that is there to be refused concludes nothing
        if (refused.has(path.basename(f)) || text.includes('-- expect-refusal:')) continue;
        throw new Error(`${f}: ${(e as Error).message}`);
      }
      for (const c of clauses) {
        const h = c.head.rel, a = c.head.args[0];
        if (h === 'alarm' && a?.k === 'a') out.add(`says_alarm(${q(f)}, ${q(a.name)}).`);
        if (c.body.length === 0) continue;
        out.add(`concluded(${q(f)}, ${q(h)}).`);
        for (const r of named(c.body, new Set())) if (r !== h) out.add(`reads(${q(f)}, ${q(h)}, ${q(r)}).`);
      }
    }
  }
  return [...out].join('\n') + '\n';
}

if (process.argv.includes('--facts')) console.log(alarmFacts());
else {
  const r = new Rofl();
  for (const [what, text] of [['boot.rofl', read('boot.rofl')], ['models/engine/alarms.rofl', read('models/engine/alarms.rofl')], ['the declared worlds', alarmFacts()]]) {
    const got = r.load(text);
    if (!got.ok) throw new Error(`${what} does not load: ${got.diagnostics.join('; ')}`);
  }
  if (r.evaluate(20_000_000).partial) { console.log('UNHEARD unknown: the budget cut the evaluation'); process.exit(1); }
  const rows = (rel: string): string[] => r.query(`${rel}(F, R)`).rows.map((x) => `${JSON.parse(String(x.bindings.R))} of ${JSON.parse(String(x.bindings.F))}`).sort();
  const bad = [
    ...rows('unheard').map((x) => `UNHEARD ${x}: it counts what a check misses and no alarm hears it; say \`alarm(R).\` beside its rule`),
  ];
  for (const b of bad) console.log(b);
  const n = r.query('counts(F, R)').rows.length;
  if (n === 0) { console.log('UNHEARD nothing: no count was found, the scan is blind'); process.exit(1); }
  console.log(`${n} counts of missing answers, ${bad.length ? `${bad.length} unheard` : 'every one heard by an alarm'}`);
  process.exit(bad.length ? 1 : 0);
}
