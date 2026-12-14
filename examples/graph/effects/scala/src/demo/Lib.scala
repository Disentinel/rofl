package demo

object Lib {
  def read(p: os.Path): String = os.read(p)

  def write(p: os.Path): Unit = os.write(p, "x")

  def drop(p: os.Path): Boolean = os.remove(p)

  def ls(p: os.Path): Seq[os.Path] = os.list(p)

  def has(p: os.Path): Boolean = os.exists(p)

  def mk(p: os.Path): Unit = os.makeDir.all(p)

  def where(): os.Path = os.pwd

  def shell(): String = os.proc("ls", "-l").call().out.text()

  def start(): os.SubProcess = os.proc("sleep", "1").spawn()

  def get(u: String): String = requests.get(u).text()

  def post(u: String): Int = requests.post(u, data = "x").statusCode

  def pure(x: Int): Int = x * 2
}
