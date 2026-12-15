// Runs every function of ../src with inputs of their own identity and asserts what ../expected.rofl says: a String
// that reaches an output unchanged keeps its buffer (the same pointer), one that does not is another buffer or no
// String at all; an effect's argument is seen by its effect on a file of its own. `cargo run` here; exit 0 is a pass.
#![allow(dangling_pointers_from_temporaries)] // only the addresses are compared
use summ::{basic, high, objs, sys, traits};

fn s(t: &str) -> (String, *const u8) {
    let v = t.to_string();
    let p = v.as_ptr();
    (v, p)
}

fn main() {
    let (x, px) = s("x");
    assert_eq!(basic::ident(x).as_ptr(), px);
    let (a, pa) = s("a");
    let (b, pb) = s("b");
    let r = basic::pick(a, b);
    assert!(r.as_ptr() == pa && r.as_ptr() != pb);
    let (y, py) = s("y");
    assert_eq!(basic::via(y).as_ptr(), py);
    let (u, pu) = s("up");
    assert_ne!(basic::upper(u).as_ptr(), pu);
    let (g, pg) = s("g");
    assert_eq!(basic::gen_via(g).as_ptr(), pg);
    let (d, pd) = s("d");
    assert_eq!(basic::first(None, d).as_ptr(), pd);
    let (a2, pa2) = s("a");
    assert_eq!(basic::first(Some(a2), "d".into()).as_ptr(), pa2);
    let (w, pw) = s("w");
    assert_eq!(basic::wrap_ok(w).unwrap().as_ptr(), pw);
    let (rr, prr) = s("r");
    assert_eq!(basic::try_via(Ok(rr)).unwrap().as_ptr(), prr);
    let (e, pe) = s("k");
    let (k, pk) = s("k");
    let f = basic::find(vec![e], k).unwrap();
    assert!(f.as_ptr() == pe && f.as_ptr() != pk);
    let (acc, pacc) = s("acc");
    assert_eq!(basic::last(3, acc).as_ptr(), pacc);
    let (v, pv) = s("v");
    assert_eq!(basic::even(3, v).as_ptr(), pv);
    let (v2, pv2) = s("v");
    assert_eq!(basic::odd(2, v2).as_ptr(), pv2);
    let mut out = Vec::new();
    let (s1, ps1) = s("s");
    basic::put(&mut out, s1);
    assert_eq!(out[0].as_ptr(), ps1);
    let mut slot = String::new();
    let (s2, ps2) = s("s");
    basic::set(&mut slot, s2);
    assert_eq!(slot.as_ptr(), ps2);
    let mut dst = Vec::new();
    let (q, pq) = s("q");
    basic::put_via(&mut dst, q);
    assert_eq!(dst[0].as_ptr(), pq);
    let (c, pc) = s("c");
    assert_eq!(basic::collect_via(c)[0].as_ptr(), pc);
    let (n1, pn1) = s("n");
    assert_eq!(basic::names(vec![n1])[0].as_ptr(), pn1);
    assert_eq!(basic::lens(vec!["ab".into()]), vec![2]);

    let (k, pk) = s("k");
    assert_eq!(high::apply_id(k).as_ptr(), pk);
    let (m, pm) = s("m");
    assert_ne!(high::apply_drop(m).as_ptr(), pm);
    let (c, pc) = s("c");
    assert_eq!(high::local_closure(c).as_ptr(), pc);

    let (t, pt) = s("t");
    assert_eq!(traits::by_dyn(&traits::Keep, t).as_ptr(), pt);
    let (t, pt) = s("t");
    assert_eq!(traits::by_gen(&traits::Keep, t).as_ptr(), pt);
    let (t, pt) = s("T");
    assert_ne!(traits::only_lose(&traits::Lose, t).as_ptr(), pt);

    let (v, pv) = s("v");
    let mut bx = objs::Boxed::new(v);
    assert_eq!(bx.val.as_ptr(), pv);
    assert_eq!(bx.get().as_ptr(), pv);
    let (i, pi) = s("i");
    bx.put(i);
    assert_eq!(bx.items[0].as_ptr(), pi);
    let (w, pw) = s("w");
    bx.set(w);
    assert_eq!(bx.val.as_ptr(), pw);
    let (k, pk) = s("k");
    bx.keep(k);
    assert!(bx.val.as_ptr() == pk && bx.items.iter().all(|i| i.as_ptr() != pk));
    let (t, pt) = s("t");
    assert_eq!(bx.twice(t).as_ptr(), pt);
    let pval = bx.val.as_ptr();
    assert_eq!(bx.me().val.as_ptr(), pval);

    let dir = std::env::temp_dir().join(format!("summ-verify-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let at = |n: &str| dir.join(n).to_string_lossy().into_owned();
    std::fs::write(at("p"), "p").unwrap();
    sys::remove(at("p"));
    assert!(!dir.join("p").exists());
    std::fs::write(at("q"), "q").unwrap();
    sys::clean(at("q"));
    assert!(!dir.join("q").exists());
    std::fs::write(at("src"), "src").unwrap();
    sys::backup(at("src"), at("dst"));
    assert_eq!(std::fs::read_to_string(at("dst")).unwrap(), "src");
    sys::save(&at("path"), "body".into());
    assert_eq!(sys::load(&at("path")), "body");
    std::fs::remove_dir_all(&dir).unwrap();
    println!("verify: every sums and never held");
}
