//! The join lattices: `union` of sets `set(E, ...)`, `hull` of intervals `iv(Lo, Hi)`, `bitor` of bitsets. A value
//! has one spelling: a set's elements in the order of their text, once each.

use crate::val::{self, Entry, Val};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Join {
    Union,
    Hull,
    Bitor,
}

impl Join {
    pub fn of(op: &str) -> Option<Join> {
        match op {
            "union" => Some(Join::Union),
            "hull" => Some(Join::Hull),
            "bitor" => Some(Join::Bitor),
            _ => None,
        }
    }
}

fn text(v: Val) -> String {
    let mut s = String::new();
    val::dict().show(v, &mut s);
    s
}

/// A set's elements, if `v` is a set.
pub fn members(v: Val) -> Option<Vec<Val>> {
    let d = val::dict();
    match d.get(v)? {
        Entry::Func(n, args) if d.text(n).as_deref() == Some("set") && !args.is_empty() => Some(args),
        _ => None,
    }
}

/// The set of these elements, spelled once.
pub fn set(mut xs: Vec<Val>) -> Val {
    let mut keyed: Vec<(String, Val)> = xs.drain(..).map(|x| (text(x), x)).collect();
    keyed.sort();
    keyed.dedup_by(|a, b| a.1 == b.1);
    let d = val::dict();
    d.func(d.atom("set"), &keyed.into_iter().map(|x| x.1).collect::<Vec<_>>())
}

/// A ground set written in any order or with a repeat, inner sets first, in its one spelling; anything else as it is.
pub fn canon(v: Val) -> Val {
    let d = val::dict();
    match d.get(v) {
        Some(Entry::Func(n, args)) => {
            let args: Vec<Val> = args.into_iter().map(canon).collect();
            if d.text(n).as_deref() == Some("set") && !args.is_empty() {
                set(args)
            } else {
                d.func(n, &args)
            }
        }
        _ => v,
    }
}

const NINF: i128 = i128::MIN;
const INF: i128 = i128::MAX;

fn end(v: Val) -> Option<i128> {
    if let Some(i) = val::as_int(v) {
        return Some(i as i128);
    }
    match val::dict().text(v)?.as_str() {
        "ninf" => Some(NINF),
        "inf" => Some(INF),
        _ => None,
    }
}

fn end_val(x: i128) -> Val {
    match x {
        NINF => val::dict().atom("ninf"),
        INF => val::dict().atom("inf"),
        x => val::int(x as i64),
    }
}

/// An interval's ends.
pub fn interval(v: Val) -> Option<(i128, i128)> {
    let d = val::dict();
    match d.get(v)? {
        Entry::Func(n, args) if d.text(n).as_deref() == Some("iv") && args.len() == 2 => {
            let (lo, hi) = (end(args[0])?, end(args[1])?);
            (lo <= hi).then_some((lo, hi))
        }
        _ => None,
    }
}

pub fn iv(lo: i128, hi: i128) -> Val {
    let d = val::dict();
    d.func(d.atom("iv"), &[end_val(lo), end_val(hi)])
}

fn bits(v: Val) -> Option<i64> {
    val::as_int(v).filter(|x| (0..1 << 60).contains(x))
}

/// The value in its carrier's one spelling, or None off the carrier.
pub fn value(j: Join, v: Val) -> Option<Val> {
    match j {
        Join::Union => members(v).map(|xs| set(xs.into_iter().map(canon).collect())),
        Join::Hull => interval(v).map(|(lo, hi)| iv(lo, hi)),
        Join::Bitor => bits(v).map(val::int),
    }
}

/// The least value above both, or None if either is off the carrier.
pub fn join(j: Join, a: Val, b: Val) -> Option<Val> {
    match j {
        Join::Union => {
            let mut xs = members(a)?;
            xs.extend(members(b)?);
            Some(set(xs))
        }
        Join::Hull => {
            let ((a0, a1), (b0, b1)) = (interval(a)?, interval(b)?);
            Some(iv(a0.min(b0), a1.max(b1)))
        }
        Join::Bitor => Some(val::int(bits(a)? | bits(b)?)),
    }
}

/// `A subset S`: A is below S in whichever carrier both are of.
pub fn below(a: Val, s: Val) -> bool {
    if let (Some(x), Some(y)) = (members(a), members(s)) {
        return x.iter().all(|e| y.contains(e));
    }
    if let (Some((a0, a1)), Some((b0, b1))) = (interval(a), interval(s)) {
        return b0 <= a0 && a1 <= b1;
    }
    if let (Some(x), Some(y)) = (bits(a), bits(s)) {
        return x & y == x;
    }
    false
}
