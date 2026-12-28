// An input tested or cleaned before its sink, and beside each check one that looks alike and lets the danger pass.
// ../trace.py gives DOTS a path that climbs, ROOTED an absolute one, DASH a text a program takes for a flag.
use std::env;
use std::fs;
use std::io::{Error, ErrorKind, Result};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

fn bad() -> Error {
    Error::new(ErrorKind::InvalidData, "outside")
}

pub fn clean_no_dots() {
    let p = env::var("DOTS").unwrap();
    if p.contains("..") {
        return;
    }
    let _ = fs::read(Path::new("tmp").join(format!("a{p}")));
}

// what is asked for is there, and so is the danger
pub fn tainted_wants_dots() {
    let p = env::var("DOTS").unwrap();
    if !p.contains("..") {
        return;
    }
    let _ = fs::read(&p);
}

// no `..` says nothing of an absolute path
pub fn tainted_no_dots_but_rooted() {
    let p = env::var("ROOTED").unwrap();
    if p.contains("..") {
        return;
    }
    let _ = fs::read(Path::new("tmp").join(p));
}

pub fn clean_all_normal() {
    let p = env::var("DOTS").unwrap();
    if Path::new(&p)
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
    {
        let _ = fs::read(&p);
    }
}

pub fn clean_any_parent() {
    let p = PathBuf::from(env::var("DOTS").unwrap());
    let climbs = p.components().any(|c| {
        c == Component::ParentDir || matches!(c, Component::RootDir | Component::Prefix(_))
    });
    if climbs {
        return;
    }
    let _ = fs::read(&p);
}

// the parent alone is turned away
pub fn tainted_any_parent_but_rooted() {
    let p = PathBuf::from(env::var("ROOTED").unwrap());
    if p.components().any(|c| matches!(c, Component::ParentDir)) {
        return;
    }
    let _ = fs::read(&p);
}

// one good part is enough for `any`
pub fn tainted_any_normal() {
    let p = PathBuf::from(env::var("DOTS").unwrap());
    if p.components().any(|c| matches!(c, Component::Normal(_))) {
        let _ = fs::read(&p);
    }
}

fn stays_under(name: &str) -> bool {
    Path::new(name).components().all(|c| match c {
        Component::Normal(_) | Component::CurDir => true,
        Component::ParentDir | Component::RootDir | Component::Prefix(_) => false,
    })
}

pub fn clean_judge() {
    let p = env::var("DOTS").unwrap();
    if !stays_under(&p) {
        return;
    }
    let _ = fs::read(p);
}

fn is_long(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    name.len() > 3
}

pub fn tainted_other_judge() {
    let p = env::var("DOTS").unwrap();
    if !is_long(&p) {
        return;
    }
    let _ = fs::read(p);
}

fn safe_join(base: &Path, name: &str) -> Result<PathBuf> {
    let mut out = base.to_path_buf();
    for c in Path::new(name).components() {
        match c {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            _ => return Err(bad()),
        }
    }
    Ok(out)
}

pub fn clean_built_of_names() {
    if let Ok(p) = safe_join(Path::new("tmp"), &env::var("DOTS").unwrap()) {
        let _ = fs::read(p);
    }
}

fn mend(name: &str) -> PathBuf {
    let mut out = PathBuf::new();
    for c in Path::new(name).components() {
        out.push(c);
    }
    out
}

pub fn tainted_built_of_parts() {
    let _ = fs::read(mend(&env::var("DOTS").unwrap()));
}

fn refuse(p: &Path) -> Result<()> {
    for c in p.components() {
        if matches!(c, Component::ParentDir) {
            return Err(bad());
        }
    }
    if p.is_absolute() {
        return Err(bad());
    }
    Ok(())
}

fn open_checked(p: &Path) -> Result<Vec<u8>> {
    refuse(p)?;
    fs::read(p)
}

pub fn clean_refused() {
    let _ = open_checked(Path::new(&env::var("DOTS").unwrap()));
}

fn open_unheard(p: &Path) -> Result<Vec<u8>> {
    let _ = refuse(p);
    fs::read(p)
}

// the check is made and its answer thrown away
pub fn tainted_unheard() {
    let _ = open_unheard(Path::new(&env::var("DOTS").unwrap()));
}

fn skips(p: &Path) -> Result<Vec<u8>> {
    for c in p.components() {
        match c {
            Component::ParentDir => continue,
            _ => {}
        }
    }
    fs::read(p)
}

pub fn tainted_passed_over() {
    let _ = skips(Path::new(&env::var("DOTS").unwrap()));
}

pub fn clean_file_name() {
    let p = PathBuf::from(env::var("DOTS").unwrap());
    if let Some(name) = p.parent().and_then(|d| d.file_name()) {
        let _ = fs::read(Path::new("tmp").join(name));
    }
}

pub fn clean_under_root() {
    let root = Path::new(".").canonicalize().unwrap();
    if let Ok(p) = root.join(env::var("DOTS").unwrap()).canonicalize() {
        if p.starts_with(&root) {
            let _ = fs::read(p);
        }
    }
}

// `tmp/../..` starts with `tmp`
pub fn tainted_starts_with() {
    let p = Path::new("tmp").join(env::var("DOTS").unwrap());
    if p.starts_with("tmp") {
        let _ = fs::read(p);
    }
}

pub fn clean_letters() {
    let p = env::var("DOTS").unwrap();
    if !p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return;
    }
    let _ = fs::read(p);
}

pub fn tainted_letters_and_slash() {
    let p = env::var("DOTS").unwrap();
    if !p
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '/' || c == '.')
    {
        return;
    }
    let _ = fs::read(p);
}

pub fn clean_segments() {
    let p = env::var("DOTS").unwrap();
    for seg in p.split('/') {
        if seg == ".." {
            return;
        }
    }
    let _ = fs::read(format!("tmp/{p}"));
}

pub fn clean_one_of() {
    let p = env::var("DOTS").unwrap();
    match p.as_str() {
        "a.txt" | "b.txt" => {
            let _ = fs::read(&p);
        }
        _ => {}
    }
}

pub fn clean_one_name() {
    let p = format!("{}.txt", env::var("DOTS").unwrap());
    let mut parts = Path::new(&p).components();
    let _ = match (parts.next(), parts.next()) {
        (Some(Component::Normal(_)), None) => fs::read(&p),
        _ => Err(bad()),
    };
}

// tested, then written anew
pub fn tainted_written_after() {
    let mut p = String::from("a");
    if p.contains("..") {
        return;
    }
    p = env::var("DOTS").unwrap();
    let _ = fs::read(p);
}

pub fn clean_after_dashes() {
    Command::new("echo")
        .arg("--")
        .arg(env::var("DASH").unwrap())
        .output()
        .unwrap();
}

pub fn clean_no_dash() {
    let a = env::var("DASH").unwrap();
    if a.starts_with('-') {
        return;
    }
    Command::new("echo").arg(a).output().unwrap();
}

pub fn tainted_flag() {
    Command::new("echo")
        .arg(env::var("DASH").unwrap())
        .arg("--")
        .output()
        .unwrap();
}

// no flag, and yet a shell reads it
pub fn tainted_shell_after_dash_check() {
    let a = env::var("NAME").unwrap();
    if a.starts_with('-') {
        return;
    }
    Command::new("sh")
        .arg("-c")
        .arg(format!("echo {a}"))
        .output()
        .unwrap();
}
