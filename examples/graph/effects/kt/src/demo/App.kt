package demo

import java.io.File
import java.io.RandomAccessFile
import java.net.ServerSocket
import java.util.Date
import java.util.Random
import java.nio.file.Files
import java.nio.file.Path
import kotlin.system.exitProcess
import platform.posix.fopen
import platform.posix.getenv
import platform.posix.mkdir

fun load(p: Path): ByteArray = Files.readAllBytes(p)

fun home(): String? = System.getenv("HOME")

fun peek(f: File): Long = f.length()

fun slurp(name: String): String = File(name).readText()

fun spill(name: String) {
    File(name).writeText("x")
}

fun drop(f: File) {
    f.delete()
}

fun open(name: String) {
    RandomAccessFile(name, "r").close()
}

fun nap() {
    System.nanoTime()
    Thread.sleep(10)
}

fun say() {
    println("x")
}

fun listen() {
    ServerSocket(80)
}

fun stop() {
    exitProcess(1)
}

fun native(path: String) {
    fopen(path, "r")
    getenv("HOME")
    mkdir(path, 493u)
}

fun pure(a: Int, b: Int): Int = a + b

fun stamp() = Date()
fun seeded() = Random(42)
fun unseeded() = Random()

fun stampQ() = java.util.Date()

fun readQ(p: java.nio.file.Path): ByteArray = java.nio.file.Files.readAllBytes(p)

fun seeded() = Random(42).nextInt()

fun freshDraw() = Random().nextInt()

class Dice {
    private val rnd = Random(7)
    fun roll() = rnd.nextInt()
}
