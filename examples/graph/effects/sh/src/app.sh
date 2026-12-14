#!/bin/bash
# one command per area of effects/bash.rofl
fetch() { curl -s "$1"; command wget -q "$1"; }
reach() { ssh host true; nc -z host 80; ping -c1 host; }
resolve() { nslookup example.org; dig example.org; }
slurp() { cat "$1"; head -n1 "$1"; sha256sum "$1"; source ./lib.sh; }
spill() { cp a b; mv a b; touch f; mkdir -p d; chmod +x f; mktemp; tee out; }
purge() { rm -rf d; rmdir d; command rm -f f; }
inspect() { ls -la; stat f; test -f f; find . -name x; du -s .; }
launch() { sudo ls; nohup sleep 1; exec bash; eval "$1"; xargs echo; timeout 5 true; }
finish() { trap cleanup EXIT; kill -9 "$1"; exit 1; }
environ() { export A=1; unset A; printenv HOME; env; }
machine() { uname -a; hostname; id -u; nproc; }
tick() { date; sleep 1; }
dice() { shuf -n1 f; uuidgen; }
ask() { read -r x; mapfile -t y; }
say() { echo hi; printf '%s\n' hi; tput clear; }
lookup() { command -v git; builtin cd /; }
cleanup() { say; }
curl() { echo "not the curl of the system"; }
fetch_raw() { command curl -s http://x; }
