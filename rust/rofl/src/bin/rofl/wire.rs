//! NODES THAT MEET OVER TIMELY's CHANNELS (`ROFL_STORE=tcp://HOST:PORT,HOST:PORT,...`, `ROFL_NODE=i/n/run`): node
//! `i` listens at the i-th address and the nodes push their pages and words to one another, where a store is a place
//! each polls. The engine's side is the store's (`Exchange`): a page given to a node is pushed to it and taken from
//! what came; a node's word for a phase goes to every other node, which keeps the last it heard.
use rofl::engine::dist::Exchange;
use std::collections::HashMap;
use std::sync::{mpsc, Arc, Mutex};
use timely::communication::{Bytesable, Pull, Push};

struct Msg {
    word: bool,
    from: u32,
    seq: u64,
    b: Vec<u8>,
}

impl Bytesable for Msg {
    fn from_bytes(bytes: timely::bytes::arc::Bytes) -> Self {
        let b = &bytes[..];
        Msg { word: b[0] == 1, from: u32::from_le_bytes(b[1..5].try_into().unwrap()), seq: u64::from_le_bytes(b[5..13].try_into().unwrap()), b: b[13..].to_vec() }
    }
    fn length_in_bytes(&self) -> usize {
        13 + self.b.len()
    }
    fn into_bytes<W: std::io::Write>(&self, w: &mut W) {
        w.write_all(&[self.word as u8]).unwrap();
        w.write_all(&self.from.to_le_bytes()).unwrap();
        w.write_all(&self.seq.to_le_bytes()).unwrap();
        w.write_all(&self.b).unwrap();
    }
}

/// What came: the pages by sender and number, the words by phase and sender.
#[derive(Default)]
struct Came {
    pages: HashMap<(u32, u64), Vec<u8>>,
    words: HashMap<(u64, u32), Vec<u8>>,
}

pub struct Wire {
    me: u32,
    n: u32,
    out: Mutex<Option<mpsc::Sender<(Option<u32>, Msg)>>>,
    came: Arc<Mutex<Came>>,
    guards: Mutex<Option<timely::communication::WorkerGuards<()>>>,
}

/// The phase of a node's last word, that it is done.
const BYE: u64 = u64::MAX;

impl Wire {
    /// Node `me` of the nodes at `addresses`, connected to all of them (each waits for the others to listen).
    pub fn connect(me: u32, addresses: Vec<String>) -> Result<Wire, String> {
        let (out, gives) = mpsc::channel::<(Option<u32>, Msg)>();
        let gives = Mutex::new(Some(gives));
        let came: Arc<Mutex<Came>> = Arc::default();
        let into = came.clone();
        let n = addresses.len() as u32;
        let communication = timely::CommunicationConfig::Cluster { threads: 1, process: me as usize, addresses, report: false, zerocopy: false };
        let config = timely::Config { communication, worker: timely::WorkerConfig::default() };
        // (timely says on stdout how many have connected: stdout is the answer's, so it goes to stderr meanwhile)
        // SAFETY: descriptors 1 and 2 are this process's own, and 1 is put back as it was.
        let saved = unsafe { libc::dup(1) };
        unsafe { libc::dup2(2, 1) };
        let guards = timely::execute(config, move |w| {
            let gives = gives.lock().unwrap().take().unwrap();
            let id = w.new_identifier();
            let (mut to, mut from) = w.allocate::<Msg>(id, std::rc::Rc::from([id]));
            loop {
                let mut busy = false;
                while let Some(m) = from.recv() {
                    busy = true;
                    let mut c = into.lock().unwrap();
                    if m.word {
                        c.words.insert((m.seq, m.from), m.b);
                    } else {
                        c.pages.insert((m.from, m.seq), m.b);
                    }
                }
                let mut sent = false;
                loop {
                    match gives.try_recv() {
                        Ok((Some(j), m)) => to[j as usize].send(m),
                        Ok((None, m)) => {
                            for (_, p) in to.iter_mut().enumerate().filter(|(j, _)| *j != me as usize) {
                                p.send(Msg { word: m.word, from: m.from, seq: m.seq, b: m.b.clone() });
                            }
                        }
                        Err(mpsc::TryRecvError::Empty) => break,
                        Err(mpsc::TryRecvError::Disconnected) => {
                            to.iter_mut().for_each(|p| p.done());
                            w.step();
                            return;
                        }
                    }
                    sent = true;
                }
                if sent {
                    to.iter_mut().for_each(|p| p.done());
                }
                w.step_or_park(Some(std::time::Duration::from_micros(if busy || sent { 0 } else { 200 })));
            }
        });
        use std::io::Write;
        let _ = std::io::stdout().flush();
        // SAFETY: as above.
        unsafe {
            libc::dup2(saved, 1);
            libc::close(saved);
        }
        Ok(Wire { me, n, out: Mutex::new(Some(out)), came, guards: Mutex::new(Some(guards?)) })
    }
}

/// `run/RUN/m/PHASE/NODE` (a word) or `run/RUN/FROM/TO/SEQ` (a page).
fn parse(key: &str) -> Option<(bool, u64, u64, u64)> {
    let p: Vec<&str> = key.split('/').collect();
    match p[..] {
        ["run", _, "m", phase, node] => Some((true, phase.parse().ok()?, node.parse().ok()?, 0)),
        ["run", _, from, to, seq] => Some((false, from.parse().ok()?, to.parse().ok()?, seq.parse().ok()?)),
        _ => None,
    }
}

impl Exchange for Wire {
    fn put(&self, key: &str, bytes: &[u8]) -> Result<(), String> {
        let bad = || format!("{key}: no page or word of a node");
        let (word, a, b, seq) = parse(key).ok_or_else(bad)?;
        let m = |seq| Msg { word, from: self.me, seq, b: bytes.to_vec() };
        let out = self.out.lock().unwrap();
        let out = out.as_ref().ok_or("the nodes' channels are closed")?;
        let sent = if word { out.send((None, m(a))) } else { out.send((Some(b as u32), m(seq))) };
        sent.map_err(|_| "the nodes' channels are gone".to_string())
    }

    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, String> {
        let (word, a, b, seq) = parse(key).ok_or_else(|| format!("{key}: no page or word of a node"))?;
        let mut c = self.came.lock().unwrap();
        Ok(if word { c.words.get(&(a, b as u32)).cloned() } else { c.pages.remove(&(a as u32, seq)) })
    }

    fn close(&self) {
        let Some(out) = self.out.lock().unwrap().take() else { return };
        let _ = out.send((None, Msg { word: true, from: self.me, seq: BYE, b: Vec::new() }));
        let t = std::time::Instant::now();
        while (0..self.n).filter(|&j| j != self.me).any(|j| !self.came.lock().unwrap().words.contains_key(&(BYE, j))) {
            if t.elapsed() > std::time::Duration::from_secs(60) {
                eprintln!("node {}: not every node said it was done within a minute; its channels are closed anyway", self.me);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        drop(out);
        if let Some(g) = self.guards.lock().unwrap().take() {
            drop(g);
        }
    }
}
