class Store:
    def __init__(self, v):
        self.v = v

    def put(self, item):
        self.item = item

    def get(self):
        return self.v

    def twice(self, t):
        return self.wrap(t)

    def wrap(self, w):
        return w

    def keep(self, k):
        self.put(k)


def logged(fn):
    def inner(*a, **kw):
        return fn(*a, **kw)
    return inner


@logged
def add(m, n):
    return m
