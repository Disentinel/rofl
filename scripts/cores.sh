#!/bin/bash
# The engine on 4, 8, 16, 32... cores of one machine, two versions side by side, over vscode
# (ledger f_writing_on_threads_does_not_show_on_four_cores). Run from a checkout of this branch:
#
#   bash scripts/cores.sh        # Ubuntu 24.04 x86_64, 32+ cores, 128+ GB RAM, 100 GB disk; 1-2 hours
#
# Installs Rust 1.95 and Node 22 where missing, builds the release engine of this tree and of $OLD (a worktree
# beside it), scans vscode at a pinned commit (platform, then all of src), and runs `rofl ask` over each on the
# first N cores (taskset), a fresh cache each run. Prints a table at the end; everything stays under $W
# (results.tsv, logs/*.err with each run's stderr).
set -euo pipefail
TREE=$(cd "$(dirname "$0")/.." && pwd)
W=${W:-$HOME/cores}
OLD=${OLD:-317e5a8}                        # the engine before writing on cores
VSCODE=eef761e9628e777317a554114f0202a070e98f0b
CORES=${CORES:-"4 8 16 32"}
mkdir -p "$W/logs"; cd "$W"

# --- tools
SUDO=$(command -v sudo || true)
$SUDO apt-get update -qq && $SUDO apt-get install -y -qq git curl build-essential pkg-config python3 util-linux >/dev/null
command -v cargo >/dev/null || curl -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain 1.95.0
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
command -v node >/dev/null || { curl -fsSL https://deb.nodesource.com/setup_22.x | $SUDO bash - >/dev/null; $SUDO apt-get install -y -qq nodejs >/dev/null; }

# --- the engine, two versions, each in its own tree (the binary finds the JS model beside it)
ln -sfn "$TREE" rofl
[ -d rofl-old ] || git -C "$TREE" worktree add -q "$W/rofl-old" "$OLD"
for t in rofl rofl-old; do (cd $t/rust && cargo build --release -q -p rofl); done
# (the scanner's oxc crates ask a newer rustc than the engine's pinned one)
rustup toolchain install -q --profile minimal stable >/dev/null
(cd rofl && npm ci -s >/dev/null && cargo +stable build --release -q --manifest-path models/lang/js/scanner/oxc_scan/Cargo.toml)

# --- vscode at a pinned commit, scanned once
if [ ! -d vscode ]; then
  git clone -q --filter=blob:none --no-checkout https://github.com/microsoft/vscode.git vscode
  git -C vscode checkout -q $VSCODE
fi
# (exit 2 where oxc refuses a file, a few fixtures in vscode: the rest is scanned)
scan() { [ -s "$2" ] || (cd rofl && npm run -s scan -- "$W/vscode/$1" --out "$2" 2>"$W/logs/scan-$(basename $2).err") || [ $? = 2 ]; }
scan src/vs/platform "$W/vs_platform.rofl"
scan src "$W/vs_all.rofl"
echo "scanned: platform $(find vscode/src/vs/platform -name '*.ts' | wc -l) files, all $(find vscode/src -name '*.ts' | wc -l) files"

# --- runs: wall seconds, peak RSS, the answer's hash
N=$(nproc)
run() { # tree corpus cores
  local log="$W/logs/$1-$(basename $2 .rofl)-$3"
  local cache; cache=$(mktemp -d)
  taskset -c 0-$(($3 - 1)) env XDG_CACHE_HOME="$cache" ROFL_CACHE_GB=0 python3 -c '
import sys, subprocess, time, resource
t = time.time()
subprocess.run(sys.argv[2:], stdout=open(sys.argv[1] + ".out", "w"), stderr=open(sys.argv[1] + ".err", "w"))
open(sys.argv[1] + ".time", "w").write(f"{time.time() - t:.1f} {resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss}\n")
' "$log" timeout 1800 "$W/$1/rust/target/release/rofl" ask 'calls[code](A, B)' @js "$2"
  rm -rf "$cache"
  read -r secs kb < <(tail -1 "$log.time")
  local md5; md5=$(sort "$log.out" | md5sum | cut -c1-8)
  printf "%s\t%s\t%s\t%s\t%s\t%s\n" "$1" "$(basename $2 .rofl)" "$3" "$secs" "$((kb / 1024))" "$md5" | tee -a "$W/results.tsv"
}
printf "tree\tcorpus\tcores\tseconds\tpeak_MB\tanswer\n" > results.tsv
for c in $CORES; do
  [ "$c" -le "$N" ] || continue
  for t in rofl-old rofl; do run $t "$W/vs_platform.rofl" $c; done
done
for c in $CORES; do
  [ "$c" -ge 16 ] && [ "$c" -le "$N" ] || continue
  run rofl "$W/vs_all.rofl" $c
done
column -t results.tsv
