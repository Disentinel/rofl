import contextlib
import sys

import lib
from lib import fail
from probe import seen

seen("A1")


def branches(x):
    seen("A2")
    if x:
        seen("M1")
    else:
        seen("M2")
    y = x and seen("M3")
    z = seen("M4") if x else None
    for _ in range(x):
        seen("M5")
    else:
        seen("A3")
    while x > 1:
        seen("M6")
        break
    else:
        seen("M7")
    vals = [seen("M8") for _ in range(x)]
    pick = lambda: seen("M9")
    if x:
        pick()
    seen("A4")
    return y, z, vals
    seen("N1")


def both_leave(x):
    seen("A5")
    if x:
        return 1
    else:
        raise ValueError(x)
    seen("N2")


def calls_fail(x):
    seen("A6")
    if x > 1:
        fail("big")
        seen("N3")
    seen("M10")
    return x


def exits():
    seen("A7")
    sys.exit(3)
    seen("N4")


def tries(x):
    try:
        seen("A8")
        if x:
            raise KeyError(x)
        seen("M11")
    except KeyError:
        seen("M12")
    finally:
        seen("A9")
    seen("A10")
    try:
        return x
    finally:
        seen("A11")
    seen("N5")


def caught_all(x):
    try:
        raise ValueError(x)
        seen("N6")
    except Exception:
        seen("A12")
    seen("A13")
    try:
        raise LookupError(x)
    except KeyError:
        seen("N7")
    seen("N8")


def withs(x):
    with contextlib.suppress(ValueError):
        seen("A14")
        raise ValueError(x)
        seen("N9")
    seen("A15")
    with contextlib.nullcontext():
        return x
    seen("N10")


def loops(x):
    while True:
        seen("A16")
        if x:
            break
        x = 1
    seen("A17")


def matches(cmd):
    match cmd:
        case "go":
            seen("M13")
        case _:
            seen("M14")
    seen("A18")


def nested(x):
    def inner():
        seen("A25")
    if x:
        inner()
    seen("A19")


def stops():
    lib.stop(1)
    seen("N11")


def ticks():
    while True:
        yield 1


def lazy():
    ticks()
    seen("A26")


def _never_called():
    seen("N12")


class Box:
    seen("A21")

    def __init__(self, x):
        seen("A22")
        self.x = x

    def _unused(self):
        seen("N13")


def main(x):
    seen("A23")
    branches(x)
    both_leave(1)
    with contextlib.suppress(RuntimeError):
        calls_fail(x)
    tries(x)
    with contextlib.suppress(LookupError):
        caught_all(x)
    withs(x)
    loops(x)
    matches("go" if x else "stop")
    nested(x)
    Box(x)
    lib.public_api(x)
    lazy()
    if x > 5:
        stops()
    exits()


if __name__ == "__main__":
    seen("A24")
    main(int(sys.argv[1]))
