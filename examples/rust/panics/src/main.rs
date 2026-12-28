// Where the text itself says that an index, a division or a call of the library cannot panic (`never`), and places that look
// alike and do (`may`): every one of those is run here into its panic. `cargo run` prints the lines, seen.rofl.
use std::panic::{catch_unwind, set_hook, UnwindSafe};

#[allow(unused_must_use, clippy::all)]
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
}
