//! The join lattices: `union` of sets `set(E, ...)`, `hull` of intervals `iv(Lo, Hi)`, `bitor` of bitsets. A value
//! has one spelling: a set's elements in the order of their text, once each.

use crate::mesh::val::{self, Entry, Val};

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

/// The set `a`, in its one spelling, with the elements of `ys`, written in any order: a text is written only of those
/// `a` lacks and of the few of `a` they are placed by.
fn with(a: Val, xs: Vec<Val>, mut ys: Vec<Val>) -> Val {
    let held: crate::mesh::HashSet<Val> = xs.iter().copied().collect();
    ys.retain(|y| !held.contains(y));
    if ys.is_empty() {
        return a;
    }
    let mut keyed: Vec<(String, Val)> = ys.into_iter().map(|y| (text(y), y)).collect();
    keyed.sort();
    keyed.dedup_by(|a, b| a.1 == b.1);
    let mut out = Vec::with_capacity(xs.len() + keyed.len());
    let mut rest = &xs[..];
    for (t, y) in keyed {
        let (before, after) = rest.split_at(rest.partition_point(|&x| text(x).cmp(&t).then(x.cmp(&y)).is_lt()));
        out.extend_from_slice(before);
        out.push(y);
        rest = after;
    }
    out.extend_from_slice(rest);
    let d = val::dict();
    d.func(d.atom("set"), &out)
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
            (lo <= hi || brk!("join_iv_inverted" => true; false)).then_some((lo, hi))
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

/// The least value above both, `a` in its one spelling, or None if either is off the carrier.
pub fn join(j: Join, a: Val, b: Val) -> Option<Val> {
    match j {
        Join::Union => {
            let (xs, ys) = (members(a)?, members(b)?);
            Some(with(a, xs, brk!("union_left" => Vec::new(); ys)))
        }
        Join::Hull => {
            let ((a0, a1), (b0, b1)) = (interval(a)?, interval(b)?);
            Some(iv(a0.min(b0), brk!("hull_low_only" => a1; a1.max(b1))))
        }
        Join::Bitor => Some(val::int(brk!("bitor_and" => bits(a)? & bits(b)?; bits(a)? | bits(b)?))),
    }
}

/// The carrier a value's shape names, and the value in it; None when it is no value of any (`set_type_error`).
pub fn read(v: Val) -> Option<(Join, Val)> {
    let d = val::dict();
    let j = if val::as_int(v).is_some() {
        Join::Bitor
    } else {
        match d.get(v)? {
            Entry::Func(n, _) if d.text(n).as_deref() == Some("iv") => Join::Hull,
            _ => Join::Union,
        }
    };
    Some((j, value(j, v)?))
}

/// `A subset S`: A is below S in the carrier both are of; None when either is no value or they are of two.
pub fn below(a: Val, s: Val) -> Option<bool> {
    let ((j, s), (k, a)) = (read(s)?, read(a)?);
    if j != k {
        return None;
    }
    if j == Join::Hull && brk!("subset_iv_low_only" => true; false) {
        return Some(interval(a)?.0 >= interval(s)?.0);
    }
    Some(join(j, a, s)? == s)
}

const INT_MIN: i128 = -(1 << 60);
const INT_MAX: i128 = (1 << 60) - 1;

/// An interval function's value (`ivadd`, `ivsub`, `ivmul`, `ivmeet`) over intervals or integers: None when `name`
/// is none, else the value, `Ok(None)` for an empty meet (no value and no fault), or the fault.
pub fn iv_fn(name: &str, a: Val, b: Val) -> Option<Result<Option<Val>, &'static str>> {
    if !matches!(name, "ivadd" | "ivsub" | "ivmul" | "ivmeet") {
        return None;
    }
    let operand = |v: Val| val::as_int(v).map(|i| (i as i128, i as i128)).or_else(|| interval(v));
    let (Some((a0, a1)), Some((b0, b1))) = (operand(a), operand(b)) else { return Some(Err("arith_type_error")) };
    let fin = |x: i128| if (INT_MIN..=INT_MAX).contains(&x) { Ok(x) } else { Err("arith_overflow") };
    let r = (|| -> Result<Option<(i128, i128)>, &'static str> {
        Ok(Some(match name {
            "ivadd" => (if a0 == NINF || b0 == NINF { NINF } else { fin(a0 + b0)? }, if a1 == INF || b1 == INF { INF } else { fin(a1 + b1)? }),
            "ivsub" => (if a0 == NINF || b1 == INF { NINF } else { fin(a0 - b1)? }, if a1 == INF || b0 == NINF { INF } else { fin(brk!("ivsub_same_ends" => a1 - b1; a1 - b0))? }),
            "ivmul" => {
                if b0 != b1 || b0 == NINF || b0 == INF {
                    return Err("arith_type_error");
                }
                match b0.cmp(&0) {
                    std::cmp::Ordering::Equal => (0, 0),
                    std::cmp::Ordering::Greater => (if a0 == NINF { NINF } else { fin(a0 * b0)? }, if a1 == INF { INF } else { fin(a1 * b0)? }),
                    std::cmp::Ordering::Less => (if a1 == INF { NINF } else { fin(a1 * b0)? }, if a0 == NINF { INF } else { fin(a0 * b0)? }),
                }
            }
            _ => {
                let (lo, hi) = (a0.max(b0), brk!("ivmeet_keeps_high" => a1; a1.min(b1)));
                if lo > hi {
                    return Ok(None);
                }
                (lo, hi)
            }
        }))
    })();
    Some(r.map(|x| x.map(|(lo, hi)| iv(lo, hi))))
}

/// A widening step: each end the join moved goes to the next threshold past it, or to its infinity.
pub fn widen_iv(old: (i128, i128), joined: (i128, i128), th: &[i64]) -> (i128, i128) {
    let up = |x: i128| th.iter().map(|&t| t as i128).find(|&t| t >= x).unwrap_or(INF);
    let down = |x: i128| th.iter().rev().map(|&t| t as i128).find(|&t| t <= x).unwrap_or(NINF);
    if brk!("widen_both_ends" => true; false) {
        return (NINF, INF);
    }
    (if joined.0 < old.0 { down(joined.0) } else { old.0 }, if joined.1 > old.1 { up(joined.1) } else { old.1 })
}

/// A descending step: an end the widening raised comes down to what the rules contribute, where that is inside it.
pub fn narrow_iv(x: (i128, i128), fresh: (i128, i128), raised: (bool, bool)) -> (i128, i128) {
    (if raised.0 && fresh.0 > x.0 { fresh.0 } else { x.0 }, if raised.1 && fresh.1 < x.1 { brk!("narrow_overshoot" => fresh.1.saturating_sub(1); fresh.1) } else { x.1 })
}
