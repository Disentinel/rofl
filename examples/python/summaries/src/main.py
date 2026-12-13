import tempfile
import os
from basic import ident, pick, via, drop, length, first, option, remove, clean, backup, last, even
from store import Store, add


def run():
    d = tempfile.mkdtemp()
    p1 = os.path.join(d, "a")
    open(p1, "w").close()
    ident("X1")
    pick("X2", "X3", key="X4")
    via("X5")
    drop("X6")
    length("X7")
    first("X8", "X9")
    option(k="X10", j="X11")
    remove(p1)
    p2 = os.path.join(d, "b")
    open(p2, "w").close()
    clean(p2)
    p3 = os.path.join(d, "c")
    open(p3, "w").close()
    backup(p3, os.path.join(d, "e"))
    last(["X12", "X13"], "X14")
    even(3, "X15")
    s = Store("X16")
    s.put("X17")
    s.get()
    s.twice("X18")
    s.keep("X19")
    add("X20", "X21")
