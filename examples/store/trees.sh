#!/bin/sh
# trees.sh: the tree worlds in trees/ alone and on three engines meeting through a directory, each question's answers
# compared: a tree held in parts, and one whose edges cross the engines' parts, held whole (docs/cli.md, *One world
# on several engines*). Needs `cargo build --release` in rust/. Exit 1 on an answer that differs.
cd "$(dirname "$0")"
rofl=../../rust/target/release/rofl
t=$(mktemp -d)
bad=0
for w in trees/tree_parts.rofl trees/tree_cross.rofl; do
  for q in 'top(X)' 'under(X)' 'lone(X)' 'near(C, P)'; do
    one=$(XDG_CACHE_HOME=$t/c $rofl ask "$q" $w 2>/dev/null | sort | md5sum)
    for i in 0 1 2; do ROFL_STORE=$t/s ROFL_NODE=$i/3/r$$ XDG_CACHE_HOME=$t/c$i $rofl ask "$q" $w >$t/$i 2>/dev/null & done
    wait
    three=$(sort $t/0 | md5sum)
    [ "$one" = "$three" ] && r=same || { r=DIFFERS; bad=1; }
    echo "$w $q: $(grep -c . $t/0) lines, $r"
    rm -rf $t/s $t/c*
  done
done
rm -rf $t
exit $bad
