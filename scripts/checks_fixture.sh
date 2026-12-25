#!/bin/sh
# The facts and the marked lines of examples/checks/code, for the worlds checks_js, checks_rust and checks_twins: npm run checks:fixture
set -e
cd "$(dirname "$0")/../examples/checks/code"
R=../../../domains/cs/software/code
$R/rust/scanner/rs_tree/target/release/rs_tree rust "" | sed -e '/^-- reads:/d' -e '/^-- root:/d' > rust-facts.rofl
node --experimental-strip-types $R/js/scanner/cli.ts js --out js-facts.rofl > /dev/null 2>&1
sed -i.bak -e '/^-- reads:/d' -e '/^-- root:/d' js-facts.rofl && rm js-facts.rofl.bak
$R/rust/scanner/rs_tree/target/release/rs_tree twins "" --twins | sed -e '/^-- reads:/d' -e '/^-- root:/d' > twins-facts.rofl
$R/js/scanner/oxc_scan/target/release/oxc_scan twins --twins 2> /dev/null | sed -e '/^-- reads:/d' -e '/^-- root:/d' >> twins-facts.rofl
for l in rust js twins; do
  (cd $l && grep -noE '// !.*' *.* | grep -v '!NAME' | sed -E 's/^([^:]+:)?([0-9]+):\/\/ !(.*)$/\1\2:\3/; s/^([0-9]+):/lib.rs:\1:/' | sed -E 's/^([^:]+):([0-9]+):(.*)$/must(\3, "\1", \2)./') > $l-must.rofl
done
