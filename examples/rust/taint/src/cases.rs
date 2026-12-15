// Every pub fn tainted_* or clean_* is a case: ../trace.py runs it with each outside input marked.
use crate::helpers;
use crate::holder::Holder;
use std::env;
use std::ffi::CString;
use std::fs;
use std::io::{self, BufRead, Read};
use std::net::TcpStream;
use std::os::raw::c_char;
use std::process::Command;

extern "C" {
    fn zq_ffi(p: *const c_char);
}

pub fn tainted_env_exec() {
    let name = env::var("NAME").unwrap();
    Command::new("echo").arg(name).output().unwrap();
}

pub fn tainted_env_path() {
    let out = env::var("OUT").unwrap();
    fs::write(out, "x").unwrap();
}

pub fn tainted_env_delete() {
    let name = env::var("NAME").unwrap();
    let p = format!("tmp/{}", name);
    fs::remove_file(p).unwrap();
}

pub fn tainted_args_exec() {
    let a = env::args().nth(1).unwrap();
    Command::new("echo").args([a]).status().unwrap();
}

pub fn tainted_args_loop() {
    for a in env::args().skip(1) {
        let _ = fs::File::open(a);
    }
}

pub fn tainted_args_closure() {
    let names: Vec<String> = env::args().skip(1).map(|a| format!("{}-x", a)).collect();
    Command::new("echo").args(&names).output().unwrap();
}

pub fn tainted_stdin_shell() {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    Command::new("sh").arg("-c").arg(format!("echo {}", line.trim())).output().unwrap();
}

pub fn tainted_stdin_lines() {
    let line = io::stdin().lock().lines().next().unwrap().unwrap();
    let _ = fs::File::create(line);
}

pub fn tainted_file_exec() {
    let body = fs::read_to_string("input.txt").unwrap();
    Command::new("echo").arg(body.trim()).output().unwrap();
}

pub fn tainted_file_buffer() {
    let mut f = fs::File::open("input.txt").unwrap();
    let mut s = String::new();
    f.read_to_string(&mut s).unwrap();
    let _ = fs::create_dir(s.trim());
}

pub fn tainted_net_exec() {
    let mut st = TcpStream::connect("127.0.0.1:18431").unwrap();
    let mut buf = String::new();
    st.read_to_string(&mut buf).unwrap();
    Command::new("echo").arg(buf.trim()).output().unwrap();
}

pub fn tainted_env_request() {
    let addr = env::var("ADDR").unwrap();
    let _ = TcpStream::connect(addr);
}

pub fn tainted_helper() {
    let name = env::var("NAME").unwrap();
    let cmd = helpers::shout(&name);
    Command::new("echo").arg(cmd).output().unwrap();
}

pub fn tainted_helper_sink() {
    helpers::run(env::var("NAME").unwrap());
}

pub fn tainted_try() {
    let v = helpers::name().unwrap();
    fs::write(v, "x").unwrap();
}

pub fn tainted_field() {
    let h = Holder::new(env::var("NAME").unwrap(), "label".to_string());
    h.exec();
}

pub fn tainted_vec() {
    let mut v = Vec::new();
    v.push(env::var("NAME").unwrap());
    Command::new("echo").args(&v).output().unwrap();
}

pub fn tainted_builder() {
    let mut c = Command::new("echo");
    c.arg(env::var("NAME").unwrap());
    c.output().unwrap();
}

pub fn tainted_option() {
    let p = env::var("OUT").ok().unwrap_or_default();
    fs::write(p, "x").unwrap();
}

pub fn tainted_ffi() {
    let name = CString::new(env::var("NAME").unwrap()).unwrap();
    unsafe { zq_ffi(name.as_ptr()) }
}

pub fn clean_const() {
    Command::new("echo").arg("hello").output().unwrap();
}

pub fn clean_parse() {
    let n = env::var("NUM").unwrap().parse::<u32>().unwrap();
    Command::new("echo").arg(n.to_string()).output().unwrap();
}

pub fn clean_parse_typed() {
    let n: u64 = env::var("NUM").unwrap().trim().parse().unwrap();
    fs::write(format!("out{}", n), "x").unwrap();
}

pub fn clean_len() {
    let n = env::var("NAME").unwrap().len();
    Command::new("echo").arg(n.to_string()).output().unwrap();
}

pub fn clean_equals() {
    if env::var("NAME").unwrap() == "zqenvq" {
        Command::new("echo").arg("yes").output().unwrap();
    }
}

pub fn clean_other_arg() {
    let name = env::var("NAME").unwrap();
    let s = helpers::second(&name, "fixed");
    Command::new("echo").arg(s).output().unwrap();
}

pub fn clean_helper_drop() {
    let s = helpers::drop_it(env::var("NAME").unwrap());
    Command::new("echo").arg(s).output().unwrap();
}

pub fn clean_stdout() {
    println!("{}", env::var("NAME").unwrap());
}

pub fn clean_body() {
    fs::write("out.txt", env::var("NAME").unwrap()).unwrap();
}

pub fn clean_field_other() {
    let h = Holder::new("const".to_string(), env::var("NAME").unwrap());
    println!("{}", h.label());
}
