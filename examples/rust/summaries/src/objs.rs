// fields: a constructor that fills them, methods that write and read them, and one through another

pub struct Boxed {
    pub val: String,
    pub items: Vec<String>,
}

impl Boxed {
    pub fn new(v: String) -> Boxed {
        Boxed { val: v, items: Vec::new() }
    }

    pub fn get(&self) -> &String {
        &self.val
    }

    pub fn put(&mut self, item: String) {
        self.items.push(item);
    }

    pub fn set(&mut self, w: String) {
        self.val = w;
    }

    pub fn keep(&mut self, k: String) {
        self.set(k)
    }

    pub fn twice(&mut self, t: String) -> &String {
        self.set(t);
        self.get()
    }

    pub fn me(self) -> Boxed {
        self
    }
}
