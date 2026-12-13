from util import Box, ident, pick
import util
import config
from config import NAME


def run():
    t1 = "T1"
    a, b = t1, "T2"
    c = ident(a)
    box = Box(c)
    d = box.get()
    e = pick(1, 2, key=b)
    f = util.ident("T3")
    box.put(f)
    g = box.item
    pick(0, 0, "T5", other="T7")
    n = NAME
    m = config.NAME
    s = box.twice("T8")
    return d


def quiet():
    q = "T9"
    r = q
    return 0
