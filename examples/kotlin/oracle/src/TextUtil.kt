// Text, numbers, durations, ids and collections in the manner of a Kotlin service's utilities: memory only.
package util

import java.io.InputStream
import java.security.MessageDigest
import kotlin.io.encoding.Base64
import kotlin.random.Random
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import kotlin.time.Instant
import kotlin.uuid.Uuid

fun slugify(s: String): String = s.lowercase().replace(Regex("[^a-z0-9]+"), "-").trim('-')

fun wordCounts(text: String): Map<String, Int> =
    text.split(Regex("\\s+")).filter { it.isNotBlank() }.groupingBy { it }.eachCount()

fun digest(s: String): String =
    MessageDigest.getInstance("SHA-256").digest(s.toByteArray()).joinToString("") { it.toUByte().toString(16).padStart(2, '0') }

fun average(xs: List<Double>): Double = xs.average()

fun parsePort(s: String): Int? = s.toIntOrNull()?.takeIf { it in 1..65535 }

fun padLeft(s: String, n: Int): String = s.padStart(n)

fun sortedKeys(m: Map<String, Int>): List<String> = m.keys.sorted()

fun joinUpper(xs: List<String>): String = xs.joinToString(",") { it.uppercase() }

fun title(s: String): String = s.replaceFirstChar { it.titlecase() }

fun encode(b: ByteArray): String = Base64.encode(b)

fun isoDay(ms: Long): String = Instant.fromEpochMilliseconds(ms).toString().substringBefore('T')

fun timeout(): Duration = 5.seconds + 300.milliseconds

fun seeded(seed: Int): Int = Random(seed).nextInt(100)

fun lines(text: String): List<String> = text.lines().map { it.trimEnd() }

fun wrap(s: String, width: Int): List<String> = s.chunked(width)

fun windows(xs: List<Int>): List<Int> = xs.windowed(3) { it.sum() }

fun report(xs: Map<String, Int>): String = buildString {
    for ((k, v) in xs.entries.sortedBy { it.key }) appendLine("$k: $v")
}

fun fib(n: Int): List<Long> = generateSequence(0L to 1L) { (a, b) -> b to a + b }.map { it.first }.take(n).toList()

fun idOf(s: String): String = Uuid.parse(s).toHexString()

fun hex(n: Int): String = n.toString(16)

fun emails(s: String): List<String> = Regex("[\\w.]+@[\\w.]+").findAll(s).map { it.value }.toList()

fun index(xs: List<String>): Map<Char, List<String>> = buildMap {
    for (x in xs) getOrPut(x.first()) { mutableListOf() }
}

fun drain(input: InputStream): String = input.bufferedReader().use { it.readText() }

fun pairs(xs: List<String>, ys: List<Int>): Map<String, Int> = xs.zip(ys).toMap()

fun clamp(x: Int): Int = x.coerceIn(0, 100)
