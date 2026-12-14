#!/bin/sh
# bench.sh WORLD.rofl EDITED.rofl [MS...]: for each latency (0 1 30 ms by default) engine a computes the world and
# gives it to the store, b takes it, a takes the edit and gives what moved, b takes that, c takes the whole edited
# world: the time of each and what the engine said of the store. WORLD and EDITED are scanned worlds (`npm run scan
# -- DIR --out F`) in the corpus directory ($CORPUS, else ./corpus), by name; the engines read /corpus/.world.rofl.
set -e
cd "$(dirname "$0")"
corpus=${CORPUS:-./corpus}
W=$1; E=$2; shift 2
[ $# -gt 0 ] || set -- 0 1 30
dc="docker compose -f compose.yml"
$dc up -d --build >/dev/null
ask() {
  s=$(date +%s.%N)
  said=$($dc exec -T "$1" sh -c "rofl ask 'calls[code](A, B)' @js /corpus/.world.rofl 2>&1 >/dev/null | grep -i store || true")
  printf '  %s %-12s %7.2f s  %s\n' "$1" "$2" "$(echo "$(date +%s.%N) - $s" | bc)" "$said"
}
for ms in "$@"; do
  $dc exec -T toxiproxy /toxiproxy-cli toxic remove -n lat s3 >/dev/null 2>&1 || true
  [ "$ms" = 0 ] || $dc exec -T toxiproxy /toxiproxy-cli toxic add -n lat -t latency -a latency="$ms" s3 >/dev/null
  $dc exec -T minio sh -c 'rm -rf /data/rofl/worlds'
  for e in a b c; do $dc exec -T "$e" rm -rf /cache/rofl; done
  echo "latency $ms ms"
  cp "$corpus/$W" "$corpus/.world.rofl"
  ask a computes; ask b takes; ask b again
  cp "$corpus/$E" "$corpus/.world.rofl"
  ask a edits; ask b takes_edit; ask c takes_whole
done
