package demo

import java.io.File
import java.net.{ServerSocket, URL}
import java.nio.file.{Files, Path, Paths}
import java.time.Instant
import java.util.UUID
import java.util.concurrent.TimeUnit
import scala.concurrent.{Await, Future}
import Duration
import scala.io.Source
import scala.sys.process.Process
import scala.util.Random

object App {
  def load(p: Path): Array[Byte] = Files.readAllBytes(p)

  def slurp(name: String): String = Source.fromFile(name).mkString

  def peek(f: File): Long = f.length()

  def probe(name: String): Boolean = new File(name).exists()

  def drop(f: File): Boolean = f.delete()

  def home(): String = System.getenv("HOME")

  def env(): Option[String] = sys.env.get("HOME")

  def props(): String = sys.props("user.dir")

  def quit(): Unit = sys.exit(1)

  def now(): Instant = Instant.now()

  def stamp(): Long = System.currentTimeMillis()

  def roll(): Int = Random.nextInt(6)

  def shuffler(): Random = new Random()

  def nap(): Unit = Thread.sleep(10)

  def say(s: String): Unit = println(s)

  def ask(): String = scala.io.StdIn.readLine()

  def serve(): ServerSocket = new ServerSocket(80)

  def fetch(u: String): java.io.InputStream = new URL(u).openStream()

  def run(): Int = Process("ls").!

  def spawn(): Process = new ProcessBuilder("ls").start()

  def cwd(): Path = Paths.get(".")

  def pure(x: Int): Int = x + 1
}

object Misc {
  def rt(): Process = Runtime.getRuntime.exec("ls")

  def tick(): Unit = TimeUnit.SECONDS.sleep(1)

  def wait(f: Future[Int]): Int = Await.result(f, Duration.Inf)

  def hello(): Unit = System.out.println("hi")

  def uuid(): UUID = UUID.randomUUID()
}
