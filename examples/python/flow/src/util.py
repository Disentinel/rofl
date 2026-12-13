class Box:
    def __init__(self, val):
        self.val = val

    def get(self):
        return self.val

    def put(self, item):
        self.item = item

    def twice(self, v):
        return self.wrap(v)

    def wrap(self, w):
        return w


def ident(x):
    return x


def pick(a, b=None, *rest, key=None, **opts):
    return key
