package app.util

class Checker {
  def check(s: String): Boolean = true
}
object Checker {
  def make(): Checker = new Checker()
}
