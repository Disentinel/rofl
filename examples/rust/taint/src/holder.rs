// a value kept in a field and used by a method
use std::process::Command;

pub struct Holder {
    cmd: String,
    label: String,
}

impl Holder {
    pub fn new(cmd: String, label: String) -> Holder {
        Holder { cmd, label }
    }

    pub fn exec(&self) {
        Command::new("echo").arg(&self.cmd).output().unwrap();
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}
