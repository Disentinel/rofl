pub fn touch(p: &str) {
    deeper::look(p)
}

mod deeper {
    pub fn look(p: &str) {
        std::fs::read(p).ok();
    }
}
