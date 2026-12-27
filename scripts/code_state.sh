#!/bin/sh
# What each function of the engine is for and where it stands in its life (models/product/state.rofl):
# `sh scripts/code_state.sh [REF]...`, the versions to read before the tree as it stands (default: the last tag of each
# of 1.9, 2.0 and 2.1), in time order. A version takes about half a minute and is kept under .cache/product/state/.
set -e
rofl=rust/target/${ROFL_PROFILE:-release}/rofl
out=.cache/product/state/$(cat $(git ls-files domains/cs/software/code/rust domains/cs/software/code/roles models/engine/features.rofl scripts/code_state.sh) | cksum | cut -d' ' -f1)
mkdir -p $out
cargo build --release -q --manifest-path domains/cs/software/code/rust/scanner/rs_tree/Cargo.toml
[ $# -gt 0 ] || set -- rofl-nb-1.9.0 rofl-nb-2.0.2 rofl-nb-2.1.0
cat > $out/asks.rofl <<'Q'
asks(entry_kind). asks(does). asks(idle). asks(fn_span).
idle(Q, Who) :- unused_fn[code](F, Who), fn_q[rust](F, Q).
fn_span(Q, File, A, B) :- fn_q[rust](F, Q), at[tree](F, File, A), ends[tree](F, B).
fn_span(Q, File, A, A) :- fn_q[rust](F, Q), at[tree](F, File, A), not ends[tree](F, _).
Q
ask() { # the tree of the engine at $1, its answers to $2
  domains/cs/software/code/rust/scanner/rs_tree/target/release/rs_tree "$1" rust/rofl/ > $2.rs.rofl
  $rofl load --json --space 80000000 --budget 4000000000 --ask 'entry_kind(D,N,K)' --ask 'does(D,N,Q)' --ask 'idle(Q,W)' \
    --ask 'fn_span(Q,F,A,B)' @rust models/engine/features.rofl $out/asks.rofl $2.rs.rofl > $2.tmp 2> $2.err || { cat $2.err >&2; exit 1; }
  mv $2.tmp $2; rm $2.rs.rofl
}
said=
for ref in "$@"; do
  a=$out/$(git rev-parse "$ref:rust/rofl").json
  if [ ! -s $a ]; then
    tree=$(mktemp -d)
    git archive "$ref" rust/rofl | tar x -C "$tree"
    ask "$tree/rust/rofl" $a
    rm -r "$tree"
  fi
  said="$said $ref=$a"
done
a=$out/$(cat $(git ls-files rust/rofl) | cksum | cut -d' ' -f1).json
[ -s $a ] || ask rust/rofl $a
python3 scanners/code_state.py facts $said now=$a > $out/facts.rofl
python3 scanners/code_state.py engine $a > $out/engine.json
python3 scanners/product.py entries $out/engine.json > $out/entries.rofl
$rofl load --ask 'in_state(S,Fns,Lines)' --ask 'decide(Q,Why)' --ask 'aimless_entry(K,W,Fns)' --ask 'stale_said[audit](Q)' \
  boot.rofl models/product/forms.rofl models/product/rofl.rofl models/product/state.rofl models/product/state-said.rofl \
  facts/commands.rofl facts/bench.rofl facts/worklist.rofl $out/entries.rofl $out/facts.rofl
