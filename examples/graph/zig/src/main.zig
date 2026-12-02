const util = @import("util.zig");
fn start(n: i32) i32 { return n + 1; }
pub fn main() void {
    _ = start(1);
    const c = util.Checker.make();
    _ = c.check("x");
    _ = util.helper();
}
