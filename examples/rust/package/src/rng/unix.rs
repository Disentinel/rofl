pub fn seed() -> u8 {
    std::fs::read("/dev/urandom").map(|b| b[0]).unwrap_or(0)
}
