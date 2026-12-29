pub fn touch(p: &str) {
    std::fs::write(p, p).ok();
}
