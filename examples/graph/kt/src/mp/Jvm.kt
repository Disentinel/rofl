package mp

import kotlin.concurrent.withLock

actual class Plat {
    actual fun go(): Int = 1
}

fun use(lock: Any, other: () -> Plat) {
    other().go()
    other().put(1, 2)
    lock.withLock { }
    with(other()) {
        go()
        put(1, 2)
    }
}
