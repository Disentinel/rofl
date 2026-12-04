const util = @import("util.zig");
fn start(n: i32) i32 { return n + 1; }
pub fn main() void {
    _ = start(1);
    const c = util.Checker.make();
    _ = c.check("x");
    _ = util.helper();
}
pub fn shapes() void {
    const k = util.Checker{};
    const a = [_]u8{ 1, 2 };
    const p: util.Checker = .{};
    const n = @intCast(a.len);
    _ = k; _ = p; _ = n;
}
