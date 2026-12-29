// Where the oxc scanner is: this tree's build (made when it is missing), else the one beside the installed engine.
import * as fs from 'node:fs';
import * as path from 'node:path';
import { availableParallelism } from 'node:os';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { engine } from '../../../../../../npm/platform.ts';

const ROOT = fileURLToPath(new URL('../../../../../..', import.meta.url));

/** The binary, or why there is none. */
export const oxcScan = () => scannerBin('domains/cs/software/code/js/scanner', 'oxc_scan');
/** Rust's scanner, found the same way. */
export const rsTree = () => scannerBin('domains/cs/software/code/rust/scanner', 'rs_tree');

function scannerBin(home: string, name: string): string | { error: string } {
  const manifest = path.join(ROOT, home, name, 'Cargo.toml'), built = path.join(ROOT, home, name, 'target/release', name);
  if (fs.existsSync(manifest)) {
    if (!fs.existsSync(built)) spawnSync('cargo', ['build', '--release', '-q', '--manifest-path', manifest], { stdio: ['ignore', 2, 2] });
    if (fs.existsSync(built)) return built;
  }
  const exe = `${name}${process.platform === 'win32' ? '.exe' : ''}`, e = engine();
  const beside = [path.join(ROOT, 'bin', exe), ...('bin' in e ? [path.join(path.dirname(e.bin), exe)] : [])].find((f) => fs.existsSync(f));
  return beside ?? { error: `no ${name}: build it with cargo build --release --manifest-path ${home}/${name}/Cargo.toml, or install the engine of this platform (@grafema/rofl-<os>-<cpu>)` };
}

/** The project's world asked its first question behind the scan: the questions asked most are evaluated together
 * (`asked_often[fixpointplan]`), so the first an agent asks finds its rows, or waits for this run and evaluates nothing. How long that is, by the facts scanned: 3.5 s of 0.17 M, 7 s of 0.7 M, 31 s of 4.3 M, 83 s of 7.7 M on 4 cores
 * (Budibase and its packages, 2026-12-29). */
export function askBehind(world: string, question: string, facts: number): void {
  const e = engine(), here = path.join(ROOT, 'rust/target/release/rofl');
  const bin = 'bin' in e ? e.bin : fs.existsSync(here) ? here : undefined;
  if (!bin) return;
  const child = spawn(bin, ['ask', question], { argv0: 'bin' in e ? path.join(ROOT, 'rofl') : bin, cwd: path.dirname(path.dirname(world)), detached: true, stdio: 'ignore' });
  child.on('error', () => {});
  child.unref();
  const s = 3 + (facts / 1e5) * (4 / Math.min(4, availableParallelism())), about = s < 10 ? 'some seconds' : `about ${s < 60 ? `${Math.round(s / 10) * 10} s` : `${Math.round(s / 30) / 2} min`}`;
  console.error(`the model is evaluated behind this scan (process ${child.pid}): the first question is answered from it, in ${about} from now; the ones after it take about 1 s`);
}

/** a node id in a fact's text; group 1 is its file's hash */
export const NODE = /\bn([0-9a-f]{16})_[0-9a-z]+/g;
