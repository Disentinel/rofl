fn probe(name: &str) {
    println!("{name}");
}

fn may_fail(x: usize) -> Result<usize, String> {
    if x > 3 {
        return Err("big".to_string());
    }
    Ok(x)
}

fn tried(x: usize) -> Result<usize, String> {
    probe("before_try");
    let y = may_fail(x)?;
    probe("after_try");
    Ok(y)
}

fn never() -> ! {
    panic!("never")
}

fn else_branch(n: usize) {
    let Some(_v) = (if n > 2 { Some(1) } else { None }) else {
        probe("let_else");
        return;
    };
    probe("after_let_else");
}

#[allow(unreachable_code)]
fn dead() {
    probe("live");
    return;
    probe("dead");
}

macro_rules! leave_if {
    ($c:expr) => {
        if $c {
            return Ok(0);
        }
    };
}

#[cfg(any())]
macro_rules! keep {
    ($e:expr) => {
        true || $e
    };
}
#[cfg(not(any()))]
macro_rules! keep {
    ($e:expr) => {
        $e
    };
}

fn on_one_line(x: usize) -> Result<usize, String> {
    let _ = (probe("before_mark"), may_fail(x)?, probe("beside_mark"));
    leave_if!(x > 2);
    probe("after_macro");
    Ok(x)
}

fn asserted(n: usize) {
    debug_assert!(probe("debug_only") == ());
    assert!(probe("asserted") == ());
    assert!(n > 0, "{:?}", probe("said_of_panic"));
    let _ = keep!(probe("unread") == ());
}

fn arms(n: usize) {
    match n {
        1 => {}
        _ if probe("arm_if") == () && n > 9 => {}
        _ => probe("no_arm_if"),
    }
    match n {
        _ if probe("first_if") == () => {}
        _ => {}
    }
    let _ = matches!(n, 7 if probe("matches_if") == ());
}

#[allow(dead_code)]
fn unused() {
    probe("unused");
}

struct Two {
    a: usize,
    b: usize,
}

fn filled(n: usize) -> Option<Two> {
    Some(Two { a: n.checked_sub(3)?, ..{ probe("rest_of_struct"); Two { a: 0, b: 0 } } })
}

fn main() {
    let n = std::env::args().count();
    probe("start");
    if n > 1 {
        probe("then");
    } else {
        probe("else");
    }
    match n {
        1 => probe("one"),
        _ => probe("many"),
    }
    let _a = n > 1 && {
        probe("and_rhs");
        true
    };
    let _o = n > 1 || {
        probe("or_rhs");
        false
    };
    for _ in 1..n {
        probe("loop_body");
    }
    while n > 5 {
        probe("while_body");
        break;
    }
    let f = || probe("closure_body");
    if n > 3 {
        f();
    }
    if let Some(_) = (if n > 1 { Some(n) } else { None }) {
        probe("if_let");
    }
    else_branch(n);
    dead();
    let _ = tried(n);
    let _ = on_one_line(n);
    asserted(n);
    arms(n);
    for i in 0..3 {
        if i == 1 {
            continue;
        }
        probe("after_continue");
    }
    probe("middle");
    let _ = filled(n);
    if n > 6 {
        never();
    }
    probe("after_never");
    if n > 5 {
        std::process::exit(0);
    }
    probe("after_exit");
    if n > 4 {
        return;
    }
    probe("end");
}
