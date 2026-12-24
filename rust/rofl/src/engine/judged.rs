//! WHAT THE KERNEL'S POLICY ANSWERED, KEPT BY WHAT IT JUDGED. safety.rofl's answer is a function of the rows it is given
//! (the rules said as facts) and of the kernel; a question verb loads the same model at every question, and judging the
//! JS model takes a second. Its answer lies in a file named by the sum of those rows, whatever world they came with; a
//! file that does not read back whole is no answer, and the policy is evaluated.

use super::*;
use serde_json::{json, Value};

/// Where the answers are kept: set by the question verbs, which keep their worlds by themselves; none elsewhere, so
/// that a gate computes.
pub static KEPT_IN: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

/// The file of the answer to `judged`: a sum over its rows in any order (they lie in the order of their names'
/// numbers, which differs from load to load), each by the text of its terms.
pub fn file(h: &Heap, judged: &[Vec<Term>]) -> Option<std::path::PathBuf> {
    // (a planted fault may be the policy's: none is kept for a run without it)
    let dir = KEPT_IN.lock().unwrap().clone().filter(|_| !cfg!(feature = "breaks"))?;
    let mut told: HashMap<u64, [u64; 2]> = HashMap::new();
    let mut text = String::new();
    let mut all = [0u64; 2];
    for row in judged {
        let mut sums = [crate::arena::Sum::default(); 2];
        sums[1].add(b"2");
        for t in row {
            let of = told.entry(t.bits()).or_insert_with(|| {
                text.clear();
                h.canon_term(*t, &mut text);
                [b"1", b"2"].map(|seed| {
                    let mut s = crate::arena::Sum::default();
                    s.add(seed);
                    s.add(text.as_bytes());
                    s.value()
                })
            });
            for k in 0..2 {
                sums[k].add(&of[k].to_le_bytes());
            }
        }
        for k in 0..2 {
            all[k] = all[k].wrapping_add(sums[k].value());
        }
    }
    Some(dir.join(format!("{:016x}{:016x}-{}-{}.json", all[0], all[1], judged.len(), crate::kernel::KERNEL_HASH)))
}

pub fn read(h: &mut Heap, p: &std::path::Path) -> Option<RuleAnswer> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()?;
    let mut sym = |x: &Value| x.as_str().map(|s| h.intern(s));
    let mut syms = |x: &Value| x.as_array()?.iter().map(&mut sym).collect::<Option<Vec<Sym>>>();
    let (unsafe_rules, demand_rels, late) = (syms(&v["unsafe_rules"])?, syms(&v["demand_rels"])?, syms(&v["late"])?);
    let mut pairs = |x: &Value| x.as_array()?.iter().map(|p| <[Sym; 2]>::try_from(syms(p)?).ok().map(|[a, b]| (a, b))).collect::<Option<Vec<(Sym, Sym)>>>();
    let (agg_refused, lattice_refused) = (pairs(&v["agg_refused"])?, pairs(&v["lattice_refused"])?);
    let mut lists = |x: &Value| x.as_array()?.iter().map(|p| { let l = syms(p)?; Some((*l.first()?, l[1..].to_vec())) }).collect::<Option<HashMap<Sym, Vec<Sym>>>>();
    let (trigger, lattice_outer) = (lists(&v["trigger"])?, lists(&v["lattice_outer"])?);
    let empty_zero = v["empty_zero"].as_array()?.iter().map(|p| Some((h.intern(p[0].as_str()?), p[1].as_u64()? as u32))).collect::<Option<_>>()?;
    Some(RuleAnswer {
        unsafe_rules,
        demand_rels,
        trigger,
        late,
        reads_provenance: v["reads_provenance"].as_bool()?,
        agg_refused,
        empty_zero,
        reads_members: v["reads_members"].as_bool()?,
        lattice_refused,
        lattice_outer,
        reads_lattice_members: v["reads_lattice_members"].as_bool()?,
        reads_dominated: v["reads_dominated"].as_bool()?,
    })
}

/// Written aside and renamed: two runs at once each leave a whole file, the same. A disk that takes none keeps none.
pub fn write(h: &Heap, p: &std::path::Path, a: &RuleAnswer) {
    let n = |s: &Sym| h.name(*s).to_string();
    let syms = |l: &[Sym]| l.iter().map(n).collect::<Vec<_>>();
    let pairs = |l: &[(Sym, Sym)]| l.iter().map(|(a, b)| [n(a), n(b)]).collect::<Vec<_>>();
    let lists = |m: &HashMap<Sym, Vec<Sym>>| m.iter().map(|(k, l)| std::iter::once(n(k)).chain(syms(l)).collect::<Vec<_>>()).collect::<Vec<_>>();
    let v = json!({
        "unsafe_rules": syms(&a.unsafe_rules),
        "demand_rels": syms(&a.demand_rels),
        "trigger": lists(&a.trigger),
        "late": syms(&a.late),
        "reads_provenance": a.reads_provenance,
        "agg_refused": pairs(&a.agg_refused),
        "empty_zero": a.empty_zero.iter().map(|(r, k)| json!([n(r), k])).collect::<Vec<_>>(),
        "reads_members": a.reads_members,
        "lattice_refused": pairs(&a.lattice_refused),
        "lattice_outer": lists(&a.lattice_outer),
        "reads_lattice_members": a.reads_lattice_members,
        "reads_dominated": a.reads_dominated,
    });
    let aside = p.with_extension(std::process::id().to_string());
    let made = p.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok());
    if made && std::fs::write(&aside, v.to_string()).is_ok() && std::fs::rename(&aside, p).is_err() {
        let _ = std::fs::remove_file(&aside);
    }
}
