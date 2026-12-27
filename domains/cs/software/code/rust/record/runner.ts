// runner.ts OUT BIN ARGS...: what cargo starts each binary by (run.ts). A test binary is only written down, with its
// tests, for run.ts to run beside the others; anything else (`cargo run`, a test of the docs) runs here under callgrind.
import * as fs from 'node:fs';
import * as path from 'node:path';
import { spawnSync } from 'node:child_process';

// what a test starts runs under it too, but an interpreter or a compiler is no code of the sources
export const callgrind = (log: string) => ['-q', '--tool=callgrind', '--trace-children=yes', '--trace-children-skip=*/node,*/python3*,*/git,*/cargo,*/rustc', '--fair-sched=yes', `--callgrind-out-file=${log}/%p`];

if (import.meta.main ?? process.argv[1] === import.meta.filename) {
  const [out, bin, ...args] = process.argv.slice(2);
  const listed = /-[0-9a-f]{16}$/.test(bin) && !args.includes('--list') ? spawnSync(bin, [...args, '--list', '--format', 'terse'], { encoding: 'utf8', maxBuffer: 1 << 28 }).stdout : '';
  const tests = [...listed.matchAll(/^(.+): test$/gm)].map((m) => m[1]);
  if (tests.length) {
    fs.appendFileSync(path.join(out, 'tests.jsonl'), JSON.stringify({ bin, args, tests, cwd: process.cwd(), env: process.env }) + '\n');
    process.exit(0);
  }
  process.exit(spawnSync('valgrind', [...callgrind(path.join(out, 'log')), bin, ...args], { stdio: 'inherit' }).status ?? 1);
}
