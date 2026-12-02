#!/bin/sh
# `npm run scan:oxc -- DIR [FILE] [--out OUT]`: the JS/TS files under DIR through oxc (domains/cs/software/code/lang/js/scanner/oxc_scan), raw [ast_oxc] facts
set -e
cargo build --release -q --manifest-path domains/cs/software/code/lang/js/scanner/oxc_scan/Cargo.toml
exec domains/cs/software/code/lang/js/scanner/oxc_scan/target/release/oxc_scan "$@"
