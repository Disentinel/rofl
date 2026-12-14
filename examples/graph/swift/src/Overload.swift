class Request { func response() -> Request { return self } }
class Session {
    static let `default` = Session()
    func request(_ url: String, method: String = "get") -> Request { return Request() }
    func request(for task: Int) -> Request? { return nil }
    func download(_ url: String) -> Request { return Request() }
}
class Other {
    func request(_ x: Int) {}
    func response() {}
}
func stored<T: AnyObject>(_ object: T, line: Int = 0) -> T { return object }
extension Session {
    func retry() -> Request { return request("x").response() }
}
extension BinaryInteger {
    func twice() -> Int { return 2 }
}
func run() {
    UInt8(3).twice()
    let s = stored(Session())
    s.request("a").response()
    s.request("a", method: "post").response()
    s.request(for: 1)
    Session.default.download("b").response()
    var d = Data()
    d.append(contentsOf: [1])
    var items: [Int] = []
    items.append(1)
    let r = Session().request("c")
    r.response()
    let f = Session.default.request(for: 2)
    f?.response()
}
