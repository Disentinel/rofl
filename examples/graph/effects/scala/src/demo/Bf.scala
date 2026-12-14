package demo

import better.files._
import better.files.File

object Bf {
  def read(name: String): String = File(name).contentAsString

  def peek(f: File): Boolean = f.exists

  def write(f: File): File = f.write("x")
}
