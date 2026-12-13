import Foundation

// Text, numbers, collections, encodings, dates and durations given: each works in memory only.
func slugify(_ s: String) -> String { s.lowercased().split(separator: " ").joined(separator: "-") }
func wordCounts(_ s: String) -> [Substring: Int] { Dictionary(grouping: s.split(separator: " "), by: { $0 }).mapValues { $0.count } }
func average(_ xs: [Double]) -> Double { xs.isEmpty ? 0 : xs.reduce(0, +) / Double(xs.count) }
func parsePort(_ s: String) -> Int? { Int(s) }
func padLeft(_ s: String, _ n: Int) -> String { String(repeating: " ", count: max(0, n - s.count)) + s }
func sortedKeys(_ d: [String: Int]) -> [String] { d.keys.sorted() }
func joinUpper(_ xs: [String]) -> String { xs.map { $0.uppercased() }.joined(separator: ",") }
func hex(_ n: Int) -> String { String(n, radix: 16) }
func fib(_ n: Int) -> Int { n < 2 ? n : fib(n - 1) + fib(n - 2) }
func clamp(_ x: Int, _ lo: Int, _ hi: Int) -> Int { min(max(x, lo), hi) }
func lines(_ s: String) -> [Substring] { s.split(separator: "\n") }
func emails(_ xs: [String]) -> [String] { xs.filter { $0.contains("@") } }
func trimmed(_ s: String) -> String { s.trimmingCharacters(in: .whitespaces) }
func replaced(_ s: String) -> String { s.replacingOccurrences(of: "a", with: "b") }
func scalars(_ s: String) -> Int { s.unicodeScalars.count }
func evens(_ n: Int) -> [Int] { Array(stride(from: 0, to: n, by: 2)) }
func encode(_ s: String) -> String { Data(s.utf8).base64EncodedString() }
func decodeB64(_ s: String) -> Data? { Data(base64Encoded: s) }
struct Point: Codable { var x: Int; var y: Int }
func toJSON(_ p: Point) throws -> Data { try JSONEncoder().encode(p) }
func fromJSON(_ d: Data) throws -> Point { try JSONDecoder().decode(Point.self, from: d) }
func host(_ s: String) -> String? { URL(string: s)?.host }
func query(_ s: String) -> [URLQueryItem]? { URLComponents(string: s)?.queryItems }
func fileURL(_ p: String) -> URL { URL(fileURLWithPath: "/tmp").appendingPathComponent(p) }
func idOf(_ s: String) -> UUID? { UUID(uuidString: s) }
func epoch(_ t: Double) -> Date { Date(timeIntervalSince1970: t) }
func gap(_ a: Date, _ b: Date) -> TimeInterval { b.timeIntervalSince(a) }
func timeout() -> Duration { .seconds(3) + .milliseconds(500) }
func money(_ x: Double) -> String { String(format: "%.2f", x) }
func bytes(_ xs: [UInt8]) -> Int { Data(xs).count }
func uniq(_ xs: [Int]) -> Set<Int> { Set(xs) }
