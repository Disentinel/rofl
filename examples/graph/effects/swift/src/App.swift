import Foundation
import Dispatch

final class Api {
    let session: URLSession
    let files: FileManager
    init(session: URLSession, files: FileManager) { self.session = session; self.files = files }

    func fetch(_ url: URL) {
        let task = URLSession.shared.dataTask(with: url) { _, _, _ in }
        task.resume()
    }
    func upload(_ r: URLRequest, _ d: Data) { session.uploadTask(with: r, from: d).resume() }
    func download(_ url: URL) { session.downloadTask(with: url).resume() }
    func pending(_ t: URLSessionTask) { t.resume() }
}

func readConfig(_ path: String) -> Bool { return FileManager.default.fileExists(atPath: path) }
func listDir(_ f: FileManager, _ p: String) throws -> [String] { return try f.contentsOfDirectory(atPath: p) }
func writeFile(_ p: String) { FileManager.default.createFile(atPath: p, contents: nil) }
func removeFile(_ u: URL) throws { try FileManager.default.removeItem(at: u) }
func saveData(_ d: Data, _ u: URL) throws { try d.write(to: u) }

func stamp() -> Date { return Date() }
func pause() { Thread.sleep(forTimeInterval: 1) }
func later(_ q: DispatchQueue, _ f: @escaping () -> Void) { q.asyncAfter(deadline: .now() + 1, execute: f) }
func token() -> UInt32 { return arc4random() }
func newId() -> UUID { return UUID() }
func say(_ s: String) { print(s) }
func quit() { exit(1) }
func pure(_ a: Int) -> Int { return a + 1 }

func retryAll(_ api: Api, _ u: URL) { api.fetch(u); pause() }
func ownCalls() -> Bool { return readConfig("x") }
func stamp() -> Date { return Date() }
func epoch() -> Date { return Date(timeIntervalSince1970: 0) }
func load(_ u: URL) throws -> Data { return try Data(contentsOf: u) }
func empty() -> Data { return Data() }
