class Server: Base {
    let checker = Checker()
    func run() {
        start(1)
        checker.check("x")
        Checker.make().check("y")
        _ = helper()
        self.start(2)
    }
    func start(_ n: Int) { log(n) }
}
