//! The driver for ring1's generated tokenizer tables.
//!
//! `ring1_tables.rs` is GENERATED from `examples/ring1/ring1.rofl` and holds
//! nothing but data: the relations, their productions, the valued relations and
//! the projections. This file walks those tables and is written once — the same
//! division a parser generator makes between an LR table and its driver.
//!
//! WHY TABLES RATHER THAN GENERATED CONTROL FLOW. Reading these rules produced
//! six offset-and-frame mistakes in one day, every one of which would have
//! become a wrong-but-compiling Rust function. A table can be read; a generated
//! loop has to be re-derived to be checked.
//!
//! THE EVALUATION IS ONE FIXPOINT over spans and valued relations TOGETHER, not
//! ordered phases. Phasing it by the apparent layering is what left `punct`
//! empty in the first draft: `punct(I, lpar) :- kind(I, lpar), code_at(I)`
//! needs a span, and spans read valued relations, so the graph is mutual.
use std::collections::{HashMap, HashSet};

use crate::ring1_lexer::{kind_of, states, Kind, State};

#[derive(Clone, Copy)]
pub enum Test {
    Kind(i64, &'static str),
    Char(i64, &'static str),
    State(i64, &'static str),
    Pred(i64, &'static str),
    Not(&'static Test),
}

#[derive(Clone, Copy)]
pub(crate) enum Step {
    Test(usize, Test),
    Consume(&'static str),
    Search(Test),
    Valued(&'static str),
}

#[derive(Clone, Copy)]
pub(crate) enum Prod {
    Chain { steps: &'static [Step], end_off: Option<i64> },
    While { step: &'static [Test] },
}

pub struct Rel { pub name: &'static str, pub prods: &'static [Prod] }

/// Characters, their classes and the automaton's state at each position.
///
/// THE NAMES ARE COMPUTED ONCE. The tables carry classes as strings — they are
/// generated from rule text — and the first driver rebuilt the name on EVERY
/// test at EVERY position with `format!("{k:?}").to_lowercase()`. That is a
/// heap allocation and a case fold inside the hot loop, and it is where the
/// constant went: the driver was linear at 13 ms per KiB, which is a thousand
/// times the host parser for the tokenizer alone.
pub struct World {
    pub ch: Vec<char>,
    pub kind: Vec<Kind>,
    pub state: Vec<State>,
    kind_name: Vec<String>,
    state_name: Vec<String>,
}

impl World {
    pub fn new(src: &str) -> World {
        let ch: Vec<char> = src.chars().collect();
        let kind: Vec<Kind> = ch.iter().map(|c| kind_of(*c)).collect();
        let state = states(src);
        let kind_name = kind.iter().map(|k| format!("{k:?}").to_lowercase()).collect();
        let state_name = state.iter().map(|s| format!("{s:?}").to_lowercase()).collect();
        World { ch, kind, state, kind_name, state_name }
    }
    pub fn len(&self) -> usize { self.ch.len() }
    pub fn is_empty(&self) -> bool { self.ch.is_empty() }
}

