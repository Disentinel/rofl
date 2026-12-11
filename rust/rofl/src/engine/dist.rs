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
    /// the edges made here of a closure held in parts whose ends fall to two nodes
    pub(super) crossed: u64,
    /// some node made such an edge, as the last meeting found: every closure's tree is then held whole
    pub(super) trees_whole: bool,
    crossed_any: bool,
    /// the trees went whole at the last meeting: their readers fire again over them once the edges came
    pub(super) refire: bool,
    /// of each order begun on every node for the news met here: the news it was begun for, and the firings that came
    /// back to read them; the news go with it where they are fewer than what came back
    pub(super) begun: FxMap<((u32, u32), u16), (u64, u64)>,
    pub node: u32,
    pub n: u32,
    pub run: String,
    pub ex: std::sync::Arc<dyn Exchange>,
    pub(super) part: Part,
    digest: u64,
    /// the pages given to each node, all phases
    seq: Vec<u64>,
    /// the phase, and in it the pages given to each node and taken of each, and what the last word said of them
    phase: u64,
    given: Vec<u64>,
    taken: Vec<u64>,
    said_at: Option<(Vec<u64>, Vec<u64>, u64)>,
    word: u64,
    /// pages come of later phases, by node
    later: Vec<std::collections::VecDeque<Vec<u8>>>,
    link: Option<std::sync::Arc<Link>>,
    pub said: Said,
    pub(super) began: Option<std::time::Instant>,
    /// The relations the question reads, which node 0 holds whole to answer it; none, every relation
    pub answer: Option<Vec<String>>,
    /// what the next page to each node takes: facts, each with the holders it still goes to (`FILL`: a fact of a page
    /// that node asked for), and firings to go on there
    out: Vec<Vec<(FactId, u64)>>,
    out_c: Vec<(Vec<Carry>, Vec<Option<Term>>)>,
    /// the firings the others sent here, to go on, their slots one after the other
    pub(super) came: (Vec<Carry>, Vec<Option<Term>>),
    /// where each node loaded only its own files: which node loads each, and the given facts it gives the others
    pub files: Option<Files>,
    /// the facts taken are given ones, of files another node loaded
    pub(super) take_given: bool,
    /// PAGES GIVEN: a firing that reads a page another node holds is sent on to it; once a node has sent on as many
    /// firings to read a page as it has facts (`hot`), the page is given to it with every fact under it, and from then
    /// on every fact that comes to it, as the node that holds it sends each new one on to the nodes it gave it
    /// (`subs`). The pages this node was given, as `page_key`s
    pub(super) cached: FxSet<u64>,
    /// the pages given each node
    answers: Vec<Vec<(Sym, u8, Term)>>,
    /// the pages due to the others (`hot`), and the pages given this node, taken
    pub(super) asked_in: Vec<(u32, Sym, u8, Term)>,
    pub(super) answered_in: Vec<(Sym, u8, Term)>,
    /// of the pages this node holds, the nodes that asked for them, by the page; and the relations of those
    pub(super) subs: FxMap<(Sym, u8, Term), u64>,
    /// the firings each node sent on to read a page held here: once they are as many as its facts, the page is given
    pub(super) hot: FxMap<((Sym, u8, Term), u32), u32>,
    pub(super) subs_rel: FxSet<Sym>,
    /// the facts taken that go on, each with the holders it still goes to; and those that came of a page asked
    pub(super) todo_in: FxMap<FactId, u64>,
    pub(super) fill_in: FxSet<FactId>,
}

/// THE FILES SPLIT: every node loads the core (the model, the facts that name no one file) alike, then only the files
/// that fall to it, the largest first to the node that has the fewest bytes so far; a name of its files is then made
/// after the core, and travels by its content.
#[derive(Clone, Default)]
pub struct Files {
    pub(super) node_of: std::sync::Arc<FxMap<Box<str>, u32>>,
    /// the relations a file has facts of: held by their keys, not whole
    pub(super) rels: FxSet<Box<str>>,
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
        let rels = files.iter().flat_map(|f| f.2.iter().map(|r| r.clone().into_boxed_str())).collect();
        (Files { node_of: std::sync::Arc::new(node_of), rels, ..Files::default() }, mine)
    }

    /// The core is loaded: what is made from here on is this node's own.
    pub fn core_loaded(&mut self, h: &Heap, facts: FactId) {
        self.s0 = h.syms.len().min(crate::dict::SHARED0 as usize) as Sym;
        self.f0 = h.funcs_len();
        self.own = facts;
    }
}

/// A firing sent to go on at another node: its rule (component, place), its order and step, and where the slots
/// bound stand among those of the firings it came with.
#[derive(Clone)]
pub(super) struct Carry {
    pub(super) rule: (u32, u32),
    pub(super) ord: u16,
    pub(super) pos: u16,
    pub(super) slots: (u32, u32),
    pub(super) tag: Tag,
    /// a firing begun here for news another node met, sent with them: the news it reads here
    pub(super) news: Option<Vec<FactId>>,
    /// or the keys of those news, by the mask its news step asks them by: a firing whose key is none of them ends here
    pub(super) sieve: Option<Sieve>,
    /// the node that sent it on
    pub(super) from: u32,
}

/// The keys of a round's news, in order.
pub(super) type Sieve = std::sync::Arc<[u64]>;

impl Carry {
}

/// The node and round whose news a firing meets: a firing begun where other premises are fewer than the news goes
/// back to the node that met them, and reads the news of that round.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Tag {
    pub(super) node: u32,
    pub(super) round: u32,
}

/// The threads that give this node's pages and take the others': one gives in order, one per node takes its pages in
/// order as they appear.
struct Link {
    ex: std::sync::Arc<dyn Exchange>,
    out: std::sync::Mutex<std::sync::mpsc::Sender<(String, Vec<u8>)>>,
    inbox: std::sync::Mutex<std::sync::mpsc::Receiver<(u32, Vec<u8>)>>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    fault: std::sync::Arc<std::sync::Mutex<Option<String>>>,
}

impl Drop for Link {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        self.ex.close();
    }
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

/// Where a relation's facts are held: by the values at `pos` (places of its pattern, 1 its first argument), the first
/// saying the node that meets a fact as news; on every node; and on node 0 too, which answers the question.
#[derive(Clone, Default, Debug)]
pub(super) struct Route {
    pub(super) pos: Vec<u8>,
    pub(super) all: bool,
    pub(super) zero: bool,
    /// the edges or condition of a closure held in parts
    pub(super) tree: bool,
}

/// Which node holds and meets what: a fact by the values its rules ask it by, a rule nothing splits by its name.
#[derive(Clone)]
pub(super) struct Part {
    pub(super) node: u32,
    pub(super) n: u32,
    /// the names and functors below these were made before the pass, alike on every node
    s0: Sym,
    f0: u32,
    pub(super) routes: std::sync::Arc<FxMap<Sym, Route>>,
    /// node 0 holds every relation: the question reads them all
    zero_all: bool,
    /// the node each name made before the pass falls to, `BY_FILE` where its file placed it
    place: std::sync::Arc<Vec<u32>>,
    /// where the files are split, the node each falls to
    files: std::sync::Arc<FxMap<Box<str>, u32>>,
}

impl Part {
    fn base(&self, t: Term) -> bool {
        match t.kind() {
            TermK::Atom(s) | TermK::Str(s) => s < self.s0,
            TermK::Func(f) => f < self.f0,
            _ => true,
        }
    }








    /// The node a fact goes to next of the holders `todo` it has still to go to: by number, `last` the last; none
    /// where it has been to every one.
    pub(super) fn hop(todo: u64, last: u32) -> Option<u32> {
        let rest = todo & !(1 << last);
        if rest != 0 {
            Some(rest.trailing_zeros())
        } else {
            (todo >> last & 1 != 0).then_some(last)
        }
    }



    /// Whether a fact of `rel` is held by the node its argument at place `j` falls to.
    pub(super) fn held_by(&self, rel: Sym, j: u8) -> bool {
        self.routes.get(&rel).filter(|r| !r.pos.is_empty()).map_or(j == 1, |r| r.pos.contains(&j))
    }

    /// Whether every node holds the facts of `rel`.
    pub(super) fn whole(&self, rel: Sym) -> bool {
        self.routes.get(&rel).is_some_and(|r| r.all)
    }

}

impl Dist {
    pub fn new(node: u32, n: u32, run: String, ex: std::sync::Arc<dyn Exchange>) -> Dist {
        Dist {
            node,
            n,
            run,
            ex,
            part: Part { node, n, s0: 0, f0: 0, routes: Default::default(), zero_all: false, place: Default::default(), files: Default::default() },
            digest: 0,
            seq: vec![0; n as usize],
            phase: 0,
            given: vec![0; n as usize],
            taken: vec![0; n as usize],
            said_at: None,
            word: 0,
            later: vec![Default::default(); n as usize],
            link: None,
            said: Said::default(),
            began: None,
            answer: None,
            out: vec![Vec::new(); n as usize],
            out_c: vec![(Vec::new(), Vec::new()); n as usize],
            came: (Vec::new(), Vec::new()),
            crossed: 0,
            trees_whole: false,
            crossed_any: false,
            refire: false,
            begun: FxMap::default(),
            files: None,
            take_given: false,
            cached: FxSet::default(),
            answers: vec![Vec::new(); n as usize],
            asked_in: Vec::new(),
            answered_in: Vec::new(),
            subs: FxMap::default(),
            hot: FxMap::default(),
            subs_rel: FxSet::default(),
            todo_in: FxMap::default(),
            fill_in: FxSet::default(),
        }
    }



    fn link(&self) -> Result<&Link, String> {
        let l = self.link.as_deref().ok_or("the nodes were never met")?;
        match l.fault.lock().unwrap().take() {
            Some(e) => Err(e),
            None => Ok(l),
        }
    }

    fn give(&self, key: String, b: Vec<u8>) -> Result<(), String> {
        self.link()?.out.lock().unwrap().send((key, b)).map_err(|_| "the thread that gives pages is gone".to_string())
    }



    /// A firing to go on at node `to`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn carry(&mut self, to: u32, rule: (u32, u32), ord: u16, pos: u16, slots: &[Option<Term>], tag: Tag, news: Option<Vec<FactId>>, sieve: Option<Sieve>) {
        self.said.carried += 1;
        let (cs, sl) = &mut self.out_c[to as usize];
        cs.push(Carry { rule, ord, pos, slots: (sl.len() as u32, slots.len() as u32), tag, news, sieve, from: self.node });
        sl.extend_from_slice(slots);
    }

    /// A fact to go to node `to`, and from there to the holders `todo` (`FILL`: nowhere).
    pub(super) fn send(&mut self, to: u32, id: FactId, todo: u64) {
        self.said.sent += 1;
        self.out[to as usize].push((id, todo));
    }


    /// Whether something taken waits to be met: firings, pages due to the others, pages given this node.
    pub(super) fn waiting(&self) -> bool {
        !self.came.0.is_empty() || !self.asked_in.is_empty() || !self.answered_in.is_empty()
    }

    /// A page this node holds given to node `from`: what comes to it from here on goes to `from` too.
    pub(super) fn answer(&mut self, from: u32, page: (Sym, u8, Term)) {
        self.said.answered += 1;
        *self.subs.entry(page).or_default() |= 1 << from;
        self.subs_rel.insert(page.0);
        self.answers[from as usize].push(page);
    }
}

impl Eval {

}

impl Dist {

}

