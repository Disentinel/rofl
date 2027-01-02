// The way itself: a second name of a call, a folder's own links, a function handed on, a part of a value, and what
// carries nothing: the text of an error, a path only built beside. ../trace.py puts a link zqfileq into the folder links.
use std::env;
use std::fs::{self, OpenOptions};
use std::path::PathBuf;
use std::process::Command as Cmd;

pub fn tainted_link() {
    for e in fs::read_dir("links").unwrap() {
        let _ = fs::read(e.unwrap().path());
    }
}

pub fn clean_link() {
    for e in fs::read_dir("links").unwrap() {
        let p = e.unwrap().path();
        if p.is_symlink() {
            continue;
        }
        let _ = fs::read(p);
    }
}

pub fn clean_link_by_type() {
    for e in fs::read_dir("links").unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_file() {
            let _ = fs::read(e.path());
        }
    }
}

// what the link leads to is a file, too
pub fn tainted_link_followed() {
    for e in fs::read_dir("links").unwrap() {
        let p = e.unwrap().path();
        if p.is_file() {
            let _ = fs::read(p);
        }
    }
}

pub fn tainted_open_options() {
    let p = env::var("OUT").unwrap();
    let _ = OpenOptions::new().write(true).create(true).open(p);
}

pub fn tainted_other_name() {
    let _ = Cmd::new(env::var("NAME").unwrap()).output();
}

pub fn tainted_copy_to() {
    let _ = fs::copy("input.txt", env::var("OUT").unwrap());
}

fn under(name: String) -> PathBuf {
    PathBuf::from("tmp").join(name)
}

pub fn tainted_mapped() {
    if let Ok(p) = env::var("NAME").map(under) {
        let _ = fs::read(p);
    }
}

pub fn tainted_half() {
    let name = env::var("OUT").unwrap();
    let halves = name.split_once('.').unwrap();
    let _ = fs::read(halves.0);
}

fn find(name: &str) -> Result<String, String> {
    if name.is_empty() {
        return Ok("input.txt".to_string());
    }
    Err(format!("no {name}"))
}

pub fn clean_error_text() {
    match find(&env::var("NAME").unwrap()) {
        Ok(p) => drop(fs::read(p)),
        Err(e) => eprintln!("{e}"),
    }
}

pub fn clean_built_beside() {
    let base = PathBuf::from("tmp");
    println!("{}", base.join(env::var("NAME").unwrap()).display());
    let _ = fs::read(base.join("fixed"));
}

struct Desk {
    slip: String,
    label: String,
}

struct Tray {
    note: String,
    label: String,
}

// a field is filled from another field, and only what the first one held goes on
pub fn tainted_field_of_a_field() {
    let d = Desk { slip: env::var("NAME").unwrap(), label: "desk".to_string() };
    let t = Tray { note: d.slip, label: d.label };
    println!("{}", t.label);
    let _ = Cmd::new(t.note).output();
}

struct Shelf {
    slip: String,
    label: String,
}

struct Case {
    note: String,
    label: String,
}

pub fn clean_label_of_a_field() {
    let d = Shelf { slip: env::var("NAME").unwrap(), label: "shelf".to_string() };
    let t = Case { note: d.slip, label: d.label };
    println!("{}", t.note);
    let _ = fs::read(t.label);
}
