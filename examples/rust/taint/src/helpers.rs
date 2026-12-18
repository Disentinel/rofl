// functions the cases call: one hands its parameter on, one runs it, one drops it
use std::process::Command;

pub fn shout(s: &str) -> String {
    format!("{}!", s)
}

pub fn run(cmd: String) {
    Command::new("echo").arg(cmd).output().unwrap();
}

pub fn second(_first: &str, second: &str) -> String {
    second.to_string()
}

pub fn drop_it(_s: String) -> String {
    "fixed".to_string()
}

pub fn name() -> Result<String, std::env::VarError> {
    let v = std::env::var("NAME")?;
    Ok(v)
}
