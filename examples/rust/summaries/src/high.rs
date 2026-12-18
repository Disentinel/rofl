// closures: passed to a function of the crate that calls them, and kept in a local and called

pub fn apply<F: Fn(String) -> String>(f: F, x: String) -> String {
    f(x)
}

pub fn apply_id(k: String) -> String {
    apply(|v| v, k)
}

pub fn apply_drop(m: String) -> String {
    apply(|v| v.to_uppercase(), m)
}

pub fn local_closure(c: String) -> String {
    let g = |v: String| v;
    g(c)
}
