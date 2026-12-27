// `rofl explain FILE... [--ask L] [--json]`: the world evaluated under the run's walls, then the rules it spent itself
// on, each where it is written, what each premise cost, and a rewrite where one premise throws away what another
// made. A world that meets a wall is explained as far as it went: the rules that ran it into the wall come first.

use crate::load;
use rofl::engine::{PremSaid, RuleCost};
use rofl::program::Written;
use rofl::rofl_parse::{self, Clause, Elem};
use rofl::term::{Heap, Sym, Term};
use std::collections::HashMap;

pub fn main(args: Vec<String>) {
    let json = args.iter().any(|a| a == "--json");
    let args: Vec<String> = args.into_iter().filter(|a| a != "--json").collect();
    let (mut s, sources, stopped, profile) = load::evaluate_for_explain(json, &args);
    let mut all = match &profile {
        Some(p) => s.eval.rule_costs_of_profile(p),
        None => s.eval.rule_costs(usize::MAX),
    };
    // on mesh the budget counts the facts a rule derived and the unknowns carried into what it concludes
    let on_mesh = profile.is_some();
    if on_mesh {
        let by = rofl::mesh::CARRIED_BY.lock().unwrap().clone();
        let heads: Vec<(Sym, String)> = all.iter().filter_map(|c| s.eval.rules.iter().find(|r| r.id == c.rule).map(|r| (c.rule, format!("{}[{}]", s.eval.h.name(r.clause.head.rel), s.eval.h.canon(r.clause.head.persp))))).collect();
        for c in all.iter_mut() {
            let Some((_, head)) = heads.iter().find(|h| h.0 == c.rule) else { continue };
            let share = heads.iter().filter(|h| &h.1 == head).count().max(1) as u64;
            c.budget = c.conc + by.get(head).copied().unwrap_or(0) / share;
        }
    }
    let copies = fold_copies(&mut s.eval.h, &mut all);
    let carried: i64 = if on_mesh { rofl::mesh::CARRIED.load(std::sync::atomic::Ordering::Relaxed) as i64 } else { s.eval.carried_steps() };
    if stopped.is_some() {
        // (at a wall, the rules that ran the world into it first: by the steps the budget counted for them)
        all.sort_by(|a, b| b.budget.cmp(&a.budget).then(b.work.cmp(&a.work)));
    } else if carried > 0 {
        // (a carry of what is not known reads no rows the premises count: its steps are the budget's alone)
        all.sort_by_key(|c| std::cmp::Reverse(c.work + c.budget));
    }
    // (a carry of what is not known begins where a rule was holed: a builtin's fault, a promise withdrawn)
    let holes: Vec<(Sym, Sym)> = if on_mesh {
        rofl::mesh::RULE_HOLED.lock().unwrap().iter().map(|(r, why)| (s.eval.h.intern(r), s.eval.h.intern(why))).collect()
    } else {
        s.eval.rule_holes().into_iter().filter(|_| carried > 0).collect()
    };
    // the joins one key made N x M at, over every rule: a key asked N times that read M rows a time
    let mut products: Vec<(&RuleCost, &PremSaid)> = all.iter().flat_map(|c| c.prems.iter().map(move |p| (c, p))).filter(|(_, p)| p.hot.as_ref().is_some_and(|h| h.0 > 1 && h.1 > h.0)).collect();
    products.sort_by_key(|(_, p)| std::cmp::Reverse(p.hot.as_ref().map_or(0, |h| h.1)));
    if !json { products.truncate(10); }
    // the facts concluded again, over every rule: each is derived, sent and looked up to be thrown away
    let mut repeats: Vec<&RuleCost> = all.iter().filter(|c| c.conc > c.new).collect();
    repeats.sort_by_key(|c| std::cmp::Reverse(c.conc - c.new));
    let again: u64 = repeats.iter().map(|c| c.conc - c.new).sum();
    let concluded: u64 = all.iter().map(|c| c.conc).sum();
    let named: Vec<Sym> = all.iter().take(if json { usize::MAX } else { 5 }).map(|c| c.rule).chain(holes.iter().take(5).map(|h| h.0)).chain(products.iter().map(|(c, _)| c.rule)).chain(repeats.iter().map(|c| c.rule)).collect();
    let at = rofl::program::written(&mut s.eval, &sources, &named, &copies);
    let total: u64 = all.iter().map(|c| c.work).sum();
    // a rule is worth rewriting where it spends more steps on a new fact than the world does on its average one
    let made: u64 = all.iter().map(|c| c.new).sum();
    let rules: Vec<serde_json::Value> = all.iter().take(5).map(|c| said(&s.eval.h, c, at.get(&c.rule), copies.get(&c.rule).copied().unwrap_or(1), c.work * made.max(1) > total * c.new.max(1))).collect();
    let facts = s.eval.store.len_ids();
    let budget: u64 = all.iter().map(|c| c.budget).sum();
    if json {
        let holed: Vec<serde_json::Value> = holes.iter().map(|(r, why)| serde_json::json!({ "id": s.eval.h.name(*r), "where": at.get(r).map(|w| format!("{}:{}", w.file, w.line)), "hole": s.eval.h.name(*why) })).collect();
        // of every rule: its text, steps, new facts, conclusions and place (`--scale` sets a world against another with them);
        // its id and its largest join at one key, asked N times for M rows a time (what an excuse of the lint is measured
        // by); and the premise that was asked and never met, where the rule concluded nothing (0: none)
        let by_rule: Vec<serde_json::Value> = all.iter().filter(|c| c.work > 0).map(|c| {
            let text = s.eval.rules.iter().find(|r| r.id == c.rule).map_or_else(|| s.eval.h.name(c.rule).to_string(), |r| rofl::reflect::canon_clause(&s.eval.h, &r.clause));
            let (asks, rows) = c.prems.iter().filter_map(|p| p.hot.as_ref()).map(|h| (h.0, h.1)).max_by_key(|h| h.1).unwrap_or_default();
            let unmet = c.prems.iter().filter(|p| c.conc == 0 && p.asked > 0 && p.met == 0).map(|p| p.at + 1).min().unwrap_or(0);
            serde_json::json!([text, c.work, c.new, c.conc, at.get(&c.rule).map(|w| format!("{}:{}", w.file, w.line)), s.eval.h.name(c.rule), asks, rows.checked_div(asks).unwrap_or(0), unmet])
        }).collect();
        let layers: Vec<serde_json::Value> = rofl::mesh::series_layers().iter().map(|l| {
            let mut by: Vec<(&String, &usize)> = l.by.iter().collect();
            by.sort_by_key(|x| (std::cmp::Reverse(*x.1), x.0));
            serde_json::json!({ "layer": l.layer, "seconds": l.to - l.from, "rounds": l.rounds, "news": l.news, "growing": l.growing, "most": by.iter().take(5).map(|(n, c)| serde_json::json!([n, c])).collect::<Vec<_>>() })
        }).collect();
        let products: Vec<serde_json::Value> = products.iter().map(|(c, p)| product(&s.eval.h, c, p, at.get(&c.rule))).collect();
        let repeats: Vec<serde_json::Value> = repeats.iter().map(|c| repeat(&s.eval.h, c, at.get(&c.rule))).collect();
        println!("{}", serde_json::json!({ "ok": stopped.is_none(), "facts": facts, "steps": total, "budget": budget, "carried": carried, "holes": holed, "stopped": stopped, "rules": rules, "products": products, "concluded": concluded, "again": again, "repeats": repeats, "layers": layers, "by_rule": by_rule }));
    } else {
        match &stopped {
            Some(w) => {
                let carry = if carried > 0 { format!(", {} of them carrying what a hole left unknown to what reads it", n(carried as u64)) } else { String::new() };
                println!("the world stopped at a wall: {w}\nthe budget counted {} steps over {facts} facts{carry}; they went mostly to these rules:", n(budget));
            }
            None => {
                let carry = if carried > 0 { format!(", and {} steps carrying what a hole left unknown to what reads it", n(carried as u64)) } else { String::new() };
                println!("the world holds {facts} facts; its rules took {total} steps (a partial row asking a premise, or a row read){carry}, most of them these:");
            }
        }
        for (k, r) in rules.iter().enumerate() {
            println!("\n{}. {}", k + 1, r["where"].as_str().unwrap_or(""));
            println!("   {}", r["rule"].as_str().unwrap_or(""));
            println!("   {}", r["said"].as_str().unwrap_or(""));
            for p in r["premises"].as_array().into_iter().flatten() {
                println!("     premise {}: {}", p["at"], p["said"].as_str().unwrap_or(""));
            }
            if let Some(h) = r["hint"].as_str() {
                println!("   {h}");
            }
        }
        if !products.is_empty() {
            println!("\nthe joins one key made N x M at (the key asked N times, M rows read a time), the largest:");
            for (c, p) in &products {
                let x = product(&s.eval.h, c, p, at.get(&c.rule));
                println!("  {}, premise {}\n    {}\n    {}", x["where"].as_str().unwrap_or(""), p.at + 1, x["premise"].as_str().unwrap_or(""), x["said"].as_str().unwrap_or(""));
            }
        }
        if !repeats.is_empty() {
            println!("\nthe facts concluded again, {} of {} conclusions; the rules that did it most:", n(again), n(concluded));
            for c in repeats.iter().take(10) {
                let x = repeat(&s.eval.h, c, at.get(&c.rule));
                println!("  {}\n    {}\n    {}", x["where"].as_str().unwrap_or(""), x["rule"].as_str().unwrap_or(""), x["said"].as_str().unwrap_or(""));
            }
        }
        if !holes.is_empty() {
            println!("\nwhat is unknown began where these rules were holed:");
            for (r, why) in holes.iter().take(5) {
                match at.get(r) {
                    Some(w) => println!("  {}:{} ({why})\n    {}", w.file, w.line, rofl_parse::rule_line(&s.eval.h, &w.clause), why = s.eval.h.name(*why)),
                    None => println!("  rule {} ({})", s.eval.h.name(*r), s.eval.h.name(*why)),
                }
            }
            if holes.len() > 5 {
                println!("  and {} more", holes.len() - 5);
            }
        }
    }
    if !json {
        layers_said(&rofl::mesh::series_layers());
    }
    if stopped.is_some() { std::process::exit(load::WORLD_REFUSED); }
}

/// Where the time went, by layer of rules: the five longest, each with its rounds, its news, the relations that led
/// its rounds, and whether its news were still not falling as it ended (a layer that would not end).
fn layers_said(ls: &[rofl::mesh::SeriesLayer]) {
    let mut by: Vec<&rofl::mesh::SeriesLayer> = ls.iter().collect();
    by.sort_by(|a, b| (b.to - b.from).total_cmp(&(a.to - a.from)));
    if by.is_empty() {
        return;
    }
    println!("\nthe layers that took longest, round by round (worker 0's share of the news):");
    for l in by.iter().take(5) {
        let mut most: Vec<(&String, &usize)> = l.by.iter().collect();
        most.sort_by_key(|x| (std::cmp::Reverse(*x.1), x.0));
        let most: Vec<String> = most.iter().take(5).map(|(r, c)| format!("{r} {}", n(**c as u64))).collect();
        let still = if l.growing { ", its news still not falling as it ended" } else { "" };
        println!("  layer {}: {:.1} s, {} rounds, {} news{still}; most: {}", l.layer, l.to - l.from, l.rounds, n(l.news as u64), most.join(", "));
    }
}

/// The copies the engine made of a rule that reads views (`r…_v5`, one for each way they unfold) summed into the rule
/// as written, its premises those of its costliest copy: a rule unfolded into 36 copies of 19 M steps each is one rule
/// of 700 M, not 36 that each look cheap. Returns how many copies each rule was made of.
fn fold_copies(h: &mut Heap, all: &mut Vec<RuleCost>) -> HashMap<Sym, usize> {
    let mut at: HashMap<Sym, (usize, u64)> = HashMap::new();
    let mut out: Vec<RuleCost> = Vec::new();
    let mut copies: HashMap<Sym, usize> = HashMap::new();
    for c in all.drain(..) {
        let name = h.name(c.rule).to_string();
        let base = name.split_once("_v").map_or(c.rule, |(b, _)| h.intern(b));
        *copies.entry(base).or_default() += 1;
        match at.get_mut(&base) {
            Some((i, top)) => {
                let o = &mut out[*i];
                (o.work, o.new, o.conc, o.fires, o.budget) = (o.work + c.work, o.new + c.new, o.conc + c.conc, o.fires + c.fires, o.budget + c.budget);
                if c.work > *top {
                    *top = c.work;
                    o.prems = c.prems;
                }
            }
            None => {
                at.insert(base, (out.len(), c.work));
                out.push(RuleCost { rule: base, ..c });
            }
        }
    }
    out.sort_by_key(|c| std::cmp::Reverse(c.work));
    *all = out;
    copies
}

fn said(h: &Heap, c: &RuleCost, w: Option<&Written>, copies: usize, dear: bool) -> serde_json::Value {
    // (a rule the engine rewrote keeps its own premises: the written ones are not where it read)
    let as_written = w.filter(|_| copies == 1 && !h.name(c.rule).contains("_v"));
    let text = |p: &PremSaid| as_written.and_then(|w| w.clause.body.get(p.at)).map_or_else(|| p.text.clone(), |e| rofl_parse::src_elem(h, e));
    let prems: Vec<serde_json::Value> = c.prems.iter().map(|p| serde_json::json!({
        "at": p.at + 1, "premise": text(p), "asked": p.asked, "read": p.read, "met": p.met, "widest": p.widest, "bound": p.bound,
        "said": prem_said(&text(p), p),
    })).collect();
    let hint = as_written.filter(|_| dear).and_then(|w| hint(h, &w.clause, &c.prems));
    serde_json::json!({
        "id": h.name(c.rule),
        "where": w.map_or_else(|| format!("rule {} (not written in a file as a plain rule)", h.name(c.rule)), |w| format!("{}:{}", w.file, w.line)),
        "rule": w.map_or_else(String::new, |w| rofl_parse::rule_line(h, &w.clause)),
        "steps": c.work, "new": c.new, "fires": c.fires, "copies": copies,
        "budget": c.budget,
        "said": format!("{} steps for {} new facts{}{}{}", n(c.work), n(c.new), c.work.checked_div(c.new).map_or(String::new(), |k| format!(", {} a fact", n(k))), if c.budget > 0 { format!("; {} steps of the budget", n(c.budget)) } else { String::new() },
            if copies > 1 { format!(", in {copies} copies, one for each way the views it reads unfold (each copy joins the premises they share again); the premises of its costliest copy:") } else { String::new() }),
        "premises": prems,
        "hint": hint,
    })
}

/// A premise's hottest key said by the variables of the premise as written: `T = slot(Emitter, "fire")`.
fn key_said(h: &Heap, p: &PremSaid, w: Option<&Written>) -> String {
    let Some((_, _, key)) = &p.hot else { return String::new() };
    let args = w.and_then(|w| match w.clause.body.get(p.at) { Some(Elem::Pos(l)) => Some(&l.args), _ => None });
    key.iter().filter_map(|(c, v)| match args.and_then(|a| a.get(*c)) {
        Some(t) if t.is_var() => { let mut o = String::new(); rofl_parse::src_term(h, *t, &mut o); Some(format!("{o} = {v}")) }
        Some(_) => None,
        None => Some(format!("column {} = {v}", c + 1)),
    }).collect::<Vec<_>>().join(", ")
}

fn product(h: &Heap, c: &RuleCost, p: &PremSaid, w: Option<&Written>) -> serde_json::Value {
    let (asks, rows, _) = p.hot.clone().unwrap_or_default();
    let premise = w.and_then(|w| w.clause.body.get(p.at)).map_or_else(|| p.text.clone(), |e| rofl_parse::src_elem(h, e));
    let share = (rows * 100).checked_div(p.read).unwrap_or(0);
    serde_json::json!({
        "id": h.name(c.rule),
        "where": w.map_or_else(|| format!("rule {}", h.name(c.rule)), |w| format!("{}:{}", w.file, w.line)),
        "premise": premise, "at": p.at + 1, "key": key_said(h, p, w), "asked": asks, "rows": rows, "premise_read": p.read,
        "said": format!("at {}: asked {} times, {} rows a time, {} rows in all, {share} % of what the premise read", key_said(h, p, w), n(asks), n(rows / asks.max(1)), n(rows)),
    })
}

/// A rule that concluded facts already held: how often, and the variables its body binds and its head drops, by which
/// it finds one fact many ways (none: another rule concludes the same facts).
fn repeat(h: &Heap, c: &RuleCost, w: Option<&Written>) -> serde_json::Value {
    let vars = |ts: Vec<Term>| { let mut o = Vec::new(); ts.into_iter().for_each(|t| h.vars_of(t, &mut o)); o };
    let kept = w.map_or_else(Vec::new, |w| vars(w.clause.head.args.to_vec()));
    let mut dropped: Vec<&str> = Vec::new();
    for v in w.iter().flat_map(|w| &w.clause.body).filter(|e| matches!(e, Elem::Pos(_))).flat_map(|e| vars(e.terms())) {
        let name = if h.name(v).starts_with('_') { "_" } else { h.name(v) };
        if !kept.contains(&v) && !dropped.contains(&name) { dropped.push(name); }
    }
    let why = if dropped.is_empty() { "; its head keeps every variable, so another rule concludes them too".to_string() } else { format!("; its head drops {}", dropped.join(", ")) };
    serde_json::json!({
        "id": h.name(c.rule),
        "where": w.map_or_else(|| format!("rule {}", h.name(c.rule)), |w| format!("{}:{}", w.file, w.line)),
        "rule": w.map_or_else(String::new, |w| rofl_parse::rule_line(h, &w.clause)),
        "concluded": c.conc, "new": c.new, "dropped": dropped,
        "said": format!("concluded {} times, {} of them new{why}", n(c.conc), n(c.new)),
    })
}

fn prem_said(text: &str, p: &PremSaid) -> String {
    let mut t = format!("{text}: asked {} times, read {} rows, {} of them matched", n(p.asked), n(p.read), n(p.met));
    if p.widest > 1 && !p.bound.is_empty() {
        t += &format!("; its widest read {} rows at {}", n(p.widest as u64), p.bound);
    }
    t
}

fn n(x: u64) -> String {
    match x {
        0..1_000 => x.to_string(),
        1_000..1_000_000 => format!("{:.1} K", x as f64 / 1e3),
        _ => format!("{:.1} M", x as f64 / 1e6),
    }
}

/// The premise the rule spent itself on joined first with the premise it shares the most unbound variables with, as
/// a relation of its own that keeps only the variables the rest of the rule reads: a join that made rows the costly
/// premise threw away then makes them once, keyed, instead of at every firing.
fn hint(h: &Heap, c: &Clause, prems: &[PremSaid]) -> Option<String> {
    let pos: Vec<usize> = (0..c.body.len()).filter(|&i| matches!(c.body[i], Elem::Pos(_))).collect();
    if pos.len() < 3 || pos.len() != c.body.len() { return None; }
    let cost = |i: usize| prems.iter().find(|p| p.at == i).map_or(0, |p| p.asked + p.read);
    let p = *pos.iter().max_by_key(|&&i| cost(i))?;
    if cost(p) == 0 { return None; }
    let vars = |e: &Elem| -> Vec<Term> { e.terms().into_iter().filter(|t| t.is_var()).collect() };
    let bound = prems.iter().find(|x| x.at == p).map_or(String::new(), |x| x.bound.clone());
    let is_bound = |t: Term| { let mut o = String::new(); rofl_parse::src_term(h, t, &mut o); bound.split(", ").any(|b| b.starts_with(&format!("{o} = "))) };
    let pv = vars(&c.body[p]);
    let q = *pos.iter().filter(|&&i| i != p).filter(|&&i| vars(&c.body[i]).iter().any(|v| pv.contains(v))).max_by_key(|&&i| {
        let shared: Vec<Term> = vars(&c.body[i]).into_iter().filter(|v| pv.contains(v)).collect();
        (shared.iter().filter(|v| !is_bound(**v)).count(), cost(i))
    })?;
    let (a, b) = (p.min(q), p.max(q));
    let mut rest: Vec<Term> = c.head.args.iter().copied().filter(|t| t.is_var()).collect();
    for (i, e) in c.body.iter().enumerate() {
        if i != a && i != b { rest.extend(vars(e)); }
    }
    let mut keep: Vec<Term> = Vec::new();
    for v in vars(&c.body[a]).into_iter().chain(vars(&c.body[b])) {
        if rest.contains(&v) && !keep.contains(&v) { keep.push(v); }
    }
    let name = |e: &Elem| match e { Elem::Pos(l) => h.name(l.rel).to_string(), _ => String::new() };
    let book = match c.head.book { rofl_parse::Book::Named(b) => format!("[{}]", h.name(b)), _ => String::new() };
    let mut args = String::new();
    for (k, v) in keep.iter().enumerate() {
        if k > 0 { args.push_str(", "); }
        rofl_parse::src_term(h, *v, &mut args);
    }
    let lit = format!("{}_{}{book}({args})", name(&c.body[a]), name(&c.body[b]));
    let body: Vec<String> = c.body.iter().enumerate().filter(|(i, _)| *i != b).map(|(i, e)| if i == a { lit.clone() } else { rofl_parse::src_elem(h, e) }).collect();
    Some(format!(
        "premises {} and {} joined once, as a relation of their own:\n     {lit} :- {}, {}.\n     {} :- {}.",
        a + 1, b + 1,
        rofl_parse::src_elem(h, &c.body[a]), rofl_parse::src_elem(h, &c.body[b]),
        rofl_parse::lit_book_src(h, &c.head), body.join(", ")
    ))
}
