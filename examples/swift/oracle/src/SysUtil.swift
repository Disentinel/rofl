import Foundation
#if canImport(Glibc)
import Glibc
#endif

// Each reaches the disk, the environment, the host, the clock, the generator, the console, a process or the network.
func readConfig(_ p: String) throws -> String { try String(contentsOfFile: p, encoding: .utf8) }
func loadData(_ p: String) throws -> Data { try Data(contentsOf: URL(fileURLWithPath: p)) }
func saveData(_ d: Data, _ p: String) throws { try d.write(to: URL(fileURLWithPath: p)) }
func exists(_ p: String) -> Bool { FileManager.default.fileExists(atPath: p) }
func makeDir(_ p: String) throws { try FileManager.default.createDirectory(atPath: p, withIntermediateDirectories: false) }
func home() -> String? { ProcessInfo.processInfo.environment["HOME"] }
func setFlag() { setenv("APP_FLAG", "1", 1) }
func tmpDir() -> URL { FileManager.default.temporaryDirectory }
func hostName() -> String { ProcessInfo.processInfo.hostName }
func cores() -> Int { ProcessInfo.processInfo.processorCount }
func now() -> Date { Date() }
func since(_ d: Date) -> TimeInterval { d.timeIntervalSinceNow }
func tick() -> ContinuousClock.Instant { ContinuousClock.now }
func nap() { Thread.sleep(forTimeInterval: 0.1) }
func roll() -> Int { Int.random(in: 1...6) }
func shuffle(_ xs: [Int]) -> [Int] { xs.shuffled() }
func newId() -> UUID { UUID() }
func say(_ s: String) { print(s) }
func show(_ x: Int) { debugPrint(x) }
func ask() -> String? { readLine() }
func warn(_ s: String) { FileHandle.standardError.write(Data(s.utf8)) }
func quit() -> Never { exit(1) }
func gitHead() throws {
    let p = Process()
    p.executableURL = URL(fileURLWithPath: "/usr/bin/git")
    p.arguments = ["rev-parse", "HEAD"]
    try p.run()
}
func fetch(_ u: URL) { URLSession.shared.dataTask(with: u).resume() }
