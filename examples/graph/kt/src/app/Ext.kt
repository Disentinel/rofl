package app

fun String.shout(): String = this
fun String.pad(n: Int = 1, vararg more: Int): String = this
fun String.twice(a: Int, b: Int): String = this
fun Char.rep(n: Int): String = ""

fun use(): String {
    val a = "x".shout()
    val b = "x".pad()
    val c = "x".pad(1, 2, 3)
    val d = "x".twice(1, 2)
    val e = 'c'.rep(2)
    val f = "x".repeat(2)
    return a
}

fun String.twice1(a: Int, f: () -> Unit): String = this
fun lam() {
    "x".twice1(1) { }
}
