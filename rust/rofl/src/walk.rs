//! WALKS OF TERMS WITH A STACK OF THEIR OWN. A term is as deep as the facts make it (a list is as deep as it is long),
//! and a thread's stack is not: a walk that calls itself ends the process some tens of thousands of levels down. So what
//! reads the terms of facts goes through these. What a rule writes is bounded where it is read (`rofl_parse::RULE_DEEP`),
//! and a walk along it may call itself.

/// Whether `f` says yes of `top` or of any part it puts in the list: the last put is read next, so parts put in reverse
/// are read as written.
pub fn any<N>(top: N, mut f: impl FnMut(N, &mut Vec<N>) -> bool) -> bool {
    let (mut todo, mut next) = (Vec::new(), Some(top));
    while let Some(n) = next {
        if f(n, &mut todo) {
            return true;
        }
        next = todo.pop();
    }
    false
}

/// What a node of a `fold` is: its result, or what to keep of it and its parts.
pub enum Node<N, H, R> {
    Is(R),
    In(H, Vec<N>),
}

/// `top` read from its leaves up, left to right: `close` makes a node of its parts' results. `w` is what both write.
pub fn fold<W: ?Sized, N, H, R>(w: &mut W, top: N, mut open: impl FnMut(&mut W, N) -> Node<N, H, R>, mut close: impl FnMut(&mut W, H, Vec<R>) -> R) -> R {
    let mut up: Vec<(H, std::vec::IntoIter<N>, Vec<R>)> = Vec::new();
    let mut next = top;
    loop {
        let mut made = match open(w, next) {
            Node::Is(r) => Some(r),
            Node::In(h, parts) => {
                let n = parts.len();
                up.push((h, parts.into_iter(), Vec::with_capacity(n)));
                None
            }
        };
        next = loop {
            let Some(at) = up.last_mut() else { return made.expect("a node with no parts left was made") };
            at.2.extend(made.take());
            if let Some(n) = at.1.next() {
                break n;
            }
            let (h, _, parts) = up.pop().expect("the node just read");
            made = Some(close(w, h, parts));
        };
    }
}

/// `top` written as `name(part, part)`: `node` writes a leaf whole, or a compound's name, and gives its parts.
pub fn write<N, I: Iterator<Item = N>>(top: N, out: &mut String, sep: &str, mut node: impl FnMut(N, &mut String) -> Option<I>) {
    let mut up: Vec<I> = Vec::new();
    let (mut next, mut first) = (top, false);
    loop {
        if let Some(parts) = node(next, out) {
            out.push('(');
            up.push(parts);
            first = true;
        }
        next = loop {
            let Some(at) = up.last_mut() else { return };
            if let Some(n) = at.next() {
                if !std::mem::take(&mut first) {
                    out.push_str(sep);
                }
                break n;
            }
            first = false;
            up.pop();
            out.push(')');
        };
    }
}

/// A piece of a text: a node to write there, or the text itself.
#[derive(Clone)]
pub enum Piece<N> {
    Node(N),
    Text(String),
}

/// `top` written as the pieces `f` cuts each node into.
pub fn say<N>(top: N, mut f: impl FnMut(N) -> Vec<Piece<N>>) -> String {
    let (mut out, mut todo) = (String::new(), vec![Piece::Node(top)]);
    while let Some(p) = todo.pop() {
        match p {
            Piece::Text(s) => out.push_str(&s),
            Piece::Node(n) => todo.extend(f(n).into_iter().rev()),
        }
    }
    out
}

/// `nodes` between `open` and `close`, a comma and a space between two.
pub fn listed<N>(open: String, nodes: impl IntoIterator<Item = N>, close: &str) -> Vec<Piece<N>> {
    let mut out = vec![Piece::Text(open)];
    for (i, n) in nodes.into_iter().enumerate() {
        if i > 0 {
            out.push(Piece::Text(", ".into()));
        }
        out.push(Piece::Node(n));
    }
    out.push(Piece::Text(close.into()));
    out
}
