const std = @import("std");

pub fn main() !void {
    const f = try std.fs.cwd().openFile("a.txt", .{});
    defer f.close();
    var buf: [10]u8 = undefined;
    _ = try f.read(&buf);
    const s = try std.net.tcpConnectToHost(std.heap.page_allocator, "h", 80);
    _ = s;
    const t = std.time.timestamp();
    _ = t;
    std.time.sleep(100);
    const e = try std.process.getEnvVarOwned(std.heap.page_allocator, "HOME");
    _ = e;
    _ = try std.posix.socket(1, 2, 0);
    std.posix.exit(1);
    const w = std.io.getStdOut().writer();
    try w.print("x", .{});
    std.debug.print("x", .{});
    std.crypto.random.bytes(&buf);
    std.fs.cwd().deleteFile("a") catch {};
}

pub fn more(a: std.mem.Allocator) !void {
    var client = std.http.Client{ .allocator = a };
    _ = try client.fetch(.{ .location = .{ .url = "http://x" } });
    const addr = try std.net.Address.parseIp("127.0.0.1", 80);
    var server = try addr.listen(.{});
    _ = &server;
    var child = std.process.Child.init(&.{"ls"}, a);
    _ = try child.spawn();
    const d = std.fs.cwd();
    _ = try d.openFile("b", .{});
    _ = try std.posix.open("b", .{}, 0);
    const so = std.io.getStdIn();
    _ = so;
    const r = try std.process.Child.run(.{ .allocator = a, .argv = &.{"ls"} });
    _ = r;
    var i = std.time.Instant.now() catch unreachable;
    _ = &i;
    std.Thread.sleep(5);
}

pub fn rest() !void {
    const f = try std.fs.cwd().createFile("out.txt", .{});
    defer f.close();
    _ = try std.fs.cwd().statFile("out.txt");
    try std.posix.kill(1, 15);
    _ = std.c.getpid();
}

const posix = std.posix;
const Io = std.Io;

pub fn stop(io: Io, path: []const u8) !void {
    posix.exit(0);
    try Io.Dir.deleteFileAbsolute(io, path);
    try io.sleep(.fromMilliseconds(1), .awake);
    std.debug.print("bye", .{});
}
