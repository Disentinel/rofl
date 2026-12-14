pub const Checker = struct {
    pub fn check(self: Checker, s: []const u8) bool { _ = self; return s.len > 0; }
    pub fn make() Checker { return Checker{}; }
};
pub fn helper() i32 { return 1; }
