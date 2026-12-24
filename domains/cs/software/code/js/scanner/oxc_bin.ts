// Where the oxc scanner is: this tree's build (made when it is missing), else the one beside the installed engine.
import * as fs from 'node:fs';
import * as path from 'node:path';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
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

/** The prefix of every node id of a file: oxc_scan's (domains/cs/software/code/js/scanner/oxc_scan, `prefix`), which names the volume a file cools to. */
export const idPrefix = (file: string): string => 'n' + createHash('sha256').update(file).digest('hex').slice(0, 16) + '_';
/** a node id in a fact's text; group 1 is its file's hash */
export const NODE = /\bn([0-9a-f]{16})_[0-9a-z]+/g;
