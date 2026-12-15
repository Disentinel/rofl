// into the argument of an effect, directly and through a callee
use std::fs;

pub fn remove(p: String) {
    fs::remove_file(p).unwrap();
}

pub fn clean(q: String) {
    remove(q)
}

pub fn backup(src: String, dst: String) {
    fs::copy(src, dst).unwrap();
}

pub fn save(path: &str, body: String) {
    fs::write(path, body).unwrap();
}

pub fn load(path: &str) -> String {
    fs::read_to_string(path).unwrap()
}
