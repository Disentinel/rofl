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

/// Every fact the workers hold, but a lattice value since improved on, as a derived fact of the session's store.
pub fn fill(s: &mut Session, prog: &Program, sets: &[Vec<Set>]) {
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
                let args: Vec<Term> = row.iter().map(|v| term(s, *v)).collect();
                let h = std::mem::take(&mut s.eval.h);
                s.eval.store.add(&h, rs, ps, &args, 0);
                s.eval.h = h;
            }
        }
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
