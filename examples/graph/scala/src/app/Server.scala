package app

import app.util.Checker

class Server extends Base {
  private val checker: Checker = new Checker()
  def run(): Unit = {
    start(1)
    checker.check("x")
    Checker.make().check("y")
    Helpers.helper()
    this.start(2)
  }
  def start(n: Int): Unit = log(n)
}
