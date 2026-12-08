#![cfg_attr(not(feature = "old_engine"), allow(unreachable_code, unused_variables, dead_code))]
//! A Rust implementation of the ROFL evaluator.
//!
//! The contract is three lines long and mechanically checkable:
//!
//! ```text
//! snapshot in  ->  evaluate  ->  canonicalState out
//! ```
//!
//! `facts/port-corpus/` is the oracle (`scripts/port_corpus.ts`), and every
//! module here cites the JS file and line it ports.
//!
//! THE CORPUS IS GENERATED, NOT KEPT: it is gitignored, and `rust/run_corpus.sh`
//! regenerates it before every run. It did not always — and a corpus read off
//! disk is a photograph of whatever the kernel was when somebody last ran the
//! generator, which cannot go stale visibly because the seed and the expected
//! output are written in the same instant and agree with each other forever.
//! See `f_the_conformance_corpus_was_a_photograph_of_the_kernel_not_the_kernel`.

/// Planted faults for scripts/agg_breaks.ts, compiled in only under `--features breaks`.
#[macro_use]
pub mod breaks;
pub mod arena;
pub mod journal;
pub mod volume;
/// Where the oracle is, refused when it no longer matches the tree.
pub mod cell;
pub mod corpus;
pub mod dense;
pub mod dict;
pub mod engine;
#[cfg(feature = "net")]
pub mod lan;
/// The engine: a world evaluated on Timely workers (version 2.0).
pub mod mesh;
pub mod wn;
pub mod forest;
pub mod graph;
pub mod image;
/// The kernel's own program and its hash, as the build baked them.
pub mod kernel;
/// A world written as executable Markdown (`X.rofl.md`), read into rules: the port of scripts/read.ts.
pub mod md;
pub mod reflect;
/// GENERATED from examples/ring1/ring1.rofl by scanners/ring1_lexgen.ts.
pub mod ring1_lexer;
/// GENERATED from examples/ring1/ring1.rofl by scanners/ring1_predgen.ts.
pub mod ring1_preds;
/// The driver for the generated tokenizer tables, written once.
pub mod ring1_tok;
/// A hand-written tokenizer, with ring1 as its specification and oracle.
pub mod rofl_lex;
/// A hand-written parser, with ring1 as its specification. It builds ENGINE
/// terms directly — see the note on `rofl_parse::Term` for the measurement
/// that moved it off its own string AST.
pub mod rofl_parse;
/// GENERATED from examples/ring1/ring1.rofl by scanners/ring1_spangen.ts.
pub mod ring1_tables;
/// Loading a ROFL program into the engine: the port of `Rofl.load`.
pub mod program;
pub mod seed;
/// The five verbs the port offers a caller, derived in docs/port-surface.md.
pub mod session;
pub mod watch;
pub mod adapter;
pub mod mcp;
pub mod net;
pub mod openapi;
pub mod roflenox;
#[cfg(feature = "net")]
pub mod login;
pub mod shrug;
pub mod store;
pub mod structure;
/// The read-only detection report: declarations the engine could propose (docs/data-structures.md).
pub mod structures;
/// Semiring tags: the declarations, and the clauses the engine runs for them.
pub mod tag;
pub mod term;

use engine::{Eval, Halt, Mode};
use reflect::{bootstrap_kernel, Vocab};
use term::Heap;

pub struct Loaded {
    pub eval: Eval,
    pub dangling: usize,
}

/// `Rofl.fromSnapshot(seed)` then `evaluate()` — the whole corpus contract.
pub fn load(json: &str, budget: i64) -> Result<Loaded, String> {
    let mut h = Heap::default();
    let v = Vocab::new(&mut h);
    let r = seed::restore(&mut h, &v, json)?;
    let mut store = r.store;
    bootstrap_kernel(&mut h, &v, &mut store);
    let mut eval = Eval::new(h, store, budget, Mode::Rounds, false);
    eval.vclosure_restore();
    Ok(Loaded {
        eval,
        dangling: r.dangling,
    })
}

pub fn describe(e: &Halt) -> String {
    match e {
        Halt::Budget(r, _) => format!("wall: {r}"),
        Halt::Strat(m, _) => m.clone(),
        Halt::Bug(m) => format!("defect: {m}"),
        Halt::Narrowed => "defect: a descending pass escaped its evaluation".into(),
        Halt::Overrun => "defect: a delta-first firing's overrun escaped it".into(),
    }
}
