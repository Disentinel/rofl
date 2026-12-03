#!/bin/bash
# Where one engine's time goes when only its main thread works (ledger f_writing_on_threads_does_not_show_on_four_cores):
#
#   bash scripts/stacks.sh OUT -- rofl ask 'calls[code](A, B)' @js corpus.rofl
#
# runs the command and samples the stacks of all its threads with gdb until it exits (a sample stops the process for
# a moment, so the run is slower), then `python3 scripts/stacks.py OUT` counts the samples by how many threads worked
# and, where the main thread worked alone, by what it did. Needs gdb; a build with line tables names inlined frames
# (`CARGO_PROFILE_RELEASE_DEBUG=line-tables-only cargo build --release`).
OUT=$1; shift; [ "$1" = -- ] && shift
rm -f "$OUT"
"$@" > /dev/null 2> "$OUT.err" & P=$!
sleep 1
while kill -0 $P 2>/dev/null; do
  gdb -p $P -batch -ex "thread apply all bt 70" 2>/dev/null | grep -E "^(#|Thread)" >> "$OUT"
  echo "====" >> "$OUT"
  sleep ${GAP:-0.15}
done
wait $P
python3 "$(dirname "$0")/stacks.py" "$OUT"
