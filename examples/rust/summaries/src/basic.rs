// a parameter into the result, through locals, callees, the standard library's containers, `?` and recursion

pub fn ident(x: String) -> String {
    x
}

pub fn pick(a: String, b: String) -> String {
    let _n = b.len();
    a
}

pub fn via(y: String) -> String {
    let t = ident(y);
    t
}

pub fn drop_it(z: String) -> usize {
    ident(z).len()
}

pub fn upper(s: String) -> String {
    s.to_uppercase()
}

pub fn generic<T>(v: T) -> T {
    v
}

pub fn gen_via(g: String) -> String {
    generic(g)
}

pub fn first(a: Option<String>, d: String) -> String {
    a.unwrap_or(d)
}

pub fn wrap_ok(w: String) -> Result<String, String> {
    Ok(w)
}

pub fn try_via(r: Result<String, String>) -> Result<String, String> {
    let v = r?;
    Ok(v)
}

pub fn find(xs: Vec<String>, k: String) -> Option<String> {
    for x in xs {
        if x == k {
            return Some(x);
        }
    }
    None
}

pub fn last(n: u32, acc: String) -> String {
    if n == 0 {
        acc
    } else {
        last(n - 1, acc)
    }
}

pub fn even(n: u32, v: String) -> String {
    if n == 0 {
        v
    } else {
        odd(n - 1, v)
    }
}

pub fn odd(n: u32, v: String) -> String {
    if n == 0 {
        v
    } else {
        even(n - 1, v)
    }
}

// a `&mut` parameter: what the caller's place holds after the call
pub fn put(out: &mut Vec<String>, s: String) {
    out.push(s);
}

pub fn set(slot: &mut String, s: String) {
    *slot = s;
}

pub fn put_via(dst: &mut Vec<String>, q: String) {
    put(dst, q)
}

pub fn collect_via(c: String) -> Vec<String> {
    let mut v = Vec::new();
    put(&mut v, c);
    v
}

// iterator chains: a closure's parameter takes what the receiver holds, and the chain gives what the closure gives
pub fn names(xs: Vec<String>) -> Vec<String> {
    xs.into_iter().filter(|s| !s.is_empty()).map(|s| s).collect()
}

pub fn lens(ys: Vec<String>) -> Vec<usize> {
    ys.iter().map(|s| s.len()).collect()
}
