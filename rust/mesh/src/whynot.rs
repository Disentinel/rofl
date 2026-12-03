//! `--whynot FACT`: why a fact does not hold, by the current engine's own walk over its rules, with every fact
//! this evaluation derived put into its store.

use crate::plan::Program;
use crate::store::Set;
use crate::val::{self, Entry, Val};
use rofl::session::Session;
use rofl::term::Term;

fn term(s: &mut Session, v: Val) -> Term {
    if let Some(i) = val::as_int(v) {
        return Term::int(i);
    }
    match val::dict().get(v) {
        Some(Entry::Atom(a)) => Term::atom(s.eval.h.intern(&a)),
        Some(Entry::Str(a)) => Term::str(s.eval.h.intern(&a)),
        Some(Entry::Func(n, args)) => {
            let name = s.eval.h.intern(&val::dict().text(n).unwrap_or_default());
            let args: Vec<Term> = args.iter().map(|a| term(s, *a)).collect();
            s.eval.h.mkf(name, &args)
        }
        None => Term::atom(s.eval.h.intern("?")),
    }
}

/// Every fact the workers hold, but a lattice value since improved on, as a derived fact of the session's store,
/// with the firings that derived it: a premise the store holds, by its fact.
pub fn fill(s: &mut Session, prog: &Program, sets: &[Vec<Set>]) {
    let mut ids: std::collections::HashMap<u64, u32> = std::collections::HashMap::new();
    let mut firings: Vec<(u32, Vec<u64>)> = Vec::new();
    for (rel, r) in prog.rels.iter().enumerate() {
        let Some((name, book)) = r.name.strip_suffix(']').and_then(|n| n.split_once('[')) else { continue };
        if name.starts_with('$') {
            continue;
        }
        let (rs, ps) = (s.eval.h.intern(name), s.eval.h.intern(book));
        for sh in sets {
            let set = &sh[rel];
            for i in 0..set.n {
                if set.superseded(i) {
                    continue;
                }
                let row: Vec<Val> = if set.w == 0 { Vec::new() } else { set.row(i).to_vec() };
                // a value off a join's carrier is its cell's hole, not a value
                if let Some(crate::store::Order::Join(j)) = set.lat {
                    if crate::join::value(j, row[row.len() - 1]).is_none() {
                        continue;
                    }
                }
                let args: Vec<Term> = row.iter().map(|v| term(s, *v)).collect();
                let h = std::mem::take(&mut s.eval.h);
                let (id, _) = s.eval.store.put(&h, rs, ps, &args, 0);
                s.eval.h = h;
                ids.insert(crate::eval::fid(rel, &row), id);
                for w in set.witnesses(i) {
                    if ((w[0] & 0xffff_ffff) as usize) < prog.rules.len() {
                        firings.push((id, w.to_vec()));
                    }
                }
            }
        }
    }
    for (id, w) in firings {
        let rule = s.eval.h.intern(prog.rules[(w[0] & 0xffff_ffff) as usize].text.split_whitespace().next().unwrap_or("?"));
        let mut prems = Vec::new();
        let mut k = 1;
        while k < w.len() {
            if w[k] != crate::eval::NONE && w[k] & crate::eval::PAIR != 0 {
                k += 3;
                continue;
            }
            if let Some(&p) = ids.get(&w[k]) {
                prems.push(rofl::store::PremRef::Fact(p));
            }
            k += 1;
        }
        s.eval.store.support(id, rofl::store::Witness { rule, tick: 0, prems });
    }
}

/// The widened cells' holes, so that a whynot says how each was widened.
pub fn marks(s: &mut Session, prog: &Program) {
    for ((r, k), (steps, narrowed)) in &prog.wmarks {
        let Some(v) = prog.frozen.get(&(*r, k.clone())) else { continue };
        let m = term(s, crate::eval::lattice_term(&prog.rels[*r].name, k));
        let v = term(s, *v);
        let steps = steps.iter().map(|x| x.map(|y| term(s, y))).collect();
        let narrowed = narrowed.iter().map(|x| x.map(|y| term(s, y))).collect();
        s.eval.widened_mark(m, v, steps, narrowed);
    }
}

/// The answer, and whether the fact holds.
/// `depth`: how far below the failed premises the walk goes (the current engine's 6; 1 inside a why).
pub fn ask(s: &mut Session, q: &str, all: bool, depth: usize) -> (String, bool) {
    let lit = match s.eval.parse_lit(q) {
        Ok(l) => l,
        Err(e) => return (format!("refused: {e}\n"), false),
    };
    let mut b = rofl::engine::WhynotBounds::default();
    b.all = all;
    b.max_depth = depth;
    match s.eval.whynot_text(&lit, &b, Some(q.trim())) {
        Ok((holds, text)) => (format!("{text}\n\n"), holds),
        Err(h) => (format!("{h:?}\n\n"), false),
    }
}
