package demo

import java.io._
import java.nio.file._

object Wild {
  def a(name: String): Boolean = new File(name).exists()

  def b(p: Path): Boolean = Files.exists(p)

  def c(p: Path): Array[Byte] = Files.readAllBytes(p)
}
