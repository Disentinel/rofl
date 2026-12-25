/// Two free ports, `p` and `p + 1`, for each of `n` processes, below those the system gives to connections: a process
/// that calls one of those before its owner listens may be given that very port to call from, is connected to itself,
/// and all the processes wait for ever.
pub fn ports(n: usize) -> Vec<u16> {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let free = |p: u16| std::net::TcpListener::bind(("127.0.0.1", p)).is_ok();
    std::iter::repeat_with(|| 12000 + ((std::process::id() * 64 + NEXT.fetch_add(2, Relaxed)) % 20000) as u16)
        .filter(|&p| free(p) && free(p + 1))
        .take(n)
        .collect()
}
