package app

import other.Codec.{encode => enc}

class Use {
  def qualified(): Unit = {
    lib.Codec.encode(1)
    other.Str("a")
    lib.Str("b")
  }
  def opened(): Int = {
    import lib.Codec._
    encode(2)
  }
  def renamed(): Int = enc(3)
  def library(s: String): Int = s.encode(4)
}
