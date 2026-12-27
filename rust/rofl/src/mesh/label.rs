//! LABELED UNKNOWNS (docs/aggregates.md, "Labeled unknowns, as built"): what a fault leaves unknown in a head is
//! named, `$unk($lbl(Head, Pos, Firing), Ex, Sure)`, and a group whose unknown members rest on such names alone is
//! decided by what each value the names could be gives it (a REGION: every label a constant the terms mention, or
//! a class of the rest), its value a table over them (`$by`) where the regions disagree.

use crate::mesh::eval::unk;
use crate::mesh::val::{self, Val};
use crate::walk::any;
use std::sync::atomic::{AtomicBool, Ordering};

/// Whether any label was born: until then nothing is one, and no value is looked up.
pub static ON: AtomicBool = AtomicBool::new(false);

pub const LABEL_REGIONS: i64 = 64;

fn atoms() -> &'static [Val; 6] {
    static A: std::sync::OnceLock<[Val; 6]> = std::sync::OnceLock::new();
    A.get_or_init(|| {
        let d = val::dict();
        [d.atom("$unk"), d.atom("$by"), d.atom("$lbl"), d.atom("$cons"), d.atom("$nil"), d.atom("c")]
    })
}

fn func(v: Val) -> Option<(Val, Vec<Val>)> {
    if !val::is_func(v) {
        return None;
    }
    match val::dict().get(v)? {
        val::Entry::Func(n, a) => Some((n, a)),
        _ => None,
    }
}

pub fn list(xs: &[Val]) -> Val {
    let [_, _, _, cons, nil, _] = *atoms();
    let d = val::dict();
    xs.iter().rev().fold(nil, |l, x| d.func(cons, &[*x, l]))
}

pub fn unlist(mut v: Val) -> Vec<Val> {
    let mut out = Vec::new();
    while let Some((n, a)) = func(v) {
        if n != atoms()[3] || a.len() != 2 {
            break;
        }
        out.push(a[0]);
        v = a[1];
    }
    out
}

/// A labeled value: an occurrence of a label, or a value that depends on one.
pub fn is_label(v: Val) -> bool {
    ON.load(Ordering::Relaxed) && val::is_func(v) && val::maybe_label(v) && val::dict().name_of(v).is_some_and(|n| n == atoms()[0] || n == atoms()[1])
}

/// Rows of unknowns read back from a kept world: labels are told apart from here on where one of them holds one.
pub fn read_back(rows: &[Val]) {
    fn labeled(v: Val) -> bool {
        any(v, |v, todo| func(v).is_some_and(|(n, a)| {
            todo.extend(a);
            n == atoms()[0] || n == atoms()[1]
        }))
    }
    if rows.iter().any(|&v| labeled(v)) {
        ON.store(true, Ordering::Relaxed);
    }
}

/// A value not known: the anonymous unknown or a labeled one.
pub fn wild(v: Val) -> bool {
    v == unk() || is_label(v)
}

/// A term that holds a value not known anywhere in it.
pub fn holds(v: Val) -> bool {
    wild(v) || ON.load(Ordering::Relaxed) && any(v, |v, todo| {
        todo.extend(val::dict().args_of(v));
        wild(v)
    })
}

pub fn unk_parts(v: Val) -> Option<(Val, Vec<Val>, bool)> {
    if !ON.load(Ordering::Relaxed) {
        return None;
    }
    let (n, a) = func(v)?;
    (n == atoms()[0] && a.len() == 3).then(|| (a[0], unlist(a[1]), val::as_int(a[2]) == Some(1)))
}

pub fn by_parts(v: Val) -> Option<(Val, Val, Vec<(Val, Val)>, bool)> {
    if !ON.load(Ordering::Relaxed) {
        return None;
    }
    let (n, a) = func(v)?;
    if n != atoms()[1] || a.len() != 4 {
        return None;
    }
    let cases = unlist(a[2]).into_iter().filter_map(|c| func(c).filter(|(_, x)| x.len() == 2).map(|(_, x)| (x[0], x[1]))).collect();
    Some((a[0], a[1], cases, val::as_int(a[3]) == Some(1)))
}

fn text(v: Val) -> String {
    let mut s = String::new();
    val::dict().show(v, &mut s);
    s
}

pub fn mk_unk(label: Val, ex: &[Val], sure: bool) -> Val {
    let mut ex = ex.to_vec();
    ex.sort_by_key(|x| text(*x));
    ex.dedup();
    val::dict().func(atoms()[0], &[label, list(&ex), val::int(sure as i64)])
}

pub fn mk_by(label: Val, dflt: Val, cases: &[(Val, Val)], sure: bool) -> Val {
    let d = val::dict();
    let cs: Vec<Val> = cases.iter().map(|(k, v)| d.func(atoms()[5], &[*k, *v])).collect();
    d.func(atoms()[1], &[label, dflt, list(&cs), val::int(sure as i64)])
}

/// The label born of a fault, for the head position `pos` of `head` (the relation's name and its arguments, the
/// unknown value where not known), the rule and, for a tuple that exists, what its variables were.
pub fn born(name: &str, args: &[Val], pos: usize, rid: Val, binds: Option<Vec<(String, Val)>>, sure: bool) -> Val {
    ON.store(true, Ordering::Relaxed);
    let d = val::dict();
    let head = d.func(d.atom(name), args);
    let mut firing = vec![rid];
    if let Some(mut bs) = binds {
        bs.sort_by(|a, b| a.0.cmp(&b.0));
        firing.extend(bs.into_iter().map(|(n, v)| d.func(d.atom("$b"), &[d.atom(&n), v])));
    }
    let l = d.func(atoms()[2], &[head, val::int(pos as i64), list(&firing)]);
    mk_unk(l, &[], sure)
}

/// The labels a fault bore in the tuple `row` of `name`, naming what the rest of the body bound of the tuple since: two
/// tuples left unknown apart are two unknown values, in whatever order the body was asked.
pub fn named(name: &str, row: &mut [Val]) {
    let d = val::dict();
    let was = row.to_vec();
    for v in row.iter_mut() {
        let Some((l, ex, sure)) = unk_parts(*v) else { continue };
        let Some(val::Entry::Func(lbl, a)) = d.get(l) else { continue };
        let Some(val::Entry::Func(n, args)) = a.first().and_then(|h| d.get(*h)) else { continue };
        if args.len() != was.len() || d.text(n).as_deref() != Some(name) {
            continue;
        }
        let u = crate::mesh::eval::unk();
        let known: Vec<Val> = args.iter().zip(&was).map(|(x, w)| if *x == u && !crate::mesh::wn::unknown_in(*w) { *w } else { *x }).collect();
        if known[..] != args[..] {
            *v = mk_unk(d.func(lbl, &[d.func(n, &known), a[1], a[2]]), &ex, sure);
        }
    }
}

/// What a value is where the tuple that holds it may not exist after all.
pub fn desure(v: Val) -> Val {
    if let Some((l, ex, true)) = unk_parts(v) {
        return mk_unk(l, &ex, false);
    }
    if let Some((l, dv, cs, true)) = by_parts(v) {
        return mk_by(l, dv, &cs, false);
    }
    v
}

/// Whether the wild value `v` could be the known value `k`.
pub fn admits(v: Val, k: Val) -> bool {
    if let Some((_, ex, _)) = unk_parts(v) {
        return !ex.contains(&k);
    }
    if let Some(vs) = by_values(v) {
        return vs.iter().any(|x| *x == k || wild(*x));
    }
    true
}

/// Whether `row`, a key's value at each place, could be `key`: equal, or not known and not known not to be it.
pub fn fits(row: &[Val], key: &[Val]) -> bool {
    row.iter().zip(key).all(|(r, k)| r == k || wild(*r) && admits(*r, *k) || *k == unk())
}

fn by_values(v: Val) -> Option<Vec<Val>> {
    let (_, d, cases, _) = by_parts(v)?;
    let mut out = Vec::new();
    for x in cases.into_iter().map(|c| c.1).chain([d]) {
        for y in by_values(x).unwrap_or_else(|| vec![x]) {
            if !out.contains(&y) {
                out.push(y);
            }
        }
    }
    Some(out)
}

/// Whether the tuple an unknown row is exists in every completion: it holds a labeled value, and every one is sure.
pub fn sure_row(row: &[Val]) -> bool {
    let mut any = false;
    for v in row {
        let s = match (unk_parts(*v), by_parts(*v)) {
            (Some((_, _, s)), _) => s,
            (_, Some((_, _, _, s))) => s,
            _ => continue,
        };
        if !s {
            return false;
        }
        any = true;
    }
    any
}

/// One label's value in a region: a constant, or the class of the rest.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rv {
    C(Val),
    Class(usize),
}

/// A member a hole left unknown, as the regions read it: its group (known, or the labeled occurrence there), its
/// projection, and every labeled unknown its tuple holds.
pub struct Poss {
    pub pat: Vec<Option<Val>>,
    pub lab: Vec<Option<Val>>,
    pub sproj: Vec<Val>,
    pub unks: Vec<Val>,
}

/// The labeled unknowns a row holds, wherever they are (not inside a table).
pub fn unks_in(row: &[Val]) -> Vec<Val> {
    fn go(v: Val, out: &mut Vec<Val>) {
        any(v, |v, todo| {
            if unk_parts(v).is_some() {
                if !out.contains(&v) {
                    out.push(v);
                }
            } else if by_parts(v).is_none() {
                todo.extend(val::dict().args_of(v).into_iter().rev());
            }
            false
        });
    }
    let mut out = Vec::new();
    if ON.load(Ordering::Relaxed) {
        row.iter().for_each(|v| go(*v, &mut out));
    }
    out
}

impl Poss {
    /// A member: its group, its projection, and the labeled unknowns its tuple holds or was read from (`more`).
    pub fn of(key: &[Val], proj: &[Val], row: &[Val], more: &[Val]) -> Poss {
        let pat = key.iter().map(|v| (!wild(*v)).then_some(*v)).collect();
        let lab = key.iter().map(|v| unk_parts(*v).map(|_| *v)).collect();
        let mut unks = unks_in(row);
        for u in more {
            if !unks.contains(u) {
                unks.push(*u);
            }
        }
        Poss { pat, lab, sproj: proj.to_vec(), unks }
    }

    /// Whether the regions can tell it: its group and projection are known or labeled.
    pub fn ok(&self) -> bool {
        self.pat.iter().zip(&self.lab).all(|(t, l)| t.is_some() || l.is_some()) && self.sproj.iter().all(|t| !holds(*t) || unk_parts(*t).is_some() || by_parts(*t).is_some())
    }
}

pub enum Regions {
    No,
    /// the value every region gives, and the labels it does not depend on
    Decided(Val, Vec<Val>),
    Cond(Val),
    Capped(i64),
}

fn names_in(t: Val, labels: &mut Vec<Val>, consts: &mut Vec<Val>) {
    if let Some((l, ex, _)) = unk_parts(t) {
        labels.push(l);
        consts.extend(ex);
    } else if let Some((l, d, cases, _)) = by_parts(t) {
        labels.push(l);
        for (k, v) in cases {
            if func(k).is_some_and(|(n, _)| n == atoms()[2]) {
                labels.push(k);
            } else {
                consts.push(k);
            }
            names_in(v, labels, consts);
        }
        names_in(d, labels, consts);
    }
}

fn proj_consts(p: &Poss, members: &[&[Val]], consts: &mut Vec<Val>) {
    for m in members {
        if m.len() != p.sproj.len() {
            continue;
        }
        let mut at = Vec::new();
        let fits = p.sproj.iter().zip(m.iter()).all(|(t, x)| {
            if holds(*x) {
                return true;
            }
            match (unk_parts(*t), by_parts(*t)) {
                (Some((_, ex, _)), _) => {
                    at.push(*x);
                    !ex.contains(x)
                }
                (_, Some(_)) => true,
                _ => t == x,
            }
        });
        if fits {
            consts.extend(at);
        }
    }
}

fn count_regions(nl: usize, nc: usize) -> i64 {
    let mut g = vec![1i64; nl + 2];
    for _ in 0..nl {
        let next: Vec<i64> = (0..=nl).map(|k| ((nc + k) as i64).saturating_mul(g[k]).saturating_add(g[k + 1])).collect();
        g = next.into_iter().chain([1]).collect();
    }
    g[0]
}

fn region_list(nl: usize, consts: &[Val]) -> Vec<Vec<Rv>> {
    fn go(nl: usize, consts: &[Val], classes: usize, cur: &mut Vec<Rv>, out: &mut Vec<Vec<Rv>>) {
        if cur.len() == nl {
            out.push(cur.clone());
            return;
        }
        for c in consts {
            cur.push(Rv::C(*c));
            go(nl, consts, classes, cur, out);
            cur.pop();
        }
        for k in 0..=classes {
            cur.push(Rv::Class(k));
            go(nl, consts, classes.max(k + 1), cur, out);
            cur.pop();
        }
    }
    let mut out = Vec::new();
    go(nl, consts, 0, &mut Vec::new(), &mut out);
    out
}

fn case_matches(k: Val, labels: &[Val], rg: &[Rv], at: usize) -> bool {
    if func(k).is_some_and(|(n, _)| n == atoms()[2]) {
        return labels.iter().position(|x| *x == k).is_some_and(|j| rg[j] == rg[at]);
    }
    rg[at] == Rv::C(k)
}

fn inst(t: Val, labels: &[Val], rg: &[Rv]) -> Option<Val> {
    if let Some((l, ex, _)) = unk_parts(t) {
        let at = labels.iter().position(|x| *x == l)?;
        return match rg[at] {
            Rv::C(c) if ex.contains(&c) => None,
            Rv::C(c) => Some(c),
            Rv::Class(k) => {
                let d = val::dict();
                Some(d.func(d.atom("$other"), &[val::int(k as i64)]))
            }
        };
    }
    if let Some((l, d, cases, _)) = by_parts(t) {
        let at = labels.iter().position(|x| *x == l)?;
        let hit = cases.iter().find(|(k, _)| case_matches(*k, labels, rg, at));
        return inst(hit.map_or(d, |(_, v)| *v), labels, rg);
    }
    Some(t)
}

/// The value of a group over its members' values.
pub fn fold_values(op: &str, param: Option<i64>, xs: &[Val]) -> Option<Val> {
    let ints = || xs.iter().map(|t| val::as_int(*t).map(|n| n as i128)).collect::<Option<Vec<i128>>>();
    let int = |n: i128| (-(1i128 << 60)..(1i128 << 60)).contains(&n).then(|| val::int(n as i64));
    let d = val::dict();
    match op {
        "count" => int(xs.len() as i128),
        "sum" => int(ints()?.iter().sum()),
        "min" => int(*ints()?.iter().min()?),
        "max" => int(*ints()?.iter().max()?),
        "or" | "and" => {
            let (t, f) = (d.atom("true"), d.atom("false"));
            let bs = xs.iter().map(|x| if *x == t { Some(true) } else if *x == f { Some(false) } else { None }).collect::<Option<Vec<bool>>>()?;
            let b = if op == "or" { bs.iter().any(|b| *b) } else { bs.iter().all(|b| *b) };
            Some(if b { t } else { f })
        }
        "median" | "quantile" | "rank" => {
            let mut ns: Vec<i64> = xs.iter().map(|x| val::as_int(*x)).collect::<Option<Vec<i64>>>()?;
            ns.sort_unstable();
            let n = ns.len() as i64;
            if n == 0 {
                return None;
            }
            let nth = |r: i64| ns[(r.clamp(1, n) - 1) as usize];
            match op {
                "median" => Some(val::int(nth((n + 1) / 2))),
                "quantile" => {
                    let p = param?;
                    (0..=100).contains(&p).then(|| val::int(nth(((p * n + 99) / 100).max(1))))
                }
                _ => {
                    ns.dedup();
                    ns.binary_search(&param?).ok().map(|i| val::int(i as i64 + 1))
                }
            }
        }
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn region_value(op: &str, param: Option<i64>, labels: &[Val], rg: &[Rv], gkey: &[Val], projs: &[&[Val]], vals: &[Val], mine: &[&Poss]) -> Option<Val> {
    let count = op == "count";
    let mut seen: Vec<Vec<Val>> = Vec::new();
    let mut xs: Vec<Val> = Vec::new();
    for (m, p) in projs.iter().enumerate() {
        seen.push(p.to_vec());
        xs.push(if count { val::int(1) } else { vals[m] });
    }
    'p: for p in mine {
        for (i, g) in gkey.iter().enumerate() {
            match (p.pat[i], p.lab[i]) {
                (Some(t), _) if t != *g => continue 'p,
                (Some(_), _) => {}
                (None, Some(occ)) => {
                    if inst(occ, labels, rg) != Some(*g) {
                        continue 'p;
                    }
                }
                (None, None) => return None,
            }
        }
        for u in &p.unks {
            if inst(*u, labels, rg).is_none() {
                continue 'p;
            }
        }
        let mut pr = Vec::with_capacity(p.sproj.len());
        for t in &p.sproj {
            match inst(*t, labels, rg) {
                Some(x) => pr.push(x),
                None => continue 'p,
            }
        }
        if seen.contains(&pr) {
            continue;
        }
        xs.push(if count { val::int(1) } else { *pr.first()? });
        seen.push(pr);
    }
    if seen.is_empty() {
        return None;
    }
    fold_values(op, param, &xs)
}

/// THE GROUP `gkey` BY REGIONS, of an aggregate whose unknown members `mine` all exist in every completion and rest
/// on labels alone, over its known members' projections `projs` and values `vals`.
pub fn region_decide(op: &str, param: Option<i64>, gkey: &[Val], projs: &[&[Val]], vals: &[Val], mine: &[&Poss]) -> Regions {
    if !matches!(op, "count" | "sum" | "min" | "max" | "or" | "and" | "median" | "quantile" | "rank") || mine.is_empty() || !mine.iter().all(|p| p.ok()) {
        return Regions::No;
    }
    let mut labels: Vec<Val> = Vec::new();
    let mut consts: Vec<Val> = gkey.to_vec();
    let others: Vec<&[Val]> = mine.iter().map(|p| p.sproj.as_slice()).collect();
    for p in mine {
        for t in p.lab.iter().flatten().copied().chain(p.sproj.iter().copied()) {
            names_in(t, &mut labels, &mut consts);
        }
        proj_consts(p, projs, &mut consts);
        proj_consts(p, &others, &mut consts);
    }
    if labels.is_empty() {
        return Regions::No;
    }
    for p in mine {
        for t in &p.unks {
            names_in(*t, &mut labels, &mut consts);
        }
    }
    labels.sort_by_key(|x| text(*x));
    labels.dedup();
    consts.sort_by_key(|x| text(*x));
    consts.dedup();
    let n = count_regions(labels.len(), consts.len());
    if n > LABEL_REGIONS {
        return Regions::Capped(n);
    }
    let regs = region_list(labels.len(), &consts);
    let mut vs = Vec::with_capacity(regs.len());
    for rg in &regs {
        let Some(v) = region_value(op, param, &labels, rg, gkey, projs, vals, mine) else { return Regions::No };
        vs.push(v);
    }
    if vs.iter().all(|v| *v == vs[0]) {
        return Regions::Decided(vs[0], labels);
    }
    let idx: Vec<usize> = (0..regs.len()).collect();
    Regions::Cond(by_node(&labels, &regs, &vs, &consts, 0, &idx))
}

fn by_node(labels: &[Val], regs: &[Vec<Rv>], vs: &[Val], consts: &[Val], i: usize, idx: &[usize]) -> Val {
    if i == labels.len() {
        return vs[idx[0]];
    }
    let mut cases: Vec<(Val, Val)> = Vec::new();
    for c in consts {
        let sub: Vec<usize> = idx.iter().copied().filter(|r| regs[*r][i] == Rv::C(*c)).collect();
        if !sub.is_empty() {
            cases.push((*c, by_node(labels, regs, vs, consts, i + 1, &sub)));
        }
    }
    let mut classes: Vec<(usize, usize)> = Vec::new();
    for (j, rv) in regs[idx[0]][..i].iter().enumerate() {
        if let Rv::Class(k) = rv {
            if !classes.iter().any(|(c, _)| c == k) {
                classes.push((*k, j));
            }
        }
    }
    for (k, j) in &classes {
        let sub: Vec<usize> = idx.iter().copied().filter(|r| regs[*r][i] == Rv::Class(*k)).collect();
        cases.push((labels[*j], by_node(labels, regs, vs, consts, i + 1, &sub)));
    }
    let fresh = Rv::Class(classes.len());
    let sub: Vec<usize> = idx.iter().copied().filter(|r| regs[*r][i] == fresh).collect();
    let dflt = by_node(labels, regs, vs, consts, i + 1, &sub);
    cases.retain(|(_, v)| *v != dflt);
    if cases.is_empty() {
        return dflt;
    }
    mk_by(labels[i], dflt, &cases, true)
}

/// The value of the group an unknown makes, its group open at one labeled place `at` with label `label`: the members
/// of this label's own, and those of each other label that is this one's value too, a table over those labels.
pub fn new_group_value(op: &str, label: Val, at: usize, ps: &[(&Poss, bool)]) -> Option<Val> {
    if !matches!(op, "count" | "sum" | "min" | "max" | "or" | "and") {
        return None;
    }
    let mut own: Vec<Vec<Val>> = Vec::new();
    let mut others: Vec<(Val, Vec<Vec<Val>>)> = Vec::new();
    for (p, sure) in ps {
        let occ = p.lab[at]?;
        let (l, _, _) = unk_parts(occ)?;
        if !sure || p.pat.iter().filter(|t| t.is_none()).count() != 1 {
            return None;
        }
        if p.unks.iter().any(|u| *u != occ && unk_parts(*u).is_some_and(|(_, ex, _)| !ex.is_empty())) {
            return None;
        }
        if p.sproj.iter().any(|t| holds(*t)) {
            return None;
        }
        let pr = p.sproj.clone();
        let into = if l == label {
            &mut own
        } else {
            match others.iter().position(|(o, _)| *o == l) {
                Some(k) => &mut others[k].1,
                None => {
                    others.push((l, Vec::new()));
                    &mut others.last_mut().unwrap().1
                }
            }
        };
        if !into.contains(&pr) {
            into.push(pr);
        }
        if others.len() > 6 {
            return None;
        }
    }
    if own.is_empty() {
        return None;
    }
    others.sort_by_key(|x| text(x.0));
    new_group_node(op, label, &others, 0, own)
}

fn new_group_node(op: &str, own: Val, others: &[(Val, Vec<Vec<Val>>)], j: usize, acc: Vec<Vec<Val>>) -> Option<Val> {
    if j == others.len() {
        let xs: Option<Vec<Val>> = acc.iter().map(|p| if op == "count" { Some(val::int(1)) } else { p.first().copied() }).collect();
        return fold_values(op, None, &xs?);
    }
    let without = new_group_node(op, own, others, j + 1, acc.clone())?;
    let mut with = acc;
    for p in &others[j].1 {
        if !with.contains(p) {
            with.push(p.clone());
        }
    }
    let with = new_group_node(op, own, others, j + 1, with)?;
    if with == without {
        return Some(without);
    }
    Some(mk_by(others[j].0, without, &[(own, with)], true))
}
