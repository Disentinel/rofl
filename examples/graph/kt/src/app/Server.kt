package app

import app.util.Checker

class Server : Base() {
    private val checker = Checker()
    fun run() {
        start(1)
        checker.check("x")
        Checker.make().check("y")
        helper()
        this.start(2)
    }
    fun start(n: Int) { log(n) }
}
