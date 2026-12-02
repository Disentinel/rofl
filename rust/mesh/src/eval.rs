//! One worker of the evaluation, the same on a thread and on a node. A time is (layer, round, hop): a new fact
//! of round r is put into the arrangements at hop 0 of round r+1 and starts its plans when every worker is past
//! that hop; a partial solution goes to the worker of the next key at the next hop; a derived fact goes to the
//! worker of its hash, which drops it if it is held already. Timely says when a time is over everywhere.

use crate::plan::{Act, Program, Src, Step, T};
use crate::store::{Arrangement, Set};
use crate::val::{self, Val};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Msg {
    pub to: u32,
    pub data: Vec<u64>,
}

const DER: u64 = 1 << 60;
const INS: u64 = 2 << 60;
const PRB: u64 = 3 << 60;
const KIND: u64 = 15 << 60;

pub fn time(s: u64, r: u64, h: u64) -> u64 {
    (s << 40) | (r << 8) | h
}
pub fn round_of(t: u64) -> u64 {
    t & !0xff
}
pub fn stratum_of(t: u64) -> u64 {
    t >> 40
}
fn next_round(t: u64) -> u64 {
    round_of(t) + 256
}

#[derive(Default, Clone)]
pub struct Stats {
    pub rounds: u64,
    pub firings: u64,
    pub derived: u64,
    pub sent: u64,
    pub probes: u64,
    pub reads: u64,
    pub seal_ns: u64,
}

pub struct Cx {
    pub me: usize,
    pub peers: usize,
    pub sets: Vec<Set>,
    /// New facts by the round they start in.
    pub news: BTreeMap<u64, Vec<(u32, u32)>>,
    /// Rows for the arrangements, by the round they join them: records of [arrangement, row].
    pub inserts: BTreeMap<u64, Vec<u64>>,
    pub out_hop: Vec<Vec<u64>>,
    pub out_round: Vec<Vec<u64>>,
    pub stats: Stats,
    row: Vec<Val>,
}

/// The arrangements of every worker of this process, by worker: each writes its own between rounds, and all
/// read all of them during a round.
pub type Shards = Arc<Vec<RwLock<Vec<Arrangement>>>>;

pub struct Worker {
    pub prog: Arc<Program>,
    pub shards: Shards,
    pub cx: Cx,
}

pub fn shards(prog: &Program, peers: usize) -> Shards {
    Arc::new((0..peers).map(|_| RwLock::new(prog.arrs.iter().map(|a| Arrangement::new(prog.rels[a.rel].arity, a.key.len())).collect())).collect())
}

macro_rules! read_all {
    ($shards:expr, $g:ident, $sh:ident) => {
        let $g: Vec<_> = $shards.iter().map(|s| s.read().unwrap()).collect();
        let $sh: Vec<&Vec<Arrangement>> = $g.iter().map(|x| &**x).collect();
    };
}

#[inline]
fn owner_key(arr: usize, key: &[Val], peers: usize) -> usize {
    (val::hash_row(arr as u64 + 1, key) % peers as u64) as usize
}
#[inline]
fn owner_fact(rel: usize, row: &[Val], peers: usize) -> usize {
    (val::hash_row((rel as u64) << 32 | 7, row) % peers as u64) as usize
}

fn eval(t: &T, slots: &[Val]) -> Option<Val> {
    match t {
        T::Var(v) => Some(slots[*v as usize]),
        T::Const(c) => Some(*c),
        T::Func(name, args) => {
            let vs: Option<Vec<Val>> = args.iter().map(|a| eval(a, slots)).collect();
            let vs = vs?;
            let d = val::dict();
            if vs.len() == 2 {
                if let (Some(a), Some(b)) = (val::as_int(vs[0]), val::as_int(vs[1])) {
                    let op = d.text(*name);
                    let r = match op.as_deref() {
                        Some("+") => a.checked_add(b),
                        Some("-") => a.checked_sub(b),
                        Some("*") => a.checked_mul(b),
                        Some("/") => if b == 0 { None } else { Some(a.div_euclid(b)) },
                        Some("mod") => if b == 0 { None } else { Some(a.rem_euclid(b)) },
                        _ => return Some(d.func(*name, &vs)),
                    };
                    return r.map(val::int);
                }
            }
            Some(d.func(*name, &vs))
        }
    }
}

fn test(op: &str, a: Val, b: Val) -> bool {
    match op {
        "=" | "is" | "==" => a == b,
        "!=" | "\\=" => a != b,
        _ => match (val::as_int(a), val::as_int(b)) {
            (Some(x), Some(y)) => match op {
                "<" => x < y,
                ">" => x > y,
                "<=" | "=<" => x <= y,
                ">=" => x >= y,
                _ => false,
            },
            _ => false,
        },
    }
}

impl Cx {
    pub fn new(me: usize, peers: usize, prog: &Program) -> Cx {
        Cx {
            me,
            peers,
            sets: prog.rels.iter().map(|r| Set::new(r.arity)).collect(),
            news: BTreeMap::new(),
            inserts: BTreeMap::new(),
            out_hop: vec![Vec::new(); peers],
            out_round: vec![Vec::new(); peers],
            stats: Stats::default(),
            row: Vec::new(),
        }
    }

    /// A fact this worker owns: held already, or new for the next round.
    pub fn derive(&mut self, prog: &Program, rel: usize, row: &[Val], cur: u64) {
        let Some(i) = self.sets[rel].insert(row) else { return };
        self.stats.derived += 1;
        let r = next_round(cur);
        self.news.entry(r).or_default().push((rel as u32, i as u32));
        for &a in &prog.rels[rel].arrs {
            let arr = &prog.arrs[a];
            self.row.clear();
            self.row.extend(arr.perm.iter().map(|&c| row[c]));
            let o = owner_key(a, &self.row[..arr.key.len()], self.peers);
            let buf = if o == self.me { self.inserts.entry(r).or_default() } else { &mut self.out_round[o] };
            buf.push(INS | a as u64);
            buf.extend_from_slice(&self.row);
        }
    }

    fn emit(&mut self, prog: &Program, rel: usize, row: &[Val], cur: u64) {
        let o = owner_fact(rel, row, self.peers);
        if o == self.me {
            self.derive(prog, rel, row, cur);
        } else {
            self.stats.sent += 1;
            self.out_hop[o].push(DER | rel as u64);
            self.out_hop[o].extend_from_slice(row);
        }
    }
}

/// Bind the premise a plan starts at from one of its rows; false if the row does not match.
#[inline]
fn bind(src: &[Src], row: &[Val], slots: &mut [Val]) -> bool {
    for (i, s) in src.iter().enumerate() {
        match s {
            Src::Bind(v) => slots[*v as usize] = row[i],
            Src::Eq(v) => {
                if slots[*v as usize] != row[i] {
                    return false;
                }
            }
            Src::Is(c) => {
                if *c != row[i] {
                    return false;
                }
            }
        }
    }
    true
}

pub fn exec(prog: &Program, arrs: &[&Vec<Arrangement>], cx: &mut Cx, p: usize, k: usize, slots: &mut [Val], cur: u64) {
    let plan = &prog.plans[p];
    if k == plan.steps.len() {
        let rule = &prog.rules[plan.rule];
        let mut row = [0u64; 32];
        let n = rule.head.args.len();
        for (i, a) in rule.head.args.iter().enumerate() {
            match eval(a, slots) {
                Some(v) => row[i] = v,
                None => return,
            }
        }
        cx.stats.firings += 1;
        cx.emit(prog, rule.head.rel, &row[..n], cur);
        return;
    }
    match &plan.steps[k] {
        Step::Look { arr, key, acts, ver, neg } => {
            let mut kb = [0u64; 32];
            let n = key.len();
            for (i, t) in key.iter().enumerate() {
                match eval(t, slots) {
                    Some(v) => kb[i] = v,
                    None => return,
                }
            }
            let o = owner_key(*arr, &kb[..n], cx.peers);
            if o >= arrs.len() {
                cx.stats.probes += 1;
                let buf = &mut cx.out_hop[o];
                buf.push(PRB | (p as u64) << 16 | k as u64);
                buf.extend_from_slice(&slots[..prog.rules[plan.rule].nvars]);
                return;
            }
            let a = &arrs[o][*arr];
            if *neg {
                if !a.any(&kb[..n]) {
                    exec(prog, arrs, cx, p, k + 1, slots, cur);
                }
                return;
            }
            let ver = *ver;
            a.look(&kb[..n], ver, cur, |row| {
                cx.stats.reads += 1;
                for (i, act) in acts.iter().enumerate() {
                    let v = row[n + i];
                    match act {
                        Act::Bind(s) => slots[*s as usize] = v,
                        Act::Eq(s) => {
                            if slots[*s as usize] != v {
                                return;
                            }
                        }
                    }
                }
                exec(prog, arrs, cx, p, k + 1, slots, cur);
            });
        }
        Step::Test { op, l, r } => {
            if let (Some(a), Some(b)) = (eval(l, slots), eval(r, slots)) {
                if test(op, a, b) {
                    exec(prog, arrs, cx, p, k + 1, slots, cur);
                }
            }
        }
        Step::Let { var, e } => {
            if let Some(v) = eval(e, slots) {
                slots[*var as usize] = v;
                exec(prog, arrs, cx, p, k + 1, slots, cur);
            }
        }
    }
}

impl Worker {
    pub fn new(me: usize, peers: usize, prog: Arc<Program>, shards: Shards) -> Worker {
        let cx = Cx::new(me, peers, &prog);
        Worker { prog, shards, cx }
    }

    /// The facts of the texts this worker read.
    pub fn load(&mut self, facts: &[(usize, Vec<Val>)]) {
        let prog = Arc::clone(&self.prog);
        for (rel, rows) in facts {
            let w = prog.rels[*rel].arity;
            if w == 0 {
                self.cx.emit(&prog, *rel, &[], 0);
                continue;
            }
            for row in rows.chunks(w) {
                self.cx.emit(&prog, *rel, row, 0);
            }
        }
    }

    /// Put every row bound for round `r` or earlier into its arrangement.
    pub fn seal_upto(&mut self, r: u64) {
        while let Some((&t, _)) = self.cx.inserts.first_key_value() {
            if t > r {
                break;
            }
            let recs = self.cx.inserts.remove(&t).unwrap();
            let mut mine = self.shards[self.cx.me].write().unwrap();
            let mut i = 0;
            while i < recs.len() {
                let a = (recs[i] & !KIND) as usize;
                let w = mine[a].w;
                mine[a].pending.extend_from_slice(&recs[i + 1..i + 1 + w]);
                i += 1 + w;
            }
            let t0 = std::time::Instant::now();
            for a in mine.iter_mut() {
                a.seal(t);
            }
            self.cx.stats.seal_ns += t0.elapsed().as_nanos() as u64;
        }
    }

    /// Round `r` starts: every new fact of it runs the plans it starts.
    pub fn fire(&mut self, r: u64) {
        self.cx.stats.rounds += 1;
        let Some(news) = self.cx.news.remove(&r) else { return };
        let prog = Arc::clone(&self.prog);
        read_all!(self.shards, g, sh);
        let s = stratum_of(r) as u32;
        let mut slots = vec![0u64; 64];
        let mut row = Vec::new();
        for (rel, i) in news {
            let rel = rel as usize;
            if prog.rels[rel].deltas.is_empty() {
                continue;
            }
            row.clear();
            row.extend_from_slice(self.cx.sets[rel].row(i as usize));
            for &p in &prog.rels[rel].deltas {
                let plan = &prog.plans[p];
                if prog.rules[plan.rule].stratum != s {
                    continue;
                }
                let (_, src) = plan.src.as_ref().unwrap();
                if bind(src, &row, &mut slots) {
                    exec(&prog, &sh, &mut self.cx, p, 0, &mut slots, r);
                }
            }
        }
    }

    /// Layer `s` starts: its rules run over every fact there is.
    pub fn start(&mut self, s: u64) {
        let t = time(s, 0, 0);
        self.seal_upto(t);
        let prog = Arc::clone(&self.prog);
        read_all!(self.shards, g, sh);
        let mut slots = vec![0u64; 64];
        let mut row = Vec::new();
        for &p in &prog.naive[s as usize] {
            let plan = &prog.plans[p];
            match &plan.src {
                None => {
                    if self.cx.me == 0 {
                        exec(&prog, &sh, &mut self.cx, p, 0, &mut slots, t);
                    }
                }
                Some((rel, src)) => {
                    let n = self.cx.sets[*rel].n;
                    for i in 0..n {
                        row.clear();
                        row.extend_from_slice(self.cx.sets[*rel].row(i));
                        if bind(src, &row, &mut slots) {
                            exec(&prog, &sh, &mut self.cx, p, 0, &mut slots, t);
                        }
                    }
                }
            }
        }
    }

    /// Messages that arrived for time `t`, whose round has started here.
    pub fn take(&mut self, t: u64, data: &[u64]) {
        let prog = Arc::clone(&self.prog);
        let cur = round_of(t);
        read_all!(self.shards, g, sh);
        let mut slots = vec![0u64; 64];
        let mut i = 0;
        while i < data.len() {
            let h = data[i];
            match h & KIND {
                DER => {
                    let rel = (h & !KIND) as usize;
                    let w = prog.rels[rel].arity;
                    self.cx.derive(&prog, rel, &data[i + 1..i + 1 + w], cur);
                    i += 1 + w;
                }
                PRB => {
                    let p = ((h & !KIND) >> 16) as usize;
                    let k = (h & 0xffff) as usize;
                    let nv = prog.rules[prog.plans[p].rule].nvars;
                    slots[..nv].copy_from_slice(&data[i + 1..i + 1 + nv]);
                    exec(&prog, &sh, &mut self.cx, p, k, &mut slots[..nv], cur);
                    i += 1 + nv;
                }
                _ => panic!("a record of no kind"),
            }
        }
    }

    /// Insert records that arrived for round `r`.
    pub fn take_inserts(&mut self, r: u64, data: &[u64]) {
        self.cx.inserts.entry(r).or_default().extend_from_slice(data);
    }

    pub fn is_inserts(data: &[u64]) -> bool {
        data.first().is_some_and(|h| h & KIND == INS)
    }
}
