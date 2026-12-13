/// a module in a directory of its own (`net/mod.rs`)
pub fn ping(addr: &str) -> bool {
    std::net::TcpStream::connect(addr).is_ok()
}
