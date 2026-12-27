// the lock of an `if let` and its `else`: held there before the edition 2024, let go since (../e2021 and ../e2024 are one text)
use std::sync::Mutex;

pub struct Agent {
    tool: Mutex<Option<String>>,
}

impl Agent {
    fn said(&self) -> usize {
        self.tool.lock().unwrap().iter().count()
    }

    pub fn reply(&self) -> usize {
        if let Some(t) = self.tool.lock().unwrap().as_ref() {
            t.len()
        } else {
            self.said() // !locked_twice
        }
    }

    pub fn reply_or(&self, other: Option<usize>) -> usize {
        if let Some(t) = self.tool.lock().unwrap().as_ref() {
            t.len()
        } else if let Some(n) = other {
            n
        } else {
            self.said() // !locked_twice
        }
    }

    // the same in every edition
    pub fn longer(&self) -> usize {
        if let Some(t) = self.tool.lock().unwrap().as_ref() {
            t.len() + self.said() // !locked_twice
        } else {
            0
        }
    }

    // the pattern takes the guard, and there is none where it does not match
    pub fn if_well(&self) -> usize {
        if let Some(t) = self.tool.lock().ok() {
            t.iter().count()
        } else {
            self.said()
        }
    }

    pub fn let_go(&self) -> usize {
        let n = self.tool.lock().unwrap().as_ref().map(|t| t.len());
        if let Some(n) = n { n } else { self.said() }
    }
}
