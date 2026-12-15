#!/bin/sh
# PHP runs the fixture once for each x of 0, 1, 2, 6 and writes every probe it passed, by run, to ../runs.rofl:
# seen(Run, Tag), what control-oracle.rofl sets against expected.rofl. Needs php on PATH.
set -e
cd "$(dirname "$0")"
out=../runs.rofl
echo "-- runs.rofl — WRITTEN BY verify/run.sh: the probes PHP passed running the fixture with x of 0, 1, 2, 6" > $out
echo "edb(seen). edb(run)." >> $out
for x in 0 1 2 6; do
  rm -f /tmp/php-control-probes
  PROBE_OUT=/tmp/php-control-probes php ../src/App/main.php $x > /dev/null 2>&1 || true
  echo "run($x)." >> $out
  sort -u /tmp/php-control-probes | awk -v r=$x '{ printf "seen(%s, \"%s\").\n", r, $1 }' >> $out
done
