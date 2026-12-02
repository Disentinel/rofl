package app

class Generic {
  def conv[T](x: T): T = x
  def go(): Unit = {
    conv[Int](1)
    this.conv[String]("a")
    val q = new app.util.Checker()
    val r = new Base()
    curried(1)(2)
  }
  def curried(a: Int)(b: Int): Int = a + b
}
