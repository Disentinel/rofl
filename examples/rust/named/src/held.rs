pub struct Held { pub n: u32 }

impl Held {
    pub fn fill(&mut self, n: u32) { self.n = n; }
}

pub fn fill(n: u32) -> u32 { n + 1 }
