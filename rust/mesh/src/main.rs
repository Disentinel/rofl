//! `rofl-mesh [-w N] [--print REL]... FILE...`: the world of the files, evaluated by N workers.

mod eval;
mod plan;
mod store;
mod val;

use eval::{round_of, stratum_of, time, Msg, Worker};
use plan::{Piece, Program};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use timely::container::CapacityContainerBuilder;
use timely::dataflow::channels::pact::Exchange;
use timely::dataflow::operators::generic::operator::Operator;
use timely::dataflow::operators::{Capability, ConnectLoop, Feedback};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let mut workers = 1usize;
    let mut print: Vec<String> = Vec::new();
    let mut files = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-w" => workers = args.next().and_then(|n| n.parse().ok()).expect("-w N"),
            "--print" => print.push(args.next().expect("--print REL")),
            _ => files.push(a),
        }
    }
    let t0 = Instant::now();
    let texts: Vec<String> = files.iter().map(|f| std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{f}: {e}"))).collect();
    let mut chunks: Vec<&str> = Vec::new();
    for t in &texts {
        chunks.extend(rofl::rofl_parse::pieces(t, 1 << 18));
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let pieces: Vec<Mutex<Option<Piece>>> = chunks.iter().map(|_| Mutex::new(None)).collect();
    let threads = workers.max(std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)).min(chunks.len().max(1));
    let failed: Mutex<Option<String>> = Mutex::new(None);
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= chunks.len() {
                    break;
                }
                let mut h = rofl::term::Heap::default();
                let mut piece = Piece::default();
                let r = rofl::rofl_parse::parse(&mut h, chunks[i]).and_then(|cs| plan::read(&h, &cs, &mut piece));
                if let Err(e) = r {
                    *failed.lock().unwrap() = Some(e);
                }
                *pieces[i].lock().unwrap() = Some(piece);
            });
        }
    });
    if let Some(e) = failed.into_inner().unwrap() {
        eprintln!("refused: {e}");
        std::process::exit(2);
    }
    let pieces: Vec<Piece> = pieces.into_iter().map(|p| p.into_inner().unwrap().unwrap()).collect();
    let prog = match Program::build(&pieces) {
        Ok(p) => Arc::new(p),
        Err(e) => {
            eprintln!("refused: {e}");
            std::process::exit(2);
        }
    };
    eprintln!(
        "read: {:.2} s, {} relations, {} rules, {} plans, {} arrangements, {} layers",
        t0.elapsed().as_secs_f64(),
        prog.rels.len(),
        prog.rules.len(),
        prog.plans.len(),
        prog.arrs.len(),
        prog.strata
    );
    // the facts of each piece go to the worker that reads it
    let mut by_worker: Vec<Vec<(usize, Vec<u64>)>> = vec![Vec::new(); workers];
    for (i, p) in pieces.into_iter().enumerate() {
        for (name, (_, rows)) in p.facts {
            by_worker[i % workers].push((prog.rel_ix[&name], rows));
        }
    }
    let by_worker: Vec<Mutex<Vec<(usize, Vec<u64>)>>> = by_worker.into_iter().map(Mutex::new).collect();
    let by_worker = Arc::new(by_worker);
    let results: Arc<Mutex<Vec<Vec<u64>>>> = Arc::new(Mutex::new(vec![Vec::new(); prog.rels.len()]));
    let stats: Arc<Mutex<Vec<eval::Stats>>> = Arc::new(Mutex::new(Vec::new()));
    let t1 = Instant::now();
    let (prog2, results2, stats2) = (Arc::clone(&prog), Arc::clone(&results), Arc::clone(&stats));
    let shards2 = eval::shards(&prog, workers);
    timely::execute(timely::Config::process(workers), move |w| {
        let me = w.index();
        let peers = w.peers();
        let prog = Arc::clone(&prog2);
        let facts = std::mem::take(&mut *by_worker[me].lock().unwrap());
        let results = Arc::clone(&results2);
        let stats = Arc::clone(&stats2);
        let shards = Arc::clone(&shards2);
        w.dataflow::<u64, _, _>(move |scope| {
            let (handle, stream) = scope.feedback::<Vec<Msg>>(1);
            stream
                .unary_frontier::<CapacityContainerBuilder<Vec<Msg>>, _, _, _>(Exchange::new(|m: &Msg| m.to as u64), "rofl", move |cap0, _| {
                    let mut wk = Worker::new(me, peers, prog, shards);
                    let mut facts = Some(facts);
                    let mut layer: Option<Capability<u64>> = Some(cap0);
                    let mut held: BTreeMap<u64, (Capability<u64>, Vec<Vec<u64>>)> = BTreeMap::new();
                    // a round's inserts that came from others: held until this worker has put them in
                    let mut seal_caps: BTreeMap<u64, Capability<u64>> = BTreeMap::new();
                    // a round with new facts here: at hop 0 until put in, then at hop 1 until it starts
                    let mut news_caps: BTreeMap<u64, Capability<u64>> = BTreeMap::new();
                    move |(input, frontier), output| {
                        input.for_each(|cap, data| {
                            let Some(&t) = cap.least() else { return };
                            for m in data.drain(..) {
                                if Worker::is_inserts(&m.data) {
                                    wk.take_inserts(t, &m.data);
                                    seal_caps.entry(t).or_insert_with(|| cap.retain_least(0).unwrap());
                                } else {
                                    held.entry(t).or_insert_with(|| (cap.retain_least(0).unwrap(), Vec::new())).1.push(m.data);
                                }
                            }
                        });
                        let flush = |wk: &mut Worker, cap: &Capability<u64>, news_caps: &mut BTreeMap<u64, Capability<u64>>, output: &mut timely::dataflow::operators::generic::OutputBuilderSession<'_, u64, CapacityContainerBuilder<Vec<Msg>>>| {
                            let t = *cap.time();
                            {
                                let mut s = output.session(cap);
                                for (o, buf) in wk.cx.out_hop.iter_mut().enumerate() {
                                    if !buf.is_empty() {
                                        s.give(Msg { to: o as u32, data: std::mem::take(buf) });
                                    }
                                }
                            }
                            let nr = round_of(t) + 256;
                            if wk.cx.out_round.iter().any(|b| !b.is_empty()) {
                                let c = cap.delayed(&(nr - 1));
                                let mut s = output.session(&c);
                                for (o, buf) in wk.cx.out_round.iter_mut().enumerate() {
                                    if !buf.is_empty() {
                                        s.give(Msg { to: o as u32, data: std::mem::take(buf) });
                                    }
                                }
                            }
                            for &r in wk.cx.news.keys() {
                                if r >= nr && !news_caps.contains_key(&r) {
                                    news_caps.insert(r, cap.delayed(&r));
                                }
                            }
                        };
                        loop {
                            // messages are taken as they come: a partial solution or a fact is sent only after
                            // its round started everywhere
                            if let Some((&t, _)) = held.first_key_value() {
                                let (c, msgs) = held.remove(&t).unwrap();
                                for m in &msgs {
                                    wk.take(t, m);
                                }
                                flush(&mut wk, &c, &mut news_caps, output);
                                continue;
                            }
                            let f = frontier.frontier().first().copied().unwrap_or(u64::MAX);
                            // a round's rows are put in when every worker is past its hop 0
                            let next_seal = [seal_caps.keys().next(), news_caps.keys().find(|r| *r & 0xff == 0)].into_iter().flatten().min().copied();
                            if let Some(r) = next_seal {
                                if f > r {
                                    wk.seal_upto(r);
                                    seal_caps.remove(&r);
                                    if let Some(mut c) = news_caps.remove(&r) {
                                        c.downgrade(&(r + 1));
                                        news_caps.insert(r + 1, c);
                                    }
                                    continue;
                                }
                            }
                            // and starts when every worker has put them in
                            if let Some((&r1, _)) = news_caps.first_key_value() {
                                if r1 & 0xff == 1 && f > r1 {
                                    let c = news_caps.remove(&r1).unwrap();
                                    wk.fire(r1 - 1);
                                    flush(&mut wk, &c, &mut news_caps, output);
                                    continue;
                                }
                            }
                            // a layer starts when every worker is past the one below
                            if let Some(c) = &mut layer {
                                let s = stratum_of(*c.time());
                                if f >= *c.time() && news_caps.is_empty() && seal_caps.is_empty() {
                                    if s == wk.prog.strata as u64 {
                                        let mut res = results.lock().unwrap();
                                        for (r, set) in wk.cx.sets.iter().enumerate() {
                                            res[r].extend_from_slice(&set.rows);
                                            if set.w == 0 && set.n > 0 {
                                                res[r].push(u64::MAX);
                                            }
                                        }
                                        stats.lock().unwrap().push(wk.cx.stats.clone());
                                        layer = None;
                                        break;
                                    }
                                    if let Some(fs) = facts.take() {
                                        wk.load(&fs);
                                    }
                                    wk.start(s);
                                    let c2 = c.clone();
                                    flush(&mut wk, &c2, &mut news_caps, output);
                                    c.downgrade(&time(s + 1, 0, 0));
                                    continue;
                                }
                            }
                            break;
                        }
                    }
                })
                .connect_loop(handle);
        });
    })
    .unwrap();
    let wall = t1.elapsed().as_secs_f64();
    let stats = stats.lock().unwrap();
    let sum = |f: fn(&eval::Stats) -> u64| stats.iter().map(f).sum::<u64>();
    eprintln!(
        "evaluated: {:.2} s on {} workers; rounds {}, firings {}, facts {}, sent {}, probes {}, reads {}, seal {:.2} s",
        wall,
        workers,
        stats.iter().map(|s| s.rounds).max().unwrap_or(0),
        sum(|s| s.firings),
        sum(|s| s.derived),
        sum(|s| s.sent),
        sum(|s| s.probes),
        sum(|s| s.reads),
        sum(|s| s.seal_ns) as f64 / 1e9
    );
    let results = results.lock().unwrap();
    let d = val::dict();
    for (i, r) in prog.rels.iter().enumerate() {
        let rows = &results[i];
        let n = if r.arity == 0 { rows.len() } else { rows.len() / r.arity };
        let mut lines: Vec<String> = Vec::new();
        if r.arity == 0 {
            if n > 0 {
                lines.push(r.name.clone());
            }
        } else {
            for row in rows.chunks(r.arity) {
                let mut s = String::new();
                s.push_str(&r.name);
                s.push('(');
                for (j, v) in row.iter().enumerate() {
                    if j > 0 {
                        s.push_str(", ");
                    }
                    d.show(*v, &mut s);
                }
                s.push(')');
                lines.push(s);
            }
        }
        lines.sort();
        let h = lines.iter().fold(0u64, |h, l| val::mix(h, val::hash_row(0, &l.bytes().map(|b| b as u64).collect::<Vec<_>>())));
        println!("{}\t{}\t{:016x}", r.name, lines.len(), val::fin(h));
        if print.contains(&r.name) {
            for l in &lines {
                println!("{l}.");
            }
        }
    }
}
