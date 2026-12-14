use alloc::string::String;
use std::fs;

pub struct Store {
    path: String,
}

impl Store {
    pub fn new(path: &str) -> Store {
        Store { path: String::from(path) }
    }

    pub fn save(&self, body: &str) {
        fs::write(&self.path, body).unwrap();
    }

    fn hidden(&self) {
        println!("{}", self.path);
    }
}

impl core::fmt::Display for Store {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.path)
    }
}

pub fn load(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_default()
}
