//! ONE WORKER'S TURN ON THE STREAM: what came for it held until its round, its rounds sealed and fired as the others are
//! past them, what they send given out. What a layer or a change does above its rounds is the caller's (`main` runs a
//! world from its first facts, `warm` a change to one held).

use super::eval::{self, epoch_of, round_of, stratum_of, Msg, Worker};
use super::val;
use std::collections::{BTreeMap, VecDeque};
use timely::container::CapacityContainerBuilder;
use timely::dataflow::operators::generic::OutputBuilderSession;
use timely::dataflow::operators::{Capability, InputCapability};

pub type Out<'a> = OutputBuilderSession<'a, u64, CapacityContainerBuilder<Vec<Msg>>>;

pub struct Pump {
    wk: Worker,
    held: BTreeMap<u64, (Capability<u64>, VecDeque<(Vec<u64>, usize)>)>,
    /// a round's inserts that came from others: held until this worker has put them in
    seal_caps: BTreeMap<u64, Capability<u64>>,
    /// a round with new facts here: at hop 0 until put in, then at hop 1 until it starts
    news_caps: BTreeMap<u64, Capability<u64>>,
}

/// How a worker's rounds went: all it had is done, or it stopped to send and is to be woken.
pub enum Went {
    Rest,
    Later,
}

impl std::ops::Deref for Pump {
    type Target = Worker;
    fn deref(&self) -> &Worker {
        &self.wk
    }
}

impl std::ops::DerefMut for Pump {
    fn deref_mut(&mut self) -> &mut Worker {
        &mut self.wk
    }
}

impl Pump {
    pub fn new(wk: Worker) -> Pump {
        Pump { wk, held: BTreeMap::new(), seal_caps: BTreeMap::new(), news_caps: BTreeMap::new() }
    }

    pub fn came(&mut self, cap: InputCapability<u64>, data: &mut Vec<Msg>) {
        let Some(&t) = cap.least() else { return };
        for m in data.drain(..) {
            if Worker::is_told(&m.data) {
                val::dict().define_from(&m.data[1..], Worker::told_by(&m.data));
                continue;
            }
            if Worker::is_inserts(&m.data) {
                self.wk.take_inserts(t, m.data);
                self.seal_caps.entry(t).or_insert_with(|| cap.retain_least(0).unwrap());
            } else {
                // what waits for its round is held as a column: past the wall, on disk
                let data = if m.data.len() >= 1 << 13 && crate::engine::DATA_ON_DISK.load(std::sync::atomic::Ordering::Relaxed) { crate::arena::appended(|| m.data.to_vec()) } else { m.data };
                self.held.entry(t).or_insert_with(|| (cap.retain_least(0).unwrap(), Default::default())).1.push_back((data, 0));
            }
        }
    }

    pub fn flush(&mut self, cap: &Capability<u64>, output: &mut Out) {
        let (wk, news_caps) = (&mut self.wk, &mut self.news_caps);
        let t = *cap.time();
        {
            let mut s = output.session(cap);
            for o in 0..wk.cx.out_hop.len() {
                if !wk.cx.out_hop[o].is_empty() {
                    if let Some(d) = wk.told(o) {
                        s.give(Msg { to: o as u32, data: d });
                    }
                    s.give(Msg { to: o as u32, data: std::mem::take(&mut wk.cx.out_hop[o]) });
                }
            }
        }
        let nr = round_of(t) + 256;
        // a layer of the data runs its rounds below the next one's cells
        if wk.prog.ds_at(stratum_of(t)) && epoch_of(t) == 0 && wk.cx.news.keys().any(|r| stratum_of(*r) == stratum_of(t) && (*r >> 8 & 0xffff_ffff) >> eval::DS_BITS != (t >> 8 & 0xffff_ffff) >> eval::DS_BITS) {
            super::quit(70, format!("a layer of the data ran past {} rounds", 1u64 << eval::DS_BITS));
        }
        if wk.cx.out_round.iter().any(|b| !b.is_empty()) {
            let c = cap.delayed(&(nr - 1));
            let mut s = output.session(&c);
            for o in 0..wk.cx.out_round.len() {
                if !wk.cx.out_round[o].is_empty() {
                    if let Some(d) = wk.told(o) {
                        s.give(Msg { to: o as u32, data: d });
                    }
                    s.give(Msg { to: o as u32, data: std::mem::take(&mut wk.cx.out_round[o]) });
                }
            }
        }
        for &r in wk.cx.news.keys() {
            if r >= nr && !news_caps.contains_key(&r) {
                news_caps.insert(r, cap.delayed(&r));
            }
        }
    }

    /// Every round it can run while the others are at `f`.
    pub fn rounds(&mut self, f: u64, output: &mut Out) -> Went {
        loop {
            // messages are taken as they come: a partial solution or a fact is sent only after its round started everywhere
            if let Some((&t, _)) = self.held.first_key_value() {
                let e = self.held.get_mut(&t).unwrap();
                let (m, at) = e.1.front_mut().unwrap();
                *at = self.wk.take(t, m, *at);
                let more = *at < m.len();
                if !more {
                    e.1.pop_front();
                }
                let c = if e.1.is_empty() { self.held.remove(&t).unwrap().0 } else { e.0.clone() };
                self.flush(&c, output);
                if more {
                    return Went::Later;
                }
                continue;
            }
            // a round's rows are put in when every worker is past its hop 0
            let next_seal = [self.seal_caps.keys().next(), self.news_caps.keys().find(|r| *r & 0xff == 0)].into_iter().flatten().min().copied();
            if let Some(r) = next_seal.filter(|&r| f > r) {
                self.wk.seal_upto(r);
                self.seal_caps.remove(&r);
                if let Some(mut c) = self.news_caps.remove(&r) {
                    c.downgrade(&(r + 1));
                    self.news_caps.insert(r + 1, c);
                }
                continue;
            }
            // and starts when every worker has put them in
            if let Some(&r1) = self.news_caps.keys().next().filter(|&&r| r & 0xff == 1 && f > r) {
                let c = self.news_caps.remove(&r1).unwrap();
                let more = self.wk.fire(r1 - 1);
                self.flush(&c, output);
                if more {
                    self.news_caps.insert(r1, c);
                    return Went::Later;
                }
                continue;
            }
            return Went::Rest;
        }
    }

    /// What it waits with, for a run that stands still.
    pub fn said(&self) -> String {
        format!(
            "held={:?} seal_caps={:x?} news_caps={:x?} news={:x?} inserts={:x?}",
            self.held.keys().map(|k| format!("{k:x}")).collect::<Vec<_>>(),
            self.seal_caps.keys().collect::<Vec<_>>(),
            self.news_caps.keys().collect::<Vec<_>>(),
            self.wk.cx.news.iter().map(|(k, v)| (*k, v.len())).collect::<Vec<_>>(),
            self.wk.cx.inserts.iter().map(|(k, v)| (*k, v.len())).collect::<Vec<_>>()
        )
    }
}
