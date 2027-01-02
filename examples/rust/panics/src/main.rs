// Where the text itself says that an index, a division or a call of the library cannot panic (`never`), and places that look
// alike and do (`may`): every one of those is run here into its panic. `cargo run` prints the lines, seen.rofl.
use std::panic::{catch_unwind, set_hook, UnwindSafe};

#[allow(unused_must_use, clippy::all)]
mod widths {
    pub const NOW: usize = 2;
    pub const ALL: [u8; 3] = [1, 2, 3];
}
mod never {
    use std::collections::HashSet;
    const N: usize = 0x10;
    const DAY: u32 = 24 * 60;
    static TABLE: [u8; 256] = [0; 256];
    pub struct Code {
        table: [u8; 64],
        head: [u8; 8],
    }
    impl Code {
        pub fn new() -> Code {
            Code {
                table: [0; 64],
                head: [0; 8],
            }
        }
        fn table(&self) -> &[u8; 64] {
            &self.table
        }
        pub fn one(&self, x: u64) -> u8 {
            const LOW: u64 = 0x3F;
            let table = self.table();
            table[((x >> 5) & LOW) as usize] + self.head[3]
        }
    }
    pub fn arrays(four: &[u8; 4], b: u8, n: u32) -> u8 {
        let mut own = [0u8; N];
        let mut i = 0;
        while i < 8 {
            own[i] = b;
            i += 1;
        }
        for i in 0..4 {
            own[i] = four[i];
        }
        let bytes = n.to_le_bytes();
        TABLE[b as usize]
            + own[usize::from(b & 0x0f)]
            + four[(b >> 6) as usize]
            + four[n as usize % 4]
            + bytes[3]
            + own[..4].len() as u8
    }
    pub fn guarded(q: &[u8]) -> u32 {
        let mut sum = q[..].len() as u32;
        for i in 0..q.len() {
            sum += u32::from(q[i]);
        }
        for i in (0..q.len()).rev() {
            sum += u32::from(q[i]);
        }
        for (i, _) in q.iter().enumerate() {
            sum += u32::from(q[i]);
        }
        if 3 < q.len() && q[3] > 1 {
            sum += u32::from(q[2]);
        }
        match q.len() {
            3 => sum += u32::from(q[2]),
            _ => {}
        }
        let n = q.len();
        let mut j = 0;
        while j < n && q[j] != 9 {
            j += 1;
        }
        j = 0;
        while j + 1 < q.len() {
            sum += u32::from(q[j] + q[j + 1]);
            j += 1;
        }
        sum
    }
    pub fn text(text: &str) -> usize {
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'>' => return i,
                _ => i += 1,
            }
        }
        i
    }
    pub fn left_early(q: &[u8], mut i: usize) -> u8 {
        if q.is_empty() {
            return 0;
        }
        let last = q[0] + q[q.len() - 1];
        if i >= q.len() {
            return last;
        }
        let here = q[i] + q[i + 1..].len() as u8;
        i += 1;
        here + i as u8 + q[q.len()..].len() as u8
    }
    pub fn asserted(q: &mut [u8]) {
        assert!(q.len() >= 4);
        q[0] = 1;
        q[3] = 2;
    }
    pub fn cut(q: &[u8]) -> u8 {
        let mut sum = 0;
        for eight in q.chunks_exact(8) {
            sum += eight[7];
        }
        sum
    }
    pub fn divided(n: u32, by: u32) -> u32 {
        if by != 0 {
            return n / by;
        }
        n / DAY + n % 7
    }
    pub fn a_set(mut seen: HashSet<u32>) -> bool {
        seen.insert(3)
    }

    pub struct Row {
        pub name: String,
        pub args: Vec<u32>,
    }
    pub struct Table {
        pub rows: Vec<Row>,
        pub used: usize,
    }
    impl Table {
        pub fn one_row(&mut self, r: usize) -> usize {
            if self.rows.get(r).is_none() {
                return 0;
            }
            if let Some(row) = self.rows.get(r) {
                self.used += row.args.len();
                return self.rows[r].name.len() + self.rows[r].args.len();
            }
            0
        }
        pub fn every_row(&self) -> usize {
            (0..self.rows.len()).filter(|&r| self.rows[r].args.is_empty()).count()
        }
    }
    pub fn once_there(seen: &mut Vec<u8>, x: usize) -> u8 {
        let was = seen.get(x).copied();
        if let Some(y) = seen.get(x) {
            let y = *y;
            seen.push(y);
            seen[x] += 1;
            return seen[x];
        }
        was.unwrap_or(0)
    }
    pub fn skips_on(lines: &[&str]) -> usize {
        let (mut i, mut n) = (0, 0);
        while i < lines.len() {
            if lines[i].is_empty() {
                i += 1;
                continue;
            }
            n += lines[i].len();
            i += 1;
        }
        n
    }
    pub fn made_so_long(n: usize) -> usize {
        let mut start = vec![0usize; n + 1];
        for i in 0..n {
            start[i + 1] += start[i] + 1;
        }
        start.len()
    }
    pub fn by_four(q: &[u8]) -> Vec<[u8; 2]> {
        q.chunks_exact(4).map(|x| [x[0], x[3]]).collect()
    }
    pub fn all_alike(q: &[u8]) -> bool {
        q.iter().all(|x| *x == q[0])
    }
    pub fn head_and_rest(q: &[u8]) -> Option<(u8, Vec<u8>)> {
        Some((*q.first()?, q[1..].to_vec()))
    }
    pub fn all_but(q: &[u8], k: usize) -> usize {
        if k < q.len() {
            return q[..q.len() - k].len();
        }
        q[..q.len().saturating_sub(1)].len()
    }
    fn want(actual: usize, wanted: usize) -> Result<(), String> {
        if actual == wanted {
            Ok(())
        } else {
            Err(format!("{actual}"))
        }
    }
    fn least(q: &[u8]) -> Result<u8, String> {
        if q.len() < 3 {
            return Err("short".into());
        }
        Ok(q[2])
    }
    pub fn asked_first(q: &[u8]) -> Result<u8, String> {
        want(q.len(), 2)?;
        Ok(q[0] ^ q[1])
    }
    pub fn asked_whole(q: &[u8]) -> Result<u8, String> {
        least(q)?;
        Ok(q[2])
    }
    pub fn no_more_than(q: &[u8], k: usize) -> usize {
        q[..k.min(q.len())].len() + q[q.len().min(k)..].len()
    }
    pub fn as_many(q: &[u8]) -> Vec<u8> {
        let mut to = vec![0u8; q.len()];
        for i in 0..q.len() {
            to[i] = q[i];
        }
        to
    }
    pub fn but_the_last(q: &[u8]) -> usize {
        if q.is_empty() {
            return 0;
        }
        q[..q.len() - 1].len()
    }
    pub fn cuts(q: &[u8], a: usize, b: usize) -> Option<usize> {
        q.get(4)?;
        q.get(b)?;
        let n = q[1..3].len() + q[..0].len() + q[1..2].len();
        if a > b {
            return None;
        }
        Some(n + q[..b].len())
    }
    pub fn both_ends(q: &[u8], b: usize) -> usize {
        if b >= q.len() {
            return 0;
        }
        q[b..b + 1].len() + q[b..b + 1].len() + (q)[b] as usize
    }
    pub fn each_beside(q: &[u8]) -> Vec<u8> {
        q.iter().enumerate().map(|(i, x)| x ^ q[i]).collect()
    }
    pub fn those_of(q: &[u8]) -> Vec<usize> {
        (0..q.len()).rev().filter(|&i| q[i] > 1).collect()
    }
    pub fn in_a_closure(q: &[u8], r: &[u8]) -> Vec<u8> {
        if q.len() == 2 {
            return r.iter().map(|x| x ^ q[0] ^ q[1]).collect();
        }
        Vec::new()
    }
    pub fn one_back(b: &[u8]) -> usize {
        let mut n = 0;
        for i in 0..b.len() {
            if b[i] == b'n' && (i == 0 || b[i - 1] != b'_') {
                n += 1;
            }
        }
        let k = b.len();
        if k > 0 && b[k - 1] == b' ' {
            n += 1;
        }
        for i in 1..b.len() {
            n += (b[i - 1] == b[i]) as usize;
        }
        n + k
    }
    pub fn hex(n: usize) -> u8 {
        const DIGITS: &[u8] = b"0123456789abcdef";
        super::widths::ALL[..super::widths::NOW].len() as u8 + DIGITS[n % 16]
    }
    pub fn found(xs: &[u32], x: u32) -> u32 {
        let by_test = if let Some(i) = xs.iter().position(|y| *y == x) { xs[i] } else { 0 };
        let by_arm = match xs.binary_search(&x) {
            Ok(i) => xs[i],
            Err(_) => 0,
        };
        by_test + by_arm + u32::from(xs.binary_search(&x).is_ok_and(|i| xs[i] == x))
    }
    pub fn from_the_point(xs: &[u32], x: u32, out: &mut Vec<u32>) {
        let at = xs.partition_point(|y| *y < x);
        out.extend(&xs[at..]);
        out.insert(0, x);
    }
    pub fn kept(facts: &[(u32, usize, Vec<u32>)]) -> usize {
        let mut n = 0;
        for (_, a, rows) in facts.iter().filter(|(n, a, _)| *n != 7 && *a > 0) {
            n += rows.chunks(*a).count();
        }
        n
    }
    pub fn copied(s: &[u8], out: &mut Vec<u64>) {
        for c in s.chunks(8) {
            let mut w = [0u8; 8];
            w[..c.len()].copy_from_slice(c);
            out.push(u64::from_le_bytes(w));
        }
        out.extend(s.chunks(8).map(|c| {
            let mut w = [0u8; 8];
            w[..c.len()].copy_from_slice(c);
            u64::from_le_bytes(w)
        }));
    }
    pub struct Rows {
        arity: usize,
        all: Vec<u32>,
    }
    pub fn no_width(arity: usize, all: Vec<u32>) -> usize {
        let r = Rows { arity, all };
        let n = if r.arity == 0 { 0 } else { r.all.chunks(r.arity).count() };
        let w = arity.max(1);
        n + r.all.chunks(w).count() + r.all.chunks(*(&arity).max(&1)).count()
    }
    pub fn marked(n: usize) -> bool {
        let mut on = vec![false; n];
        mark(&mut on);
        (0..n).any(|i| on[i])
    }
    fn mark(on: &mut [bool]) {
        on.iter_mut().for_each(|x| *x = true);
    }

    pub fn the_shorter(a: &[u8], b: &[u8]) -> usize {
        let n = a.len().min(b.len());
        a[..n].len() + b[..n].len()
    }
    pub fn trimmed(t: &[u8]) -> usize {
        let mut k = t.len();
        while k > 0 && t[k - 1] == b' ' {
            k -= 1;
        }
        t[..k].len()
    }
    pub fn ends_with(s: &[u8], w: &[u8]) -> bool {
        s.len() >= w.len() && s[s.len() - w.len()..] == *w
    }
    pub fn merged(a: &[u8], b: &[u8]) -> Vec<u8> {
        let (mut i, mut j, mut out) = (0, 0, Vec::new());
        while i < a.len() && j < b.len() {
            if a[i] <= b[j] {
                out.push(a[i]);
                i += 1;
            } else {
                out.push(b[j]);
                j += 1;
            }
        }
        out.extend_from_slice(&a[i..]);
        out.extend_from_slice(&b[j..]);
        out
    }
    pub fn distance(a: &[u8], b: &[u8]) -> usize {
        let mut d: Vec<usize> = (0..=b.len()).collect();
        for i in 1..=a.len() {
            let mut p = d[0];
            d[0] = i;
            for j in 1..=b.len() {
                let t = d[j];
                d[j] = (t + 1).min(d[j - 1] + 1).min(p + (a[i - 1] != b[j - 1]) as usize);
                p = t;
            }
        }
        d[b.len()]
    }
    pub fn slot(t: &[u32], h: usize) -> usize {
        let mask = t.len() - 1;
        let mut i = h & mask;
        while t[i] != 0 {
            i = (i + 1) & mask;
        }
        i
    }
    pub fn a_word(cs: &[u8], i: usize) -> usize {
        if i >= cs.len() {
            return 0;
        }
        let mut j = i;
        while j < cs.len() && cs[j] != b' ' {
            j += 1;
        }
        cs[i..j].len()
    }
    pub fn of_those(xs: &[u8]) -> u32 {
        let at: Vec<usize> = (0..xs.len()).filter(|&i| xs[i] > 1).collect();
        at.iter().map(|&i| u32::from(xs[i])).sum()
    }
    pub fn beside(xs: &[u8]) -> Vec<bool> {
        let mut on = vec![false; xs.len()];
        for (i, x) in xs.iter().enumerate() {
            on[i] = *x > 1;
        }
        (0..xs.len()).for_each(|i| on[i] = !on[i]);
        on
    }
    pub fn by_arms(a: u8, b: &[u8]) -> u8 {
        match (a, b.len()) {
            (_, 2) => b[1],
            _ => 0,
        }
    }
    fn piece(ws: &[u8], i: usize, n: usize) -> Result<&[u8], String> {
        let p = ws.get(i..i + n).ok_or("short")?;
        Ok(p)
    }
    pub fn of_a_piece(ws: &[u8], i: usize) -> Result<u8, String> {
        let p = piece(ws, i, 3)?;
        Ok(p[2])
    }
    pub fn from_the_last(path: &[u8], x: u8) -> usize {
        match path.iter().position(|y| *y == x) {
            Some(k) => path[k..].len(),
            None => 0,
        }
    }
    pub fn beyond(kept: &[u8], own: &[u8], t: usize) -> Option<u8> {
        let k = kept.len();
        if t < k {
            Some(kept[t])
        } else {
            own.get(t - k).copied()
        }
    }
    pub fn since(out: &mut Vec<u8>, xs: &[u8]) -> usize {
        let from = out.len();
        out.extend(xs);
        out[from..].reverse();
        out.len()
    }
    pub fn pushed_first(n: u8) -> u8 {
        let mut out = vec![1];
        for i in 0..n {
            out.push(i);
        }
        out[0] + out[out.len() - 1]
    }
}

#[allow(unused_must_use, clippy::all)]
mod may {
    pub fn too_big(four: &[u8; 4], b: u8) -> u8 {
        four[b as usize]
    }
    pub fn signed(four: &[u8; 4], n: i32) -> u8 {
        four[(n % 4) as usize]
    }
    pub fn first(q: &[u8]) -> u8 {
        q[0]
    }
    pub fn past_the_test(q: &[u8]) -> u8 {
        let mut j = 0;
        while j < q.len() {
            j += 1;
            q[j];
        }
        0
    }
    pub fn round_twice(q: &[u8]) {
        let mut k = 0;
        while k < q.len() {
            for _ in 0..3 {
                q[k];
                k += 1;
            }
        }
    }
    pub fn emptied(v: &mut Vec<u8>) -> u8 {
        if !v.is_empty() {
            v.clear();
            return v[0];
        }
        0
    }
    pub fn one_off(q: &[u8]) -> u8 {
        if q.len() > 3 {
            return q[4];
        }
        0
    }
    pub fn the_other_way(q: &[u8]) -> u8 {
        if q.is_empty() {
            return q[0];
        }
        0
    }
    pub fn to_the_end(q: &[u8]) {
        for i in 0..=q.len() {
            q[i];
        }
    }
    pub fn shadowed(q: &[u8]) -> u8 {
        if q.len() > 3 {
            let q = &q[1..];
            return q[3];
        }
        0
    }
    pub fn inside_a_letter(text: &str) -> usize {
        if text.len() > 1 {
            return text[..1].len();
        }
        0
    }
    pub fn of_another(q: &[u8], r: &[u8]) -> u8 {
        for i in 0..q.len() {
            r[i];
        }
        0
    }
    pub fn moved_on(q: &[u8], mut i: usize) -> u8 {
        if i >= q.len() {
            return 0;
        }
        i += 1;
        q[i]
    }
    pub fn by(n: u32, d: u32) -> u32 {
        n / d
    }
    pub fn least(n: i32, d: i32) -> i32 {
        if d != 0 {
            return n / d;
        }
        0
    }

    pub fn popped(q: &mut Vec<u8>) -> u8 {
        let a = q[2];
        q.pop();
        q[2] + a
    }
    pub fn stepped(q: &[u8], mut i: usize) -> u8 {
        let a = q[i];
        i += 1;
        q[i] + a
    }
    pub fn round(q: &[u8]) -> u8 {
        let mut i = 0;
        let mut n = q[i];
        for _ in 0..9 {
            n ^= q[i];
            i += 1;
        }
        n
    }
    pub fn on_one_way(q: &[u8], sure: bool) -> u8 {
        let mut n = 0;
        if sure {
            n = q[3];
        }
        n + q[3]
    }
    pub fn not_asked(q: &[u8], sure: bool) -> u8 {
        if sure || q[3] == 0 {
            return q[3];
        }
        0
    }
    pub fn on_the_other_way(q: &[u8], sure: bool) -> u8 {
        if sure {
            q[3]
        } else {
            q[3] + 1
        }
    }
    pub fn in_another_arm(q: &[u8], k: u8) -> u8 {
        match k {
            0 => q[4],
            1 => q[4] + 1,
            _ => 0,
        }
    }
    fn loose(actual: usize, wanted: usize) -> Result<(), String> {
        if actual == wanted {
            return Ok(());
        }
        if wanted > 9 {
            Err("no".into())
        } else {
            Ok(())
        }
    }
    fn wants(actual: usize, wanted: usize) -> Result<(), String> {
        if actual != wanted {
            return Err(format!("{actual}"));
        }
        Ok(())
    }
    pub fn asked_loosely(q: &[u8]) -> Result<u8, String> {
        loose(q.len(), 4)?;
        Ok(q[3])
    }
    pub fn asked_of_another(q: &[u8], r: &[u8]) -> Result<u8, String> {
        wants(r.len(), 1)?;
        Ok(q[3])
    }
    pub fn asked_for_fewer(q: &[u8]) -> Result<u8, String> {
        wants(q.len(), 3)?;
        Ok(q[3])
    }
    pub fn stepped_inside(q: &[u8], mut i: usize) -> u8 {
        let mut n = q[i];
        if n > 0 {
            i += 1;
            n += q[i];
        }
        n
    }
    pub fn turned_round(q: &mut Vec<Vec<u8>>) -> u8 {
        let a = q[0][2];
        q.reverse();
        q[0][2] + a
    }
    pub fn emptied_whole(q: &mut Vec<u8>) -> u8 {
        let a = q[0];
        *q = Vec::new();
        q[0] + a
    }
    fn takes(q: &mut Vec<u8>) {
        q.clear();
    }
    pub fn handed_out(q: &mut Vec<u8>) -> u8 {
        let a = q[0];
        takes(q);
        q[0] + a
    }
    pub struct Bag {
        pub all: Vec<u8>,
    }
    impl Bag {
        fn empty(&mut self) {
            self.all.truncate(0);
        }
        pub fn by_a_method(&mut self) -> u8 {
            let a = self.all[0];
            self.empty();
            self.all[0] + a
        }
    }
    pub fn a_cut_first(q: &[u8], k: usize) -> u8 {
        let n = q[..k].len() as u8;
        q[k] + n
    }
    pub fn one_below(q: &[u8], k: usize) -> u8 {
        let n = q[..k].len() as u8;
        q[k.wrapping_sub(0) - 1] + n
    }
    pub fn out_of_the_loop(q: &[u8]) -> u8 {
        let mut i = 0;
        while i < q.len() {
            loop {
                if i < 9 {
                    i += 9;
                    break;
                }
            }
            return q[i];
        }
        0
    }
    pub fn a_closure_steps(q: &[u8]) -> Vec<u8> {
        let mut i = 0;
        let a = q[i];
        (0..9).map(|_| {
            let x = q[i] ^ a;
            i += 1;
            x
        }).collect()
    }
    pub fn made_then_cut(n: usize) -> usize {
        let mut on = vec![0usize; n];
        on.truncate(1);
        for i in 0..n {
            on[i] = i;
        }
        on.len()
    }
    pub fn other_rows(q: &[u8], r: &[u8]) -> Vec<u8> {
        (0..q.len()).map(|i| r[i]).collect()
    }
    pub fn short_piece(q: &[u8]) -> Vec<u8> {
        q.chunks(4).map(|x| x[3]).collect()
    }
    pub fn got_then_gone(q: &mut Vec<u8>, i: usize) -> u8 {
        if let Some(x) = q.get(i) {
            let x = *x;
            q.retain(|y| *y != x);
            return q[i];
        }
        0
    }
    /// the first read may, what stands under its test does not
    pub fn in_the_test(on: &mut Vec<bool>, x: usize, y: usize, go: bool) {
        if go && !on[x] {
            on[x] = true;
        }
        if !go || on[y] {
            return;
        }
        on[y] = true;
    }
    pub fn probed(slots: &mut Vec<u32>, h: usize, v: u32) {
        let mask = 3;
        let mut i = h & mask;
        while slots[i] != 0 {
            i = (i + 1) & mask;
        }
        slots[i] = v;
    }
    /// two lists made as long, one read before the other
    pub fn twins(next: &[usize], from: usize) -> usize {
        let n = next.len();
        let (mut low, mut on) = (vec![0; n], vec![false; n]);
        let mut at = from;
        while next[at] != n && low[at] == 0 {
            low[at] = 1;
            on[at] = true;
            at = next[at];
        }
        next[at] + on[at] as usize
    }
    /// two lists, one shorter
    pub fn no_twins(n: usize, at: usize) -> bool {
        let (low, on) = (vec![0; n], vec![false; n - 1]);
        low[at] == 0
            && on[at]
    }
    pub fn twins_swapped(n: usize, at: usize) -> bool {
        let (mut low, mut on) = (vec![0; n], vec![false; n]);
        let was = low[at];
        (low, on) = (vec![0; 1], vec![false; 1]);
        was == low.len()
            || on[at]
    }
    pub fn in_half_a_test(on: &mut Vec<bool>, x: usize, go: bool) {
        if go || !on[x] {
            on[x] = true;
        }
    }
    pub fn none_back(b: &[u8], i: usize) -> bool {
        b[i] == b'n'
            && b[i - 1] != b'_'
    }
    pub fn two_back(b: &[u8]) -> u8 {
        let mut last = 0;
        for i in 1..b.len() {
            last = b[i - 2];
        }
        last
    }
    pub fn left_by_a_break(xs: &[u32], mut i: usize) -> u32 {
        while xs[i] != 0 {
            i += 1;
            if i == xs.len() {
                break;
            }
        }
        xs[i]
    }
    pub fn stepped_past(xs: &[u32], mut i: usize) -> u32 {
        while xs[i] != 0 {
            i += 1;
        }
        i += 1;
        xs[i]
    }
    pub fn found_elsewhere(xs: &[u32], ys: &[u32]) -> u32 {
        if let Some(i) = xs.iter().position(|y| *y == 3) {
            return ys[i];
        }
        0
    }
    pub fn not_found(xs: &[u32]) -> u32 {
        match xs.binary_search(&9) {
            Ok(i) => i as u32,
            Err(i) => xs[i],
        }
    }
    pub fn copied_short(s: &[u8]) -> [u8; 8] {
        let mut w = [0u8; 8];
        for c in s.chunks(8) {
            w.copy_from_slice(c);
        }
        w
    }
    pub fn stepped_in_a_test(xs: &[u32], mut i: usize, go: bool) -> u32 {
        while xs[i] != 0 {
            i += 1;
        }
        if go {
            i += 1;
            return xs[i];
        }
        0
    }
    pub fn stepped_round(xs: &[u32], mut i: usize) -> u32 {
        while xs[i] != 0 {
            i += 1;
        }
        let mut n = 0;
        for _ in 0..3 {
            n += xs[i];
            i += 1;
        }
        n
    }
    fn on(i: &mut usize) -> bool {
        *i += 1;
        *i < 3
    }
    pub fn stepped_by_the_test(xs: &[u32], mut i: usize) -> u32 {
        while xs[i] != 0 && on(&mut i) {}
        xs[i]
    }
    pub fn at_the_point(xs: &[u32], x: u32) -> u32 {
        let at = xs.partition_point(|y| *y < x);
        xs[at]
    }
    pub fn kept_by_another(facts: &[(usize, usize, Vec<u32>)]) -> usize {
        let mut n = 0;
        for (_, a, rows) in facts.iter().filter(|(b, _, _)| *b > 0) {
            n += rows.chunks(*a).count();
        }
        n
    }
    pub fn no_digit(n: usize) -> u8 {
        const DIGITS: &[u8] = b"0123456789";
        DIGITS[n % 16]
    }
    pub fn too_wide(s: &[u8]) -> [u8; 4] {
        let mut w = [0u8; 4];
        for c in s.chunks(8) {
            w[..c.len()].copy_from_slice(c);
        }
        w
    }
    pub fn no_width(rows: &[u32], arity: usize, any: bool) -> usize {
        if any || arity > 0 {
            return rows.chunks(arity).count();
        }
        0
    }
    pub fn cut_by_another(n: usize) -> bool {
        let mut on = vec![false; n];
        cut(&mut on);
        (0..n).any(|i| on[i])
    }
    fn cut(on: &mut Vec<bool>) {
        on.clear();
    }

    pub fn the_longer(a: &[u8], b: &[u8]) -> usize {
        let n = a.len().max(b.len());
        a[..n].len()
    }
    pub fn trimmed_past(t: &[u8]) -> usize {
        let mut k = t.len();
        while k > 0 {
            k -= 1;
            if k == 1 {
                k += 9;
                break;
            }
        }
        t[..k].len()
    }
    pub fn a_length_gone_by(q: &mut Vec<u8>) -> u8 {
        let n = q.len();
        q.pop();
        if n > 0 {
            return q[n - 1];
        }
        0
    }
    pub fn one_too_many(a: &[u8]) -> usize {
        let d: Vec<usize> = (0..a.len()).collect();
        d[a.len()]
    }
    pub fn wide_mask(t: &[u32], h: usize) -> u32 {
        let mask = t.len();
        t[h & mask]
    }
    pub fn reset_past(t: &[u8], far: usize) -> u8 {
        let mut i = 0;
        while i < t.len() {
            if t[i] == 9 {
                i = far;
                return t[i];
            }
            i += 1;
        }
        0
    }
    fn piece(ws: &[u8], i: usize, n: usize) -> Result<&[u8], String> {
        let p = ws.get(i..i + n).ok_or("short")?;
        Ok(p)
    }
    pub fn past_a_piece(ws: &[u8], i: usize) -> Result<u8, String> {
        let p = piece(ws, i, 3)?;
        Ok(p[3])
    }
    pub fn a_wide_step(t: &[u8]) -> usize {
        let mut i = 0;
        while i < t.len() {
            i += 2;
        }
        t[..i].len()
    }
    pub fn back_to_front(t: &[u8], a: usize, b: usize) -> usize {
        if a < t.len() && b < t.len() {
            return t[a..b].len();
        }
        0
    }
    pub fn those_of_another(xs: &[u8], ys: &[u8]) -> u8 {
        let at: Vec<usize> = (0..xs.len()).filter(|&i| xs[i] > 1).collect();
        at.iter().map(|&i| ys[i]).sum()
    }
    pub fn a_list_as_long_and_one(xs: &[u8]) -> u8 {
        let on = vec![0u8; xs.len() + 1];
        let mut n = 0;
        for i in 0..on.len() {
            n += on[i];
            n += xs[i];
        }
        n
    }
    pub fn by_the_other_arm(a: u8, b: &[u8]) -> u8 {
        match (b.len(), a) {
            (_, 2) => b[1],
            _ => 0,
        }
    }
    pub fn signed_back(xs: &[u8], by: i32) -> u8 {
        let i = by - 1;
        if (i as i64) < xs.len() as i64 {
            return xs[i as usize];
        }
        0
    }
    pub fn stepped_between(xs: &[u8], mut i: usize) -> u8 {
        let mut n = 0;
        while i < xs.len() {
            i += 1;
            n += xs[i - 1];
            n += xs[i];
        }
        n
    }
    pub fn cut_between(out: &mut Vec<u8>, xs: &[u8]) -> usize {
        let from = out.len();
        out.extend(xs);
        out.truncate(1);
        out[from..].len()
    }
    pub fn in_a_letter(s: &str, w: &str) -> usize {
        if s.len() >= w.len() {
            return s[s.len() - w.len()..].len();
        }
        0
    }
    pub fn changed_in_a_branch(q: &mut Vec<u8>, go: bool) -> u8 {
        if q.len() > 2 {
            if go {
                q.clear();
            }
            return q[2];
        }
        0
    }
    pub fn left_as_it_was(n: usize, xs: &[u8]) -> u8 {
        let mut k = n.min(xs.len());
        if k == 0 {
            k = n;
        }
        xs[..k].len() as u8
    }
    pub fn a_short_last(xs: &[u8]) -> u8 {
        xs.chunks(2).map(|c| c[1]).sum()
    }
    pub fn two_lengths(a: &[u8], w: &mut [u8]) {
        let n = a.len().min(4);
        w[..4].copy_from_slice(&a[..n]);
    }
    pub fn no_mask(t: &[u32], h: usize) -> u32 {
        let mut i = h % 4;
        if t.len() > 3 {
            i += t[i] as usize;
            return t[i];
        }
        0
    }
}

fn run<T>(f: impl FnOnce() -> T + UnwindSafe) {
    let _ = catch_unwind(f);
}

fn main() {
    set_hook(Box::new(|p| println!("seen_panic({}).", p.location().unwrap().line())));
    let three = [1u8, 2, 3];
    let long = [1u8, 2, 3, 4, 5, 6, 7, 8, 9];
    for n in 0..10usize {
        run(move || never::guarded(&long[..n]));
        run(move || never::left_early(&long[..n], 2));
        run(move || never::cut(&long[..n]));
    }
    run(|| never::asserted(&mut [0; 4]));
    for b in 0..=255u8 {
        run(move || never::arrays(&[1, 0, 0, 0], b, 77));
        run(move || never::Code::new().one(u64::from(b) * 97));
    }
    run(|| never::text("a > b"));
    run(|| never::divided(7, 0));
    run(|| never::a_set(Default::default()));

    for x in 0..5usize {
        run(move || never::once_there(&mut vec![7; 3], x));
        run(move || never::made_so_long(x));
        run(move || never::all_but(&three, x));
        run(move || (never::asked_first(&long[..x]), never::asked_whole(&long[..x])));
        run(move || (never::no_more_than(&three, x), never::as_many(&long[..x]), never::but_the_last(&long[..x])));
        run(move || (never::each_beside(&long[..x]), never::those_of(&long[..x]), never::both_ends(&three, x)));
        run(move || never::in_a_closure(&three[..x.min(3)], &three));
        run(move || {
            let rows = vec![never::Row { name: "a".into(), args: vec![1] }, never::Row { name: "b".into(), args: Vec::new() }];
            let mut t = never::Table { rows, used: 0 };
            t.one_row(x) + t.every_row()
        });
    }
    run(move || never::cuts(&long, 1, 4));
    run(|| never::skips_on(&["a", "", "b"]));
    run(move || never::by_four(&long));
    run(move || never::all_alike(&three));
    run(move || (never::head_and_rest(&three), never::head_and_rest(&[])));

    run(|| may::too_big(&[0; 4], 9));
    run(|| may::signed(&[0; 4], -3));
    run(|| may::first(&[]));
    run(move || may::past_the_test(&three));
    run(|| may::round_twice(&[1, 2, 3, 4]));
    run(|| may::emptied(&mut vec![1]));
    run(|| may::one_off(&[0; 4]));
    run(|| may::the_other_way(&[]));
    run(move || may::to_the_end(&three));
    run(|| may::shadowed(&[0; 4]));
    run(|| may::inside_a_letter("\u{e9}"));
    run(move || may::of_another(&three, &[1]));
    run(move || may::moved_on(&three, 2));
    run(|| may::by(1, 0));
    run(|| may::least(i32::MIN, -1));
    run(|| may::popped(&mut vec![1, 2, 3]));
    run(move || may::stepped(&three, 2));
    run(move || may::round(&three));
    run(move || may::on_one_way(&three, false));
    run(move || may::not_asked(&three, true));
    run(|| may::emptied_whole(&mut vec![1]));
    run(|| may::handed_out(&mut vec![1]));
    run(|| may::Bag { all: vec![1] }.by_a_method());
    run(move || may::a_cut_first(&three, 3));
    run(move || may::one_below(&three, 0));
    run(move || may::out_of_the_loop(&three));
    run(move || may::a_closure_steps(&three));
    run(|| may::made_then_cut(3));
    run(move || may::other_rows(&three, &[1]));
    run(move || may::short_piece(&three));
    run(|| may::got_then_gone(&mut vec![1], 0));
    run(|| may::popped(&mut Vec::new()));
    run(|| may::stepped(&[], 0));
    run(|| may::round(&[]));
    run(|| may::on_one_way(&[], true));
    run(|| may::not_asked(&[], false));
    run(|| may::emptied_whole(&mut Vec::new()));
    run(|| may::handed_out(&mut Vec::new()));
    run(|| may::Bag { all: Vec::new() }.by_a_method());
    run(|| may::a_cut_first(&[], 1));
    run(|| may::one_below(&[], 1));
    run(|| may::a_closure_steps(&[]));
    run(move || may::on_the_other_way(&three, true));
    run(move || may::on_the_other_way(&three, false));
    run(move || may::in_another_arm(&three, 0));
    run(move || may::in_another_arm(&three, 1));
    run(move || may::asked_loosely(&three));
    run(move || may::asked_of_another(&three, &[1]));
    run(move || may::asked_for_fewer(&three));
    run(move || may::stepped_inside(&three, 2));
    run(move || may::stepped_inside(&three, 3));
    run(|| may::turned_round(&mut vec![vec![1, 2, 3], vec![1]]));
    run(|| may::turned_round(&mut vec![vec![1], vec![1]]));

    run(|| never::one_back(b"no nn "));
    run(|| never::hex(29));
    run(|| never::found(&[1, 2, 3], 2));
    run(|| never::from_the_point(&[1, 2], 5, &mut Vec::new()));
    run(|| never::kept(&[(1, 0, vec![1]), (2, 1, vec![1])]));
    run(|| never::copied(b"0123456789", &mut Vec::new()));
    run(|| never::no_width(0, vec![1, 2]));
    run(|| never::marked(3));

    run(|| may::in_the_test(&mut vec![false; 3], 3, 2, true));
    run(|| may::in_the_test(&mut vec![false; 3], 1, 3, true));
    run(|| may::probed(&mut vec![0, 7, 0, 0], 1, 3));
    run(|| may::probed(&mut vec![], 1, 3));
    run(|| may::twins(&[1, 2, 0], 1));
    run(|| may::twins(&[1, 2, 0], 3));
    run(|| may::no_twins(3, 2));
    run(|| may::no_twins(1, 2));
    run(|| may::twins_swapped(3, 2));
    run(|| may::twins_swapped(3, 4));
    run(|| may::in_half_a_test(&mut vec![], 1, true));
    run(|| may::in_half_a_test(&mut vec![], 1, false));
    run(|| may::none_back(b"n", 0));
    run(|| may::none_back(b"n", 1));
    run(|| may::two_back(b"ab"));
    run(|| may::left_by_a_break(&[1, 1], 0));
    run(|| may::left_by_a_break(&[], 0));
    run(|| may::stepped_past(&[1, 0], 0));
    run(|| may::stepped_past(&[1], 0));
    run(|| may::found_elsewhere(&[1, 3], &[1]));
    run(|| may::not_found(&[1, 3]));
    run(|| may::copied_short(b"abc"));
    run(|| may::too_wide(b"abcdefg"));
    run(|| may::too_wide(b"abcdefgh"));
    run(|| may::no_digit(12));
    run(|| may::at_the_point(&[1, 2], 5));
    run(|| may::kept_by_another(&[(1, 0, vec![1])]));
    run(|| may::stepped_in_a_test(&[1], 0, true));
    run(|| may::stepped_in_a_test(&[1, 0], 0, true));
    run(|| may::stepped_round(&[1], 0));
    run(|| may::stepped_round(&[1, 0], 0));
    run(|| may::stepped_by_the_test(&[1], 1));
    run(|| may::stepped_by_the_test(&[1, 1, 1], 0));
    run(|| may::no_width(&[1], 0, true));
    run(|| may::cut_by_another(3));

    for x in 0..5usize {
        run(move || (never::the_shorter(&long[..x], &three), never::merged(&long[..x], &three), never::merged(&three, &long[..x])));
        run(move || (never::trimmed(&b"a   "[..x.min(4)]), never::ends_with(&three, &long[..x]), never::distance(&long[..x], &three)));
        run(move || (never::slot(&[1, 1, 0, 1], x), never::a_word(b"ab c", x), never::of_those(&long[..x]), never::beside(&long[..x])));
        run(move || (never::by_arms(1, &long[..x]), never::from_the_last(&three, x as u8), never::beyond(&three, &long, x)));
        run(move || (never::since(&mut vec![1], &long[..x]), never::pushed_first(x as u8)));
    }
    run(move || may::the_longer(&three, &long));
    run(|| may::trimmed_past(b"abc"));
    run(|| may::a_length_gone_by(&mut vec![1]));
    run(move || may::one_too_many(&three));
    run(|| may::wide_mask(&[1, 1], 2));
    run(|| may::reset_past(&[9], 4));
    run(move || (never::of_a_piece(&long, 1), may::past_a_piece(&long, 1)));
    run(move || may::a_wide_step(&three));
    run(move || may::back_to_front(&three, 2, 1));
    run(move || may::those_of_another(&three, &[1]));
    run(move || may::a_list_as_long_and_one(&three));
    run(|| may::by_the_other_arm(2, &[1]));
    run(move || may::signed_back(&three, 0));
    run(move || may::stepped_between(&three, 0));
    run(move || may::cut_between(&mut vec![1, 2], &three));
    run(|| may::in_a_letter("\u{e9}", "a"));
    run(|| may::changed_in_a_branch(&mut vec![1, 2, 3], true));
    run(|| may::left_as_it_was(2, &[]));
    run(move || may::a_short_last(&three));
    run(move || may::two_lengths(&three, &mut [0; 4]));
    run(|| may::two_lengths(&[0; 4], &mut [0; 3]));
    run(|| may::no_mask(&[9, 9, 9, 9], 1));
}
