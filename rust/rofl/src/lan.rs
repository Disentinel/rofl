//! THE NODES OF ONE WORLD FIND EACH OTHER IN THE LOCAL NETWORK (`ROFL_STORE=lan`, `ROFL_NODE=i/n/run` or `*/n/run`):
//! instead of a list of addresses, each node says on UDP broadcast, port `PORT`, "the node of key K of run R, one of
//! n, each of w workers, listens at port P", signed by K, and answers what comes to that port from a node of the same run with the same
//! words straight to the node that said it, so that a node whose broadcasts are not delivered to it (a phone with its
//! screen off) still hears the others.
//! `ROFL_STORE=lan:HOST,...` says the same also straight to those hosts, for nodes in other networks that a router
//! between them keeps broadcasts from (a node behind a NAT names the other side; the answer comes back through it).
//! Once it has heard n nodes of the run, the list is theirs, in the order of their numbers, or of their keys where
//! every node said `*`. The key is the node's Ed25519 key, made once and kept (`node_key`); the address of a node is
//! where its words came from. What another node says of another run is not heard; two keys for one number, another n
//! for the same run, or a node with a number beside one without are refused, loudly.
use ring::signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519};
use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub const PORT: u16 = 21066;
const TAG: &str = "rofl-lan 2";

struct Heard {
    key: String,
    i: Option<usize>,
    at: SocketAddr,
}

/// The addresses of the `n` nodes of `run`, this node's own as `0.0.0.0:port` (where it listens), and its number.
pub fn find(me: Option<usize>, n: usize, threads: usize, run: &str, seeds: &[String], wait: Duration) -> Result<(usize, Vec<String>), String> {
    let key = node_key()?;
    let mine = hex(key.public_key().as_ref());
    let port = free_port()?;
    let words = {
        let said = format!("{TAG} {run} {n} {threads} {} {port} {mine}", me.map_or("*".to_string(), |i| i.to_string()));
        format!("{said} {}", hex(key.sign(said.as_bytes()).as_ref()))
    };
    let hear = socket(PORT)?;
    let say = socket(0)?;
    let mut to: Vec<SocketAddr> = vec![(Ipv4Addr::BROADCAST, PORT).into()];
    for s in seeds {
        let at = if s.contains(':') { s.clone() } else { format!("{s}:{PORT}") };
        to.extend(std::net::ToSocketAddrs::to_socket_addrs(&at).map_err(|e| format!("ROFL_STORE=lan:{s}: {e}"))?.filter(SocketAddr::is_ipv4));
    }
    let (tx, rx) = mpsc::channel();
    let (run, mine2) = (run.to_string(), mine.clone());
    // the node goes on saying and answering after it found the others, so that those that are later find it too
    std::thread::spawn(move || {
        let end = Instant::now() + wait;
        let mut heard: BTreeMap<String, Heard> = BTreeMap::new();
        let mut told = false;
        let mut last = Instant::now() - Duration::from_secs(1);
        let mut buf = [0u8; 512];
        while Instant::now() < end {
            if last.elapsed() >= Duration::from_millis(500) {
                for at in &to {
                    let _ = say.send_to(words.as_bytes(), at);
                }
                last = Instant::now();
            }
            for (asked, s) in [(true, &hear), (false, &say)] {
                let Ok((len, from)) = s.recv_from(&mut buf) else { continue };
                let Some(h) = read(&buf[..len], from, &run, n, threads) else { continue };
                let h = match h {
                    Ok(h) => h,
                    Err(e) => {
                        let _ = tx.send(Err(e));
                        return;
                    }
                };
                if h.key == mine2 {
                    continue;
                }
                // what came to the port is answered straight to where it was said from, from the port it came to, so that
                // a firewall or a NAT on the way takes the answer for a reply; an answer is not answered
                if asked {
                    let _ = hear.send_to(words.as_bytes(), from);
                }
                heard.insert(h.key.clone(), h);
            }
            if !told && heard.len() + 1 == n {
                told = true;
                let _ = tx.send(order(me, &mine, port, &heard));
            }
        }
    });
    match rx.recv_timeout(wait) {
        Ok(r) => r,
        Err(_) => Err(format!("ROFL_STORE=lan: this node did not hear all {n} nodes of its run on UDP port {PORT} in {} s (ROFL_NODE_WAIT)", wait.as_secs())),
    }
}

/// The nodes heard and this one, in the order of their numbers, or of their keys where none has one.
fn order(me: Option<usize>, mine: &str, port: u16, heard: &BTreeMap<String, Heard>) -> Result<(usize, Vec<String>), String> {
    let n = heard.len() + 1;
    let mut all: Vec<(Option<usize>, &str, String)> = heard.values().map(|h| (h.i, h.key.as_str(), h.at.to_string())).collect();
    all.push((me, mine, format!("0.0.0.0:{port}")));
    if all.iter().any(|a| a.0.is_some()) != all.iter().all(|a| a.0.is_some()) {
        return Err("ROFL_STORE=lan: some nodes of the run said their number and some `*`: say it on all or on none".into());
    }
    all.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(b.1)));
    if me.is_some() && all.iter().enumerate().any(|(k, a)| a.0 != Some(k)) {
        return Err(format!("ROFL_STORE=lan: the numbers of the {n} nodes heard are {:?}, not 0 to {}", all.iter().map(|a| a.0.unwrap()).collect::<Vec<_>>(), n - 1));
    }
    let i = all.iter().position(|a| a.1 == mine).unwrap();
    eprintln!("lan: node {i} of {n}: {}", all.iter().map(|a| format!("{} {}", &a.1[..8], a.2)).collect::<Vec<_>>().join(", "));
    // the channels: a node connects to each node numbered below it, and the nodes above connect to it
    for (j, a) in all.iter().enumerate().take(i) {
        eprintln!("lan: node {i} connects to node {j} at {}", a.2);
    }
    if i + 1 < n {
        eprintln!("lan: node {i} waits at port {port} for nodes {} to {}", i + 1, n - 1);
    }
    Ok((i, all.into_iter().map(|a| a.2).collect()))
}

/// What a node said, if it is of this run and signed by its key; Err where it is of this run and cannot be.
fn read(b: &[u8], from: SocketAddr, run: &str, n: usize, threads: usize) -> Option<Result<Heard, String>> {
    let text = std::str::from_utf8(b).ok()?;
    let rest = text.strip_prefix(TAG)?.strip_prefix(' ')?;
    let p: Vec<&str> = rest.split(' ').collect();
    let [r, k, w, i, port, key, sig] = p[..] else { return None };
    if r != run {
        return None;
    }
    let said = &text[..text.len() - sig.len() - 1];
    UnparsedPublicKey::new(&ED25519, unhex(key)?).verify(said.as_bytes(), &unhex(sig)?).ok()?;
    if k.parse::<usize>().ok() != Some(n) {
        return Some(Err(format!("ROFL_STORE=lan: a node at {} says run {run} has {k} nodes, and this one {n}", from.ip())));
    }
    // every process of a world runs as many workers: the channels number them alike on every side
    if w.parse::<usize>().ok() != Some(threads) {
        return Some(Err(format!("ROFL_STORE=lan: the node at {} runs {w} workers and this one {threads}; give every node of the run the same -w", from.ip())));
    }
    let i = if i == "*" { None } else { Some(i.parse().ok()?) };
    Some(Ok(Heard { key: key.to_string(), i, at: SocketAddr::new(from.ip(), port.parse().ok()?) }))
}

/// A UDP socket at `port` of every address (0: any), several on one machine at the same port, that may broadcast.
fn socket(port: u16) -> Result<UdpSocket, String> {
    use socket2::{Domain, Protocol, Socket, Type};
    let bad = |e: std::io::Error| format!("ROFL_STORE=lan: UDP port {port}: {e}");
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).map_err(bad)?;
    s.set_reuse_address(true).map_err(bad)?;
    #[cfg(all(unix, not(target_os = "linux")))]
    s.set_reuse_port(true).map_err(bad)?;
    s.set_broadcast(true).map_err(bad)?;
    s.bind(&SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)).into()).map_err(bad)?;
    let s: UdpSocket = s.into();
    s.set_read_timeout(Some(Duration::from_millis(50))).map_err(bad)?;
    Ok(s)
}

/// A port `p` with `p + 1` free beside it: the world's channels and where the first node gathers the answer.
fn free_port() -> Result<u16, String> {
    for _ in 0..100 {
        let l = std::net::TcpListener::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
        let p = l.local_addr().map_err(|e| e.to_string())?.port();
        if p < u16::MAX && std::net::TcpListener::bind(("0.0.0.0", p + 1)).is_ok() {
            return Ok(p);
        }
    }
    Err("ROFL_STORE=lan: no two free ports side by side".into())
}

/// This machine's node key, made at the first run and kept in rofl/node.key of the user's config.
fn node_key() -> Result<Ed25519KeyPair, String> {
    let dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(|h| std::path::PathBuf::from(h).join(".config")))
        .ok_or("ROFL_STORE=lan: no HOME to keep the node's key in")?
        .join("rofl");
    key_in(&dir)
}

fn key_in(dir: &std::path::Path) -> Result<Ed25519KeyPair, String> {
    let f = dir.join("node.key");
    match std::fs::read(&f) {
        Ok(b) => return Ed25519KeyPair::from_pkcs8(&b).map_err(|_| format!("{}: not a node key; delete it to make another", f.display())),
        // a key that is there and does not read stays: the nodes that know this one know it by that key
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{}: {e}", f.display())),
        Err(_) => {}
    }
    let b = Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).map_err(|_| "no randomness for a node key")?;
    std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&f, b.as_ref())).map_err(|e| format!("{}: {e}", f.display()))?;
    Ed25519KeyPair::from_pkcs8(b.as_ref()).map_err(|_| "a node key just made does not read".into())
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    (0..s.len()).step_by(2).map(|i| s.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok())).collect()
}

#[cfg(test)]
mod tests {
    /// A key that is there and does not read is an error, and stays: a directory in its place reads as no file does.
    #[test]
    fn an_unread_node_key_is_not_made_anew() {
        let d = std::env::temp_dir().join(format!("rofl_node_key_{}", std::process::id()));
        super::key_in(&d).unwrap();
        let made = std::fs::read(d.join("node.key")).unwrap();
        super::key_in(&d).unwrap();
        assert_eq!(std::fs::read(d.join("node.key")).unwrap(), made);
        std::fs::remove_file(d.join("node.key")).unwrap();
        std::fs::create_dir(d.join("node.key")).unwrap();
        assert!(super::key_in(&d).unwrap_err().contains("node.key"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
