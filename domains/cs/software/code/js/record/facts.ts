// facts.ts SITES LOGDIR TREE — what the run said (runtime.cjs), as facts over the nodes the model names: TREE is
// oxc_scan's output with `start`, whose ids are the ids of the scan the model reads. To stdout, in [ran].
import * as fs from 'node:fs';
import * as path from 'node:path';
import * as readline from 'node:readline';

const [sitesFile, logs, tree] = process.argv.slice(2);
const start = new Map<string, number>(), kind = new Map<string, string>(), file = new Map<string, string>(), kid = new Map<string, string>(), short = new Set<string>();
for await (const l of readline.createInterface({ input: fs.createReadStream(tree) })) {
  let m;
  if ((m = /^node\[ast_oxc\]\((\S+), (\w+), "(.*)"\)\.$/.exec(l))) { kind.set(m[1], m[2]); file.set(m[1], m[3]); }
  else if ((m = /^start\[ast_oxc\]\((\S+), (\d+)\)\.$/.exec(l))) start.set(m[1], +m[2]);
  else if ((m = /^child\[ast_oxc\]\((\S+), (callee|property|field|expression|value), 0, (\S+)\)\.$/.exec(l))) kid.set(m[1] + ' ' + m[2], m[3]);
  else if ((m = /^attr\[ast_oxc\]\((\S+), (?:method, true|kind, "?[gs]et"?)\)\.$/.exec(l))) short.add(m[1]);
}
// the model names a method by its definition, not by the function in it: of a class, and `{ m() {} }`, not `{ m: () => {} }`
const named = new Map<string, string>();
for (const [k, v] of kid) if (k.endsWith(' value') && (kind.get(k.slice(0, -6)) === 'method_definition' || short.has(k.slice(0, -6)))) named.set(v, k.slice(0, -6));
const at = new Map<string, string>();
const depth = (n: string): number => { const c = kid.get(n + ' callee'); return kind.get(n) === 'call_expression' && c && kind.get(c) === 'call_expression' ? depth(c) + 1 : 0; };
for (const [n, k] of kind) {
  const f = file.get(n), s = start.get(n);
  if (k === 'call_expression' || k === 'new_expression') {
    let c = kid.get(n + ' callee')!, name = c;
    for (const p of ['property', 'field', 'expression']) if (/member|field/.test(kind.get(c) ?? '') && kid.has(c + ' ' + p)) name = kid.get(c + ' ' + p)!;
    at.set(`call ${f} ${s} ${start.get(name) ?? s} ${depth(n)}`, n);
  } else if (k === 'function' || k === 'arrow_function_expression') at.set(`fn ${f} ${s}`, named.get(n) ?? n);
  else if (k === 'throw_statement' || k === 'try_statement') at.set(`${k.slice(0, k.indexOf('_'))} ${f} ${s}`, n);
}
const lost = new Map<string, number>();
const sites = fs.readFileSync(sitesFile, 'utf8').trimEnd().split('\n');
const node = sites.map((l) => {
  const [k, f, a, b, , d] = l.split('\t');
  const n = k === 'call' || k === 'new' ? at.get(`call ${f} ${a} ${b} ${d}`) : k === 'throw' || k === 'try' ? at.get(`${k} ${f} ${a}`) : at.get(`fn ${f} ${a}`) ?? at.get(`fn ${f} ${b}`);
  if (!n) lost.set(k, (lost.get(k) ?? 0) + 1);
  return { n, k };
});
const most = new Map<string, number>(), rows = new Set<string>(), how = new Map<string, Set<string>>();
for (const g of fs.readdirSync(logs)) for (const l of fs.readFileSync(path.join(logs, g), 'utf8').split('\n')) {
  const a = l.split(' '), N = (i: string) => node[+i]?.n;
  if ('SFT'.includes(a[0]) && a.length === 3) { const n = N(a[1]); if (n) most.set(`${{ S: 'site', F: 'entered', T: 'thrown' }[a[0]]}[ran](${n}, `, Math.max(+a[2], most.get(`${{ S: 'site', F: 'entered', T: 'thrown' }[a[0]]}[ran](${n}, `) ?? 0)); }
  else if (a[0] === 'P' && N(a[1]) && N(a[2])) rows.add(`run[ran](${N(a[1])}, ${N(a[2])}, ${a[3]}).`);
  else if (a[0] === 'I' && N(a[2])) rows.add(a[1] === '-1' ? `by_itself[ran](top, ${N(a[2])}, ${a[3]}).` : `by_itself[ran](${N(a[1])}, ${N(a[2])}, ${a[3]}).`);
  else if (a[0] === 'K' && N(a[1]) && N(a[2])) rows.add(`caught[ran](${N(a[1])}, ${N(a[2])}).`);
  else if (a[0] === 'X' || a[0] === 'C') { const [h, m] = a[2].split('|'), n = N(a[1]); if (n) rows.add(a[0] === 'X' ? `did[ran](${n}, ${JSON.stringify(h)}, ${JSON.stringify(m)}, ${a[3]}).` : `host_call[ran](${n}, ${JSON.stringify(h)}, ${JSON.stringify(m)}).`);
    // what an argument said: `Date|/0`, given none; `process|on/0="SIGINT"`
    const w = /^([^/]*)\/(\d+)(?:=(.*))?$/.exec(m);
    if (w) rows.add(w[3] === undefined ? `given_n[ran](${JSON.stringify(h)}, ${JSON.stringify(m)}, "${w[1]}", ${w[2]}).` : `given[ran](${JSON.stringify(h)}, ${JSON.stringify(m)}, "${w[1]}", ${w[2]}, ${decodeURIComponent(w[3])}).`); }
}
node.forEach(({ n, k }) => { if (n && 'constructor accessor generator'.includes(k)) rows.add(`shape[ran](${n}, ${k}).`); });
// the files whose functions say that they ran: of another file the run says nothing
for (const f of new Set(sites.map((l) => l.split('\t')[1]))) rows.add(`taped[ran](${JSON.stringify(f)}).`);
process.stdout.write([...[...most].map(([k, v]) => `${k}${v}).`), ...rows].sort().join('\n') + '\n');
console.error(`${node.length} places, not in the tree: ${[...lost].map(([k, v]) => `${v} ${k}`).join(', ') || 'none'}`);
