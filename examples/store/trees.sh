#!/bin/sh
# trees.sh: the tree worlds in trees/ in one process and in three meeting over tcp, each question's answers compared:
# a tree of three files, and one whose edges cross them (docs/cli.md, *One world on several engines*). Needs `cargo
# build --release` in rust/, or ROFL=<binary>. Exit 1 on an answer that differs.
cd "$(dirname "$0")"
rofl=${ROFL:-../../rust/target/release/rofl}
t=$(mktemp -d)
bad=0
p=$((20000 + $$ % 10000))
for w in trees/tree_parts.rofl trees/tree_cross.rofl; do
  for q in 'top(X)' 'under(X)' 'lone(X)' 'near(C, P)'; do
    one=$(XDG_CACHE_HOME=$t/c $rofl ask "$q" $w 2>/dev/null | sort | md5sum)
    at=tcp://127.0.0.1:$p,127.0.0.1:$((p + 2)),127.0.0.1:$((p + 3))
    p=$((p + 4))
    for i in 0 1 2; do ROFL_STORE=$at ROFL_NODE=$i/3/r$$ XDG_CACHE_HOME=$t/c$i $rofl ask "$q" $w >$t/$i 2>$t/$i.err & done
    wait
    three=$(sort $t/0 | md5sum)
    [ -s $t/0 ] && [ "$one" = "$three" ] && r=same || { r=DIFFERS; bad=1; tail -n 3 $t/*.err; }
    echo "$w $q: $(grep -c . $t/0) lines, $r"
    rm -rf $t/c*
  done
done
rm -rf $t
exit $bad
