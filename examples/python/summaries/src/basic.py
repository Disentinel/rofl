import os
import shutil


def ident(x):
    return x


def pick(a, b=None, key=None):
    return key


def via(y):
    return ident(y)


def drop(z):
    ident(z)
    return "K"


def length(s):
    return len(s)


def first(*args):
    return args[0]


def option(**kw):
    return kw["k"]


def remove(p):
    os.remove(p)


def clean(q):
    remove(q)


def backup(src, dst):
    shutil.copy(src, dst)


def last(xs, acc):
    if not xs:
        return acc
    return last(xs[1:], acc)


def even(n, v):
    if n == 0:
        return v
    return odd(n - 1, v)


def odd(n, v):
    if n == 0:
        return v
    return even(n - 1, v)
