package mp

expect class Plat {
    fun go(): Int
}

class A {
    fun put(a: Int) {}
}

class B {
    fun put(a: Int, b: Int) {}
}

fun withLock(action: () -> Unit) {}
