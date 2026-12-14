// File, process, clock, console and network chores in the manner of Gradle's and Ktor's utilities: each reaches outside.
package util

import java.io.File
import java.net.URL
import java.util.Locale
import kotlin.concurrent.thread
import kotlin.io.path.Path
import kotlin.io.path.readText
import kotlin.random.Random
import kotlin.system.exitProcess
import kotlin.system.measureTimeMillis
import kotlin.time.Clock
import kotlin.time.TimeSource
import kotlin.uuid.Uuid

fun readConfig(path: String): String = File(path).readText()

fun writeLines(path: String, lines: List<String>) {
    File(path).writeText(lines.joinToString("\n"))
}

fun appendLog(path: String, line: String) {
    File(path).appendText(line + "\n")
}

fun readPath(p: String): String = Path(p).readText()

fun countLines(path: String): Int = File(path).useLines { it.count() }

fun homeCache(): String = System.getenv("XDG_CACHE_HOME") ?: (System.getProperty("user.home") + "/.cache")

fun gitHead(): String? = ProcessBuilder("git", "rev-parse", "HEAD").start().inputStream.bufferedReader().readLine()

fun elapsed(): Long = measureTimeMillis { (1..1000).sum() }

fun mark(): TimeSource.Monotonic.ValueTimeMark = TimeSource.Monotonic.markNow()

fun stamp(): String = Clock.System.now().toString()

fun warn(msg: String) {
    System.err.println("warning: $msg")
}

fun banner(name: String) {
    println("== $name ==")
}

fun ask(prompt: String): String {
    print(prompt)
    return readln()
}

fun fetch(url: String): String = URL(url).readText()

fun token(): String = Uuid.random().toString()

fun dice(): Int = Random.nextInt(1, 7)

fun quitWith(code: Int): Nothing = exitProcess(code)

fun money(x: Double): String = "%.2f".format(x)

fun lower(s: String): String = s.lowercase(Locale.getDefault())

fun background(job: () -> Unit) {
    thread(name = "worker") { job() }
}

fun nap() {
    Thread.sleep(100)
}
