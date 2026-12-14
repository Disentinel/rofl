#!/bin/sh
# pods.sh WORLD.rofl [MS...]: one world on three engines (docs/cli.md, *One world on several engines*). For each
# latency (0 1 30 ms by default) engine a evaluates the world alone, then a, b and c evaluate it together, meeting
# through the store: the time of each, the answers' digest (the same on every engine and alone) and what each said of
# the meetings. WORLD is a scanned world in the corpus directory ($CORPUS, else ./corpus), by name.
set -e
cd "$(dirname "$0")"
corpus=${CORPUS:-./corpus}
W=$1; shift
[ $# -gt 0 ] || set -- 0 1 30
dc="docker compose -f compose.yml"
$dc up -d --build >/dev/null
cp "$corpus/$W" "$corpus/.world.rofl"
q="rofl ask 'calls[code](A, B)' @js /corpus/.world.rofl"
run() { # engine, env, label
  s=$(date +%s.%N)
  out=$($dc exec -T $2 "$1" sh -c "rm -rf /cache/rofl; $q 2>/tmp/err | md5sum | cut -c1-8; grep -E '^node|defect' /tmp/err || true")
  printf '  %s %-8s %7.2f s  %s\n' "$1" "$3" "$(echo "$(date +%s.%N) - $s" | bc)" "$(echo "$out" | tr '\n' ' ')"
}
for ms in "$@"; do
  $dc exec -T toxiproxy /toxiproxy-cli toxic remove -n lat s3 >/dev/null 2>&1 || true
  [ "$ms" = 0 ] || $dc exec -T toxiproxy /toxiproxy-cli toxic add -n lat -t latency -a latency="$ms" s3 >/dev/null
  echo "latency $ms ms"
  run a "-e ROFL_STORE=" alone
  r=pods-$ms-$$
  for e in a b c; do
    i=$(printf 'a 0\nb 1\nc 2\n' | awk -v e=$e '$1 == e {print $2}')
    run $e "-e ROFL_NODE=$i/3/$r" "node $i" &
  done
  wait
done
