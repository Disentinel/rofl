//! THE CELLS ON AN IMPROVING CYCLE of the lattices a wall left open (docs/aggregates.md, Holes, "At a wall"): a cell
//! some value of which was first concluded, through first derivations, from an earlier value of the same cell. A min
//! over a negative cycle, or a max over a positive one, improves until a wall stops it; a tie is no first conclusion,
//! and cells that improved through one another along paths where no value came back through its own cell are none.
use crate::mesh::eval::{fid, AXIOM, FOLDED};
use crate::mesh::plan::Program;
use crate::mesh::store::Set;
use crate::mesh::{HashMap, HashSet};

/// Each improving cycle's cells, by relation and key, of the lattices `open` (the sets of every worker).
pub fn cells(prog: &Program, sets: &[Vec<Set>], open: &[usize]) -> Vec<(usize, Vec<u64>)> {
    let strata: HashSet<u32> = open.iter().map(|&r| prog.rels[r].stratum).collect();
    // every fact of those strata: its relation and row, and the premises of its first derivation
    let mut at: HashMap<u64, (usize, Vec<u64>, Vec<u64>)> = HashMap::default();
    for sh in sets {
        for (r, set) in sh.iter().enumerate() {
            if set.w == 0 || !strata.contains(&prog.rels[r].stratum) {
                continue;
            }
            for i in 0..set.n {
                let Some(w) = set.witnesses(i).into_iter().next() else { continue };
                let rule = w[0] & 0xffff_ffff;
                if rule == AXIOM || rule == FOLDED {
                    continue;
                }
                let row = set.row(i).to_vec();
                at.insert(fid(r, &row), (r, row, w[1..].to_vec()));
            }
        }
    }
    let cell = |r: usize, row: &[u64]| -> Option<(usize, Vec<u64>)> { open.contains(&r).then(|| (r, row[..prog.rels[r].own.unwrap_or(row.len())].to_vec())) };
    let mut values: HashMap<(usize, Vec<u64>), Vec<u64>> = HashMap::default();
    for (f, (r, row, _)) in &at {
        if let Some(c) = cell(*r, row) {
            values.entry(c).or_default().push(*f);
        }
    }
    let mut out: Vec<(usize, Vec<u64>)> = Vec::new();
    for (c, fs) in &values {
        // backwards from every value of the cell at once: a premise that is a value of the cell is an earlier one
        let mut stack = fs.clone();
        let mut seen: HashSet<u64> = HashSet::default();
        let mut own = false;
        'walk: while let Some(f) = stack.pop() {
            if !seen.insert(f) {
                continue;
            }
            let Some((_, _, prems)) = at.get(&f) else { continue };
            for &q in prems {
                let Some((qr, qrow, _)) = at.get(&q) else { continue };
                if cell(*qr, qrow).as_ref() == Some(c) {
                    own = true;
                    break 'walk;
                }
                stack.push(q);
            }
        }
        if own {
            out.push(c.clone());
        }
    }
    out.sort_unstable();
    out
}

/// The cells `cyc` withdrawn with everything that rests on them: a fact of the open lattices' strata stands by a
/// derivation whose premises all stand, a lattice cell whose value now does not stand goes whole. Taken out of the
/// sets and the results; the cells that went with them, beside `cyc`, are returned.
pub(crate) fn withdraw(prog: &Program, sets: &mut [Vec<Set>], results: &mut [(usize, u64, Vec<u64>)], open: &[usize], cyc: &[(usize, Vec<u64>)]) -> Vec<(usize, Vec<u64>)> {
    use crate::mesh::eval::prems;
    let low = open.iter().map(|&r| prog.rels[r].stratum).min().unwrap_or(0);
    let cyc: HashSet<(usize, Vec<u64>)> = cyc.iter().cloned().collect();
    // a lattice's closed values: each row of `fin` is the value its lattice holds now
    let lat_of: HashMap<usize, usize> = prog.rels.iter().enumerate().filter_map(|(r, x)| x.fin.map(|f| (f, r))).collect();
    let key = |r: usize, row: &[u64]| -> Vec<u64> { row[..prog.rels[r].own.unwrap_or(row.len())].to_vec() };
    // every fact of those strata and above: where it is, and its derivations' premises
    let mut at: HashMap<u64, (usize, usize, usize)> = HashMap::default();
    let mut derivs: Vec<(u64, Vec<u64>)> = Vec::new();
    for (w, sh) in sets.iter().enumerate() {
        for (r, set) in sh.iter().enumerate() {
            if set.w == 0 || prog.rels[r].stratum < low {
                continue;
            }
            for i in 0..set.n {
                let row = set.row(i);
                let f = fid(r, row);
                at.insert(f, (w, r, i));
                if let Some(&l) = lat_of.get(&r) {
                    derivs.push((f, vec![fid(l, row)]));
                    continue;
                }
                for wt in set.witnesses(i) {
                    let rule = wt[0] & 0xffff_ffff;
                    derivs.push((f, if rule == AXIOM { Vec::new() } else { prems(wt) }));
                }
            }
        }
    }
    let seeded = |r: usize, row: &[u64]| -> bool {
        let l = lat_of.get(&r).copied().unwrap_or(r);
        prog.rels[l].lat.is_some() && cyc.contains(&(l, key(l, row)))
    };
    // stands: a derivation of a fact not seeded whose premises in these strata all stand
    let mut left: Vec<usize> = Vec::with_capacity(derivs.len());
    let mut users: HashMap<u64, Vec<usize>> = HashMap::default();
    let mut stands: HashSet<u64> = HashSet::default();
    let mut todo: Vec<u64> = Vec::new();
    for (k, (f, ps)) in derivs.iter().enumerate() {
        let inside: Vec<u64> = ps.iter().copied().filter(|p| at.contains_key(p)).collect();
        left.push(inside.len());
        for p in &inside {
            users.entry(*p).or_default().push(k);
        }
        let (w, r, i) = at[f];
        if inside.is_empty() && !seeded(r, sets[w][r].row(i)) && stands.insert(*f) {
            todo.push(*f);
        }
    }
    while let Some(p) = todo.pop() {
        for &k in users.get(&p).into_iter().flatten() {
            left[k] -= 1;
            let f = derivs[k].0;
            let (w, r, i) = at[&f];
            if left[k] == 0 && !seeded(r, sets[w][r].row(i)) && stands.insert(f) {
                todo.push(f);
            }
        }
    }
    // a cell goes whole where its value now does not stand
    let mut cells: HashSet<(usize, Vec<u64>)> = HashSet::default();
    for (f, &(w, r, i)) in &at {
        if prog.rels[r].lat.is_some() && !stands.contains(f) && !sets[w][r].superseded(i) {
            cells.insert((r, key(r, sets[w][r].row(i))));
        }
    }
    let mut gone: Vec<(u64, usize, usize, usize)> = Vec::new();
    for (f, &(w, r, i)) in &at {
        let l = lat_of.get(&r).copied().unwrap_or(r);
        let out = if prog.rels[l].lat.is_some() { cells.contains(&(l, key(l, sets[w][r].row(i)))) } else { !stands.contains(f) };
        if out {
            gone.push((*f, w, r, i));
        }
    }
    for &(_, w, r, i) in &gone {
        let row = sets[w][r].row(i).to_vec();
        let e = &mut results[r];
        if let Some(p) = e.2.chunks(row.len().max(1)).position(|x| x == row.as_slice()) {
            e.2.drain(p * row.len()..(p + 1) * row.len());
        }
        e.0 = e.0.saturating_sub(1);
        e.1 = e.1.wrapping_sub(crate::mesh::val::hash_row(7, &row));
        sets[w][r].kill(i);
    }
    let mut out: Vec<(usize, Vec<u64>)> = cells.into_iter().filter(|c| !cyc.contains(c)).collect();
    out.sort_unstable();
    out
}
