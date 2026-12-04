package demo

import os._

object Wild2 {
  def a(p: Path): String = read(p)

  def b(p: Path): Boolean = os.exists(p)
}
