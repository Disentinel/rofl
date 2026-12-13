//! `facts/port-corpus/`, the oracle every conformance test reads. It is
//! GENERATED (`scripts/port_corpus.ts`) and gitignored, so a test that read
//! whatever is on disk would panic on a fresh clone with a bare "port-corpus"
//! and, worse, pass or fail against a photograph of some older kernel. The
//! generator writes `STAMP` beside it — every file it read, every directory it
//! walked for worlds, every pairing file it looked for and did not find — and
//! `dir()` refuses the corpus unless every line still holds.
//!
//! Regenerating is NOT done here: it takes about seventy seconds of node, and
//! three test binaries running at once would each start it over one
//! directory. The refusal names the command instead.

