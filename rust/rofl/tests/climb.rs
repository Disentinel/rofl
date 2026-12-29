//! A question answered on demand that asks itself goes on from what its last round added (src/wn.rs, `Walk::find`): the
//! answers of a long climb, of a ring, of a rule that asks itself twice and of two that ask each other, against the same
//! closures concluded by plain rules; and a climb drawn as a tree (src/bin/rofl/tree.rs).
use std::process::Command;

fn ask(name: &str, world: &str, q: &str) -> String {
    let dir = std::env::temp_dir().join(format!("rofl-climb-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("w.rofl"), world).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).env("XDG_CACHE_HOME", dir.join(".cache")).args(["ask", q, "w.rofl"]).output().unwrap();
    assert!(o.status.success(), "{q}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn edges() -> String {
    let long: String = (0..600).map(|i| format!("e({i}, {}).\n", i + 1)).collect();
    format!("{long}e(600, 300). e(900, 901). e(901, 902). e(902, 900). e(902, 5).\n")
}

const CLOSURE: &str = "all(X, Y) :- e(X, Y).\nall(X, Y) :- all(X, Z), e(Z, Y).\n";

#[test]
fn a_climb_called_is_the_closure() {
    let called = [
        "up(A, X) :- int is type_of(A), e(A, X).\nup(A, X) :- int is type_of(A), up(A, Y), e(Y, X).\n",
        "up(A, X) :- int is type_of(A), e(A, X).\nup(A, X) :- int is type_of(A), odd(A, Y), e(Y, X).\nodd(A, X) :- int is type_of(A), up(A, X).\n",
    ];
    for (i, rules) in called.iter().enumerate() {
        for from in [900, 590] {
            let holed = format!("{}{CLOSURE}{rules}lost(X) :- all({from}, X), not up({from}, X).\nextra(X) :- up({from}, X), not all({from}, X).\n", if i == 0 { edges() } else { edges().replace("e(600, 300).", "") });
            assert_eq!(ask(&format!("lost{i}{from}"), &holed, "lost(X)"), "(empty)");
            assert_eq!(ask(&format!("extra{i}{from}"), &holed, "extra(X)"), "(empty)");
            assert_eq!(ask(&format!("same{i}{from}"), &holed, &format!("up({from}, X)")), ask(&format!("all{i}{from}"), &holed, &format!("all({from}, X)")));
        }
    }
    let twice = "e(1, 2). e(2, 3). e(3, 1). e(3, 4). e(7, 4).\nup(A, X) :- int is type_of(A), e(A, X).\nup(A, X) :- int is type_of(A), up(A, Y), up(Y, X).\n";
    assert_eq!(ask("twice", twice, "up(2, X)"), "X = 1\nX = 2\nX = 3\nX = 4");
}

#[test]
fn a_climb_is_drawn_from_its_roots() {
    let world = "site[fixpointplan](at, tree).
at[tree](f, \"a.js\", 2). at[tree](g, \"a.js\", 5). at[tree](h, \"b.js\", 7). at[tree](c1, \"a.js\", 6). at[tree](c2, \"b.js\", 8).
step(f, runs, c1, g). step(g, later, c2, h).
climb[code](\"f\", F, How, S, C) :- step(F, How, S, C).
from[code](\"f\", f).
tree_of[fixpointplan](climb, code, 1, 4, runs, stop, \"from[code]($1, F)\").
";
    assert_eq!(ask("tree", world, "climb[code](\"f\", F, How, S, C)"),
        "a.js:2  \n  a.js:6    <- 5  \n    b.js:8    [later]  <- 7  \n\nabove: 2 functions, 1 of them called by nothing the model knows");
}
