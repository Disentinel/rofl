// What an edit of a world held by `rofl serve` costs, and the first question of each kind after it, in milliseconds:
//   node --experimental-strip-types scripts/serve_edit.ts [FACTS=200000] [BIN]
// A fact in, a fact out, each five times over (the median told), then a rule in and out.
import { spawn } from 'node:child_process';
import * as readline from 'node:readline';
import { fileURLToPath } from 'node:url';

const n = Number(process.argv[2] ?? 200_000);
const bin = process.argv[3] ?? fileURLToPath(new URL(`../rust/target/${process.env.ROFL_PROFILE ?? 'release'}/rofl`, import.meta.url));
const child = spawn(bin, ['serve'], { stdio: ['pipe', 'pipe', 'inherit'] });
const waits: ((l: string) => void)[] = [];
readline.createInterface({ input: child.stdout }).on('line', (l) => waits.shift()?.(l));

const took = new Map<string, number[]>();
let session: number | undefined;
async function op(name: string, request: object): Promise<any> {
  const t0 = performance.now();
  const line = await new Promise<string>((done) => {
    waits.push(done);
    child.stdin.write(JSON.stringify({ session, ...request }) + '\n');
  });
  took.set(name, [...(took.get(name) ?? []), performance.now() - t0]);
  const answer = JSON.parse(line);
  if (!answer.ok) throw new Error(`${name}: ${line}`);
  return answer;
}

session = (await op('fresh', { op: 'fresh', budget: 1e9, space: 1e9 })).session;
let facts = 'edb(edge).\nedge[b1](g, "p", "shows", "x").\n';
for (let i = 0; i < n; i++) facts += `edge[b1]("${String(i).padStart(64, 'a')}", "source ${i % 5000} of it", "knows", "t${i}").\n`;
await op('load', { op: 'load', rofl: 'red(P, X) :- edge[b1](F, P, "shows", X).\nlate(X) :- red(_, X), not old(X).\nold(X) :- edge[b1](_, _, "old", X).\n' + facts });
await op('evaluate', { op: 'evaluate' });
await op('watch', { op: 'watch', rels: [{ rel: 'red' }, { rel: 'late' }] });
await op('first edit', { op: 'edit', out: [], rofl: 'edge[b1](g9, "p", "shows", "x9").\n' });
const ask = async () => {
  await op('ask after', { op: 'ask', query: 'red(P, X)' });
  await op('why after', { op: 'why', query: 'red("p", "x")' });
  await op('whynot after', { op: 'whynot', query: 'red("p", "y")' });
};
for (let k = 0; k < 5; k++) {
  await op('fact in', { op: 'edit', out: [], rofl: `edge[b1](g${k}, "p", "shows", "x${k}").\n` });
  await ask();
  await op('fact out', { op: 'edit', out: [`edge[b1](g${k}, "p", "shows", "x${k}")`], rofl: '' });
  await ask();
}
await op('rule in', { op: 'load', rofl: 'two(X) :- edge[b1](F, P, "shows", X).\n' });
await op('rule out', { op: 'edit', out: ['two(X) :- edge[b1](F, P, "shows", X).'], rofl: '' });
for (const [name, ms] of took) console.log(name.padEnd(14), ms.sort((a, b) => a - b)[ms.length >> 1].toFixed(1).padStart(9));
child.kill();
process.exit(0);
