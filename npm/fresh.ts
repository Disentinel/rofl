// The facts `rofl scan` wrote, held to the code they are of. A question over a project's world (`.rofl/world.rofl`) asked
// after an edit would answer of the text before it, each row at a line that says something else by now
// (f_an_edit_was_answered_from_the_old_text). So before a question is asked the files the scan read are looked at: where
// one changed, came or went, the scan runs again as it was run, over those files alone (ROFL_SCAN_STALE), and says so in
// one line. Facts written elsewhere (`--out code.rofl`) are a file of the person's own: they are said to be behind, and left.
import { spawnSync } from 'node:child_process';
import * as fs from 'node:fs';
import * as path from 'node:path';
import { gitIgnores } from '../domains/cs/software/code/js/scanner/git_ignores.ts';

const VERBS = ['ask', 'why', 'whynot', 'excise'];
/** What each scanner reads: a file of its kind that came is one it has not seen. */
const JS = /(?<!\.d|\.min)\.(js|ts|tsx|mjs|cjs|jsx|mts|cts)$/, RUST = /\.rs$/;

/** The comment lines a file of facts opens with. */
function head(file: string): string[] {
  const fd = fs.openSync(file, 'r'), chunk = Buffer.alloc(1 << 20);
  try {
    for (let text = '', n = 0; ;) {
      n = fs.readSync(fd, chunk);
      text += chunk.toString('utf8', 0, n);
      const lines = text.split('\n'), end = lines.findIndex((l) => l !== '' && !l.startsWith('--'));
      if (end >= 0 || n === 0) return end >= 0 ? lines.slice(0, end) : lines;
    }
  } finally { fs.closeSync(fd); }
}

/** Code under `dir` that no scan read, where the folder is new or something came into it. */
function come(dir: string, code: RegExp, known: Set<string>, dirs: Set<string>, since: number, out: string[]): void {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const at = path.join(dir, e.name);
    if (e.isDirectory()) { if (!e.name.startsWith('.') && e.name !== 'node_modules' && !dirs.has(at)) come(at, code, known, dirs, since, out); }
    else if (code.test(e.name) && !known.has(at) && fs.statSync(at).ctimeMs > since) out.push(at);
  }
}

/** What moved since the scan that wrote `file`, and how it was run; undefined where the file says no scan. */
export function moved(file: string): { cwd: string; args: string[]; files: string[] } | undefined {
  const lines = head(file), scan = lines.find((l) => l.startsWith('-- scan: '));
  if (scan === undefined) return undefined;
  const { root, cwd, args } = JSON.parse(scan.slice(9)) as { root: string; cwd: string; args: string[] };
  const since = fs.statSync(file).mtimeMs, known = new Set(lines.filter((l) => l.startsWith('-- reads: ')).map((l) => l.slice(10)));
  const dirs = new Set<string>([root]), files: string[] = [];
  let came: string[] = [];
  for (const f of known) {
    for (let d = path.dirname(f); d.startsWith(root + path.sep) && !dirs.has(d); d = path.dirname(d)) dirs.add(d);
    const s = fs.statSync(f, { throwIfNoEntry: false });
    if (!s || (s.isFile() && s.mtimeMs > since)) files.push(f);
  }
  // (a file that comes into a folder, or leaves it, moves the folder's own time)
  for (const d of dirs) if ((fs.statSync(d, { throwIfNoEntry: false })?.mtimeMs ?? 0) > since) come(d, args.includes('@rust') ? RUST : JS, known, dirs, since, came);
  if (came.length > 0 && !args.includes('@rust')) {
    const no = [...gitIgnores(root)];
    came = came.filter((f) => { const rel = path.relative(root, f).replaceAll(path.sep, '/'); return !no.some((i) => (i.endsWith('/') ? rel.startsWith(i) : rel === i)); });
  }
  return { cwd, args, files: [...files, ...came] };
}

/** Before a question: the project's facts made current, and a word of the ones named that are behind. */
export function fresh(argv: string[], scanner: string): void {
  if (!VERBS.includes(argv[0])) return;
  let dir = process.cwd();
  while (!fs.existsSync(path.join(dir, '.rofl/world.rofl')) && path.dirname(dir) !== dir) dir = path.dirname(dir);
  const world = path.join(dir, '.rofl/world.rofl'), own = fs.existsSync(world)
    ? [...fs.readFileSync(world, 'utf8').matchAll(/^loads\("([^"]+)"\)\./gm)].map((m) => path.resolve(path.dirname(world), m[1])) : [];
  const named = argv.slice(2).filter((a) => a.endsWith('.rofl') && fs.existsSync(a)).map((a) => path.resolve(a));
  for (const file of new Set([...own, ...named])) {
    if (!fs.statSync(file, { throwIfNoEntry: false })?.isFile()) continue;
    const m = moved(file);
    if (!m || m.files.length === 0) continue;
    const n = m.files.length, some = m.files.slice(0, 3).map((f) => path.relative(process.cwd(), f)).join(', ') + (n > 3 ? ', …' : '');
    const what = `${n} file${n === 1 ? '' : 's'} moved since the scan (${some})`;
    if (path.basename(path.dirname(file)) !== '.rofl') {
      console.error(`${what}: ${path.relative(process.cwd(), file)} is behind, and so are the answers; scan it again: rofl scan ${m.args.join(' ')} --out ${path.relative(process.cwd(), file)}`);
      continue;
    }
    const t = Date.now();
    const ran = spawnSync(process.execPath, [...process.execArgv, scanner, ...m.args, '--out', file], { cwd: m.cwd, env: { ...process.env, ROFL_SCAN_PREVIOUS: file, ROFL_SCAN_STALE: m.files.join('\n') }, encoding: 'utf8', maxBuffer: 1 << 28 });
    if (ran.status === 0) console.error(`${what}: taken in, ${((Date.now() - t) / 1000).toFixed(1)} s`);
    else console.error(`${ran.stderr.trim()}\n${what}: ${ran.status === 2 ? 'taken in, but for what is refused above' : `the scan failed (exit ${ran.status}), so the answers are of the text before`}`);
  }
}
