//! The profile of an evaluation as facts of the book `profile` (docs/cli.md, *The profile of an evaluation*), in
//! this engine's own counts: what each rule and premise cost here, and the census of what the world holds.
use crate::mesh::eval::Prof;
use crate::mesh::plan::{Program, Step, B, T};
use crate::mesh::val::{self, Val};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use crate::mesh::HashSet;
use std::fmt::Write;

/// The profile's relations: a rule that reads one of them asks for the profile.
pub const RELS: [&str; 27] = [
    "bytes", "peak_bytes", "peak_rule", "fires", "conc", "fresh", "fresh_whole", "again", "delta_fires", "activation", "written_order", "order", "width",
    "width_at", "read", "yield", "widest", "rows", "base", "distinct", "selects", "picks", "program", "kernel_premise", "kernel_head", "spent", "hot",
];

pub fn asked(name: &str) -> bool {
    name.strip_suffix("[profile]").is_some_and(|r| RELS.contains(&r))
}

#[derive(Default)]
struct Rule {
    fires: BTreeSet<u64>,
    delta: BTreeSet<u64>,
    conc: u64,
    fresh: u64,
    again: u64,
    body: usize,
    /// per written premise: partial rows that reached it, rows read, rows that left it, the widest read
    prem: BTreeMap<usize, [u64; 4]>,
    /// per written premise the keys it read most rows at: (column, value) pairs bound, asks, rows
    hot: BTreeMap<usize, HashMap<Vec<(usize, Val)>, (u64, u64)>>,
    orders: BTreeSet<(usize, Vec<usize>)>,
}

fn show(v: Val) -> String {
    let mut s = String::new();
    val::dict().show(v, &mut s);
    s
}

fn split(name: &str) -> Option<(&str, &str)> {
    let (r, b) = name.split_once('[')?;
    let b = b.strip_suffix(']')?;
    (!r.starts_with(['$', '?']) && !r.contains('@') && !b.starts_with('$') && b != "profile").then_some((r, b))
}

/// The profile as ROFL facts, the census of the rows where they are given. `walked`: the rules a tree's closure answers by its walk, which no plan fires.
pub fn text(prog: &Program, profs: &[&Prof], results: Option<&[super::store::Gathered]>, base: &BTreeMap<String, usize>, walked: &[String]) -> String {
    let mut rules: BTreeMap<String, Rule> = BTreeMap::new();
    for (i, r) in prog.rules.iter().enumerate() {
        let e = rules.entry(show(r.rid)).or_default();
        e.body = e.body.max(r.body.len());
        for pf in profs {
            e.fresh += pf.fresh[i];
            e.again += pf.again[i];
            for &(ri, round, whole) in &pf.fired {
                if ri == i {
                    e.fires.insert(round);
                    if !whole {
                        e.delta.insert(round);
                    }
                }
            }
        }
    }
    for id in walked {
        rules.entry(id.clone()).or_default();
    }
    let naive: HashSet<usize> = prog.naive.iter().flatten().copied().collect();
    for (p, plan) in prog.plans.iter().enumerate() {
        let e = rules.get_mut(&show(prog.rules[plan.rule].rid)).unwrap();
        let sum = |f: &dyn Fn(&Prof) -> u64| profs.iter().map(|pf| f(pf)).sum::<u64>();
        let reached = |k: usize| if k < plan.steps.len() { sum(&|pf| pf.steps[p][k][0]) } else { sum(&|pf| pf.conc[p]) };
        e.conc += sum(&|pf| pf.conc[p]);
        let mut order = Vec::new();
        if plan.src.is_some() {
            let n = reached(0);
            let c = e.prem.entry(plan.src_at + 1).or_default();
            c[0] += n;
            c[1] += n;
            c[2] += n;
            c[3] = c[3].max(n.min(1));
            order.push(plan.src_at + 1);
        }
        for (k, st) in plan.steps.iter().enumerate() {
            let at = match st {
                Step::Look { at, .. } | Step::Agg { at, .. } | Step::Test { at, .. } | Step::Tree { at, .. } | Step::Let { at, .. } => *at,
            };
            order.push(at + 1);
            if matches!(st, Step::Test { .. } | Step::Let { .. }) {
                continue;
            }
            if let Step::Look { arr, .. } = st {
                let cols = &prog.arrs[*arr].key;
                let hot = e.hot.entry(at + 1).or_default();
                for pf in profs {
                    for ((n, vs), (asks, rows)) in pf.hot.get(p).and_then(|x| x.get(k)).into_iter().flat_map(|h| &h.0) {
                        let key: Vec<(usize, Val)> = cols.iter().copied().zip(vs[..*n as usize].iter().copied()).collect();
                        let c = hot.entry(key).or_default();
                        c.0 += asks;
                        c.1 += rows;
                    }
                }
            }
            let c = e.prem.entry(at + 1).or_default();
            c[0] += reached(k);
            c[1] += sum(&|pf| pf.steps[p][k][1]);
            c[2] += reached(k + 1);
            c[3] = c[3].max(profs.iter().map(|pf| pf.steps[p][k][2]).max().unwrap_or(0));
        }
        if order.len() > 1 {
            let at = if naive.contains(&p) { 0 } else { plan.src_at + 1 };
            e.orders.insert((at, order));
        }
    }
    let mut out = String::new();
    // the place of each rule's first firing over the whole store, layer by layer
    let mut act: BTreeMap<String, usize> = BTreeMap::new();
    for ps in &prog.naive {
        for &p in ps {
            let r = prog.plans[p].rule;
            let id = show(prog.rules[r].rid);
            if !act.contains_key(&id) && profs.iter().any(|pf| pf.fired.iter().any(|f| f.0 == r && f.2)) {
                let n = act.len() + 1;
                act.insert(id, n);
            }
        }
    }
    let walked: HashSet<&String> = walked.iter().collect();
    for (id, r) in &rules {
        let _ = writeln!(
            out,
            "fires[profile]({id}, {}). conc[profile]({id}, {}). fresh[profile]({id}, {}). delta_fires[profile]({id}, {}). again[profile]({id}, {}).",
            r.fires.len(),
            r.conc,
            r.fresh,
            r.delta.len(),
            r.again
        );
        // what a rule spent is its work, the conclusions it drew: a time would make the answer the machine's
        if r.conc > 0 {
            let _ = writeln!(out, "spent[profile]({id}, {}).", r.conc);
        }
        if let Some(i) = act.get(id) {
            let _ = writeln!(out, "activation[profile]({id}, {i}).");
        }
        // what this engine does not order: a closure it walks, a rule with one premise
        if walked.contains(id) {
            let _ = writeln!(out, "written_order[profile]({id}, closure).");
        } else if r.body < 2 {
            let _ = writeln!(out, "written_order[profile]({id}, one_premise).");
        }
        for (k, c) in &r.prem {
            let _ = writeln!(out, "width[profile]({id}, {k}, {}). read[profile]({id}, {k}, {}). yield[profile]({id}, {k}, {}).", c[0], c[1], c[2]);
            if c[3] > 0 {
                let _ = writeln!(out, "widest[profile]({id}, {k}, {}).", c[3]);
            }
        }
        // the key each premise read most rows at, a join's N x M: asked N times, M rows a time
        for (k, hot) in &r.hot {
            let said = |key: &[(usize, Val)]| key.iter().map(|(c, v)| format!("{c}={}", show(*v))).collect::<Vec<_>>().join("; ");
            let most = hot.values().map(|c| c.1).max().unwrap_or(0);
            if let Some((key, asks, rows)) = hot.iter().filter(|x| x.1 .1 == most).map(|(key, c)| (said(key), c.0, c.1)).min() {
                let lit = show(val::dict().str(&key));
                let _ = writeln!(out, "hot[profile]({id}, {k}, {asks}, {rows}, {lit}).");
            }
        }
        for (at, ks) in &r.orders {
            let list = ks.iter().rev().fold("$nil".to_string(), |t, k| format!("$cons({k}, {t})"));
            let _ = writeln!(out, "order[profile]({id}, {at}, {list}, greedy).");
        }
    }
    let Some(results) = results else { return out };
    // the census: what each relation of a user's book holds, and what the constants a rule writes pick
    let rows = |rel: usize| -> Vec<&[u64]> {
        let a = prog.rels[rel].arity;
        if a == 0 { Vec::new() } else { results[rel].2.chunks(a).collect() }
    };
    // the kernel's own vocabulary is no relation of a user's
    let d = val::dict();
    let reserved: HashSet<String> = prog
        .rels
        .iter()
        .position(|r| r.name == "reserved[main]")
        .map(|i| rows(i).iter().filter_map(|r| d.text(r[0])).collect())
        .unwrap_or_default();
    let split = |name: &str| split(name).filter(|(r, _)| !reserved.contains(*r)).map(|(r, b)| (r.to_string(), b.to_string()));
    let mut read: BTreeSet<usize> = BTreeSet::new();
    let mut selects: BTreeSet<(String, String, usize, String, usize)> = BTreeSet::new();
    let mut picks: BTreeMap<(String, usize), usize> = BTreeMap::new();
    for r in &prog.rules {
        for (i, b) in r.body.iter().enumerate() {
            let (B::Pos(a) | B::Neg(a)) = b else { continue };
            let Some((rn, bn)) = split(&prog.rels[a.rel].name) else { continue };
            read.insert(a.rel);
            let cs: Vec<(usize, Val)> = a.args.iter().enumerate().filter_map(|(j, t)| if let T::Const(c) = t { Some((j, *c)) } else { None }).collect();
            let rs = rows(a.rel);
            for &(j, c) in &cs {
                let n = rs.iter().filter(|row| row[j] == c).count();
                selects.insert((rn.clone(), bn.clone(), j + 1, show(c), n));
            }
            if cs.len() >= 2 {
                let n = rs.iter().filter(|row| cs.iter().all(|&(j, c)| row[j] == c)).count();
                picks.insert((show(r.rid), i + 1), n);
            }
        }
    }
    for (rn, bn, j, c, n) in &selects {
        let _ = writeln!(out, "selects[profile]({rn}, {bn}, {j}, {c}, {n}).");
    }
    for ((id, k), n) in &picks {
        let _ = writeln!(out, "picks[profile]({id}, {k}, {n}).");
    }
    let mut census: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (i, r) in prog.rels.iter().enumerate() {
        if results[i].0 == 0 && !read.contains(&i) {
            continue;
        }
        if let Some((rn, bn)) = split(&r.name) {
            census.insert((rn, bn), i);
        }
    }
    for ((rn, bn), i) in census {
        let n = results[i].0;
        let b = base.get(&prog.rels[i].name).copied().unwrap_or(0);
        let _ = writeln!(out, "rows[profile]({rn}, {bn}, {n}). base[profile]({rn}, {bn}, {b}).");
        let rs = rows(i);
        for pos in 0..prog.rels[i].arity {
            let d: HashSet<u64> = rs.iter().map(|row| row[pos]).collect();
            let _ = writeln!(out, "distinct[profile]({rn}, {bn}, {}, {}).", pos + 1, d.len());
        }
    }
    out
}
