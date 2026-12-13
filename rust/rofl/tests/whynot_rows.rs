//! Whynot walked over mesh's rows finds the facts that hold, however a literal binds them, and by file says the
//! premises each file stops at.

use rofl::engine::WhynotBounds;
use rofl::session::Session;

const W: &str = r#"
held(cell(r1, 1, 0, k(a)), late).
held(cell(r2, 2, 0, k(b)), late).
pair(a, b).
pair(a, b, c).
score(a1, 10). score(a2, 20). score(a3, 45).
pct(100).
top(P, Q) :- pct(P), Q is quantile(P, V ; K : score(K, V)).
named(K) :- score(K, _), not gone(K).
gone(a2).
"#;

fn world() -> Session {
    let _one = rofl::mesh::alone();
    let mut s = Session::fresh(1_000_000);
    s.load(W, None).expect("load");
    s.evaluate().expect("evaluate");
    s
}

fn holds(s: &mut Session, q: &str) -> bool {
    s.whynot(q, &WhynotBounds::default()).expect("whynot").0
}

#[test]
fn a_term_bound_inside_past_an_open_place_is_found() {
    let mut s = world();
    assert!(holds(&mut s, "held(cell(R, 1, B, L), late)"));
    assert!(holds(&mut s, "held(cell(R, A, B, k(b)), late)"));
    assert!(!holds(&mut s, "held(cell(R, 3, B, L), late)"));
}

#[test]
fn a_name_of_two_arities_is_read_at_the_literals_own() {
    let mut s = world();
    assert!(holds(&mut s, "pair(a, b)"));
    assert!(holds(&mut s, "pair(a, b, c)"));
}

#[test]
fn by_file_a_quantile_that_holds_stops_nowhere() {
    let mut s = world();
    let rows = s.whynot_files("top(100, 45)", &WhynotBounds::default(), &[("a".into(), "a".into())]).expect("by file");
    assert_eq!(rows.len(), 1);
    assert!(rows[0].stops.is_empty(), "{:?}", rows[0]);
}

#[test]
fn by_file_each_file_says_where_it_stops() {
    let mut s = world();
    let rows = s.whynot_files("named(K)", &WhynotBounds::default(), &[("a1".into(), "one".into()), ("a2".into(), "two".into())]).expect("by file");
    let two = rows.iter().find(|r| r.file == "two").expect("two");
    assert_eq!(two.found, 0);
    assert_eq!(two.stops, vec!["not gone[main](a2) -- blocked: gone[main](a2) holds".to_string()]);
    let one = rows.iter().find(|r| r.file == "one").expect("one");
    assert_eq!(one.found, 1);
}
