//! ONE WORLD ON SEVERAL NODES. Every node loads the same files, so the names and terms it has when the pass starts are
//! numbered alike on each (a digest says so, or the run is refused). A fact is held only by the nodes that a rule
//! asks it on: a premise read by a key goes to the node the value at one argument of that key falls to (the first
//! keyed argument a variable fills), so the facts of a relation are held by those of its arguments its rules ask it
//! by (`Route`). A firing goes on where the facts it reads next are: at a premise held elsewhere, what it bound so far
//! is sent to that node, which goes on from that premise (`Carry`). A fact concluded goes from one of its holders to
//! the next, and the last meets it as news: when it does, every holder has it, so of the facts of one firing the one
//! held last finds the others.
//!
//! A node does not wait for the others between rounds: what a round sends a node goes out as a page
//! (`run/<run>/<from>/<to>/<seq>`), and the pages come in as they are taken. Only before a rule that asks that a
//! relation be whole (a negation, an aggregate, a closure answered from its tree) do the nodes wait for one another:
//! each, when it has nothing left, says how many pages it gave each node and took of each
//! (`run/<run>/m/<phase>/<node>`), and the phase is over when every page given was taken and two readings of all of
//! it agree. Until then a node meets news with every rule of the phase, as a fact can come before the node reaches
//! the rule that reads it. A term born during the pass travels by its content, every other by its number.
use super::*;

/// Where the nodes leave their pages: a store's keys.
pub trait Exchange: Send + Sync {
    fn put(&self, key: &str, bytes: &[u8]) -> Result<(), String>;
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, String>;
    /// This node is done: a channel to the others closes once every node said so.
    fn close(&self) {}
}

#[derive(Clone)]
pub struct Dist {
    pub node: u32,
    pub n: u32,
    pub run: String,
    pub ex: std::sync::Arc<dyn Exchange>,
    pub said: Said,
    /// The relations the question reads, which node 0 holds whole to answer it; none, every relation
    pub answer: Option<Vec<String>>,
    /// where each node loaded only its own files: which node loads each, and the given facts it gives the others
    pub files: Option<Files>,
}

/// THE FILES SPLIT: every node loads the core (the model, the facts that name no one file) alike, then only the files
/// that fall to it, the largest first to the node that has the fewest bytes so far; a name of its files is then made
/// after the core, and travels by its content.
#[derive(Clone, Default)]
pub struct Files {
    s0: Sym,
    f0: u32,
    /// the first of this node's own files' facts
    pub(super) own: FactId,
}

impl Files {
    /// Each file (its name, its bytes, the relations it has facts of) to a node; and what this node loads.
    pub fn split(n: u32, node: u32, files: &[(String, usize, Vec<String>)]) -> (Files, Vec<usize>) {
        let mut by: Vec<usize> = (0..files.len()).collect();
        by.sort_by(|&a, &b| files[b].1.cmp(&files[a].1).then(files[a].0.cmp(&files[b].0)));
        let mut load = vec![0usize; n as usize];
        let (mut node_of, mut mine) = (FxMap::default(), Vec::new());
        for i in by {
            let k = (0..n as usize).min_by_key(|&k| load[k]).unwrap();
            load[k] += files[i].1;
            node_of.insert(files[i].0.clone().into_boxed_str(), k as u32);
            if k as u32 == node {
                mine.push(i);
            }
        }
        mine.sort_unstable();
        (Files { ..Files::default() }, mine)
    }

    /// The core is loaded: what is made from here on is this node's own.
    pub fn core_loaded(&mut self, h: &Heap, facts: FactId) {
        self.s0 = h.syms.len().min(crate::dict::SHARED0 as usize) as Sym;
        self.f0 = h.funcs_len();
        self.own = facts;
    }
}

/// The node and round whose news a firing meets: a firing begun where other premises are fewer than the news goes
/// back to the node that met them, and reads the news of that round.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Tag {
    pub(super) node: u32,
    pub(super) round: u32,
}

/// What the exchanges cost, said at the end of a run.
#[derive(Default, Clone, Copy)]
pub struct Said {
    pub rounds: u64,
    pub phases: u64,
    /// the facts given and taken, those of the kernel's ledgers kept here, and the facts held here
    pub sent: u64,
    pub kept: u64,
    pub taken: u64,
    pub held: u64,
    /// the firings sent to go on elsewhere, and taken to go on here
    pub carried: u64,
    pub carried_in: u64,
    /// the pages given this node, and the facts that came with them
    pub answered: u64,
    pub filled: u64,
    pub bytes: u64,
    pub talk_ms: u64,
    pub take_ms: u64,
    pub pass_ms: u64,
}

impl Dist {
    pub fn new(node: u32, n: u32, run: String, ex: std::sync::Arc<dyn Exchange>) -> Dist {
        Dist {
            node,
            n,
            run,
            ex,
            said: Said::default(),
            answer: None,
            files: None,
        }
    }
}

