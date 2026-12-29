import { spawnSync } from 'node:child_process';
import * as fs from 'node:fs';

/** What of a directory git ignores (built code, dist/), as paths from it, a folder ignored whole ending in `/`; nothing
 * where it is no repository, or where git ignores the directory itself: then the person named what they want read. */
export function gitIgnores(dir: string): Set<string> {
  const git = (...args: string[]) => spawnSync('git', ['-C', fs.realpathSync(dir), ...args], { encoding: 'utf8', maxBuffer: 1 << 28 });
  if (git('check-ignore', '-q', '.').status === 0) return new Set();
  const ran = git('ls-files', '-oi', '--exclude-standard', '--directory', '-z');
  return new Set(ran.status === 0 ? ran.stdout.split('\0').filter(Boolean) : []);
}
