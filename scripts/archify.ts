// archify.ts — a flowchart or an architecture a world says (domains/cs/hci/archify), drawn by Archify's
// renderers (third_party/archify, Apache-2.0) into one self-contained HTML page.
//   npm run archify -- flowchart|architecture FILE... [--out F.html] [--title T] [--preset classic|signal-flow|blueprint|editorial]
// The files are a world as `rofl load` takes them (`@js` and other libraries included); `@archify` is added.
// The Rust engine of ROFL_PROFILE (release) answers; the world's `flowchart_problem` / `architecture_problem` refuse.
import { execFileSync } from 'node:child_process';
import * as fs from 'node:fs';
import * as os from 'node:os';
import * as path from 'node:path';

const TREE = path.resolve(import.meta.dirname, '..');
const ROFL = path.join(TREE, 'rust/target', process.env.ROFL_PROFILE ?? 'release', 'rofl');
const ARCHIFY = path.join(TREE, 'third_party/archify/renderers');

const args = process.argv.slice(2);
const flag = (name: string): string | undefined => {
  const i = args.indexOf(name);
  return i < 0 ? undefined : args.splice(i, 2)[1];
};
const out = flag('--out');
const title = flag('--title');
const preset = flag('--preset') ?? 'classic';
const [kind, ...files] = args;
if (!['flowchart', 'architecture'].includes(kind ?? '') || files.length === 0) {
  console.error('usage: npm run archify -- flowchart|architecture FILE... [--out F.html] [--title T] [--preset P]');
  process.exit(1);
}

type Value = string | number;
const value = (v: string): Value => v.startsWith('"') ? JSON.parse(v) : /^-?\d+$/.test(v) ? Number(v) : v;
const asks: Record<string, string> = kind === 'flowchart'
  ? { problem: 'flowchart_problem(S, W)', main: 'flowchart_main(C, S)', lane: 'flowchart_lane(L, T)', node: 'flowchart_node(S, L, C, K, T, N)', edge: 'flowchart_edge(A, B, W)' }
  : { problem: 'architecture_problem(S, W)', node: 'architecture_part(P, K, T, N)', edge: 'architecture_link(A, B, W)' };
asks.legend = 'archify_legend(K, T)';
asks.unit = 'archify_count_word(W)';
const qs = Object.values(asks).flatMap(q => ['--ask', q]);
let said: string;
try {
  said = execFileSync(ROFL, ['load', ...files, '@archify', ...qs, '--json'], { encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'inherit'] });
} catch (e) {
  console.error(`rofl load refused the world:\n${(e as { stdout?: string }).stdout ?? e}`);
  process.exit(2);
}
const rows: Record<string, Value[][]> = {};
said.trim().split('\n').forEach((line, i) => {
  const a = JSON.parse(line);
  if (!a.ok) { console.error(`${Object.values(asks)[i]}: ${a.error}`); process.exit(2); }
  rows[Object.keys(asks)[i]] = (a.rows as string[][]).map(r => r.map(value));
});
if (rows.problem.length) {
  for (const [s, w] of rows.problem) console.error(`${s}: ${w}`);
  process.exit(3);
}

const unit = rows.unit.length ? ` ${rows.unit[0][0]}` : '';
const text = (v: Value): string => typeof v === 'number' ? `${v}${unit}` : v;
const id = (v: Value): string => String(v).replace(/[^A-Za-z0-9_-]/g, '_');
const named = title ?? path.basename(files[files.length - 1]).replace(/\.rofl(\.md)?$/, '');
const html = path.resolve(out ?? `${named}.${kind}.html`);
const legend = rows.legend.length ? { legend: { entries: Object.fromEntries(rows.legend.map(([k, t]) => [String(k), { label: String(t) }])) } } : {};
const meta = { title: named, output: path.basename(html), feedback_links: false, visual_preset: preset, ...legend };
const edges = rows.edge.map(([a, b, w], k) => ({ id: `e${k}`, from: id(a), to: id(b), ...(w !== '' ? { label: text(w) } : {}) }));
const ir = kind === 'flowchart'
  ? {
      schema_version: 2, diagram_type: 'workflow', meta,
      lanes: rows.lane.map(([l, t]) => ({ id: id(l), label: String(t) })),
      phases: [], groups: [], cards: [],
      ...(rows.main.length > 1 ? { mainPath: rows.main.sort((a, b) => Number(a[0]) - Number(b[0])).map(([, s]) => id(s)) } : {}),
      nodes: rows.node.map(([s, l, c, k, t, n]) => ({ id: id(s), lane: id(l), col: c, type: k, label: String(t), ...(n !== '' ? { sublabel: text(n) } : {}) })),
      edges,
    }
  : {
      schema_version: 1, diagram_type: 'architecture', layout: { mode: 'auto' }, meta,
      components: rows.node.map(([p, k, t, n]) => ({ id: id(p), type: k, label: String(t), ...(n !== '' ? { sublabel: text(n) } : {}) })),
      connections: edges,
    };
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'rofl-archify-'));
const json = path.join(dir, `${kind}.json`);
fs.writeFileSync(json, JSON.stringify(ir, null, 2));
const renderer = kind === 'flowchart' ? 'workflow/render-workflow.mjs' : 'architecture/render-architecture.mjs';
try {
  execFileSync(process.execPath, [path.join(ARCHIFY, renderer), json, html], { stdio: 'inherit' });
} catch {
  console.error(`Archify refused the picture; its input is kept at ${json}`);
  process.exit(3);
}
fs.rmSync(dir, { recursive: true });
