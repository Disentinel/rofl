#!/bin/sh
# .NET runs the fixture once for each x of 0, 1, 2, 6 and writes every probe it passed, by run, to ../runs.rofl:
# seen(Run, Tag), what control-oracle.rofl sets against expected.rofl. Needs a .NET 10 SDK on PATH.
set -e
cd "$(dirname "$0")"
dotnet build -c Release -o /tmp/cs-control-bin App.csproj > /dev/null
out=../runs.rofl
echo "-- runs.rofl — WRITTEN BY verify/run.sh: the probes .NET passed running the fixture with x of 0, 1, 2, 6" > $out
echo "edb(seen). edb(run)." >> $out
for x in 0 1 2 6; do
  rm -f /tmp/cs-control-probes
  PROBE_OUT=/tmp/cs-control-probes dotnet /tmp/cs-control-bin/App.dll $x > /dev/null 2>&1 || true
  echo "run($x)." >> $out
  sort -u /tmp/cs-control-probes | awk -v r=$x '{ printf "seen(%s, \"%s\").\n", r, $1 }' >> $out
done
rm -rf obj bin
