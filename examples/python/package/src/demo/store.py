import os


def save(path, text):
    with open(path, "w") as f:
        f.write(text)


def _secret():
    return os.environ["HOME"]


class Store:
    def __init__(self, root):
        self.root = root
        self.home = _secret()

    def size(self):
        return len(self.root)


class Plain(Exception):
    pass


class Remote(Store):
    def push(self, x):
        return x.send()


class Failed(ValueError):
    def __init__(self, msg):
        super().__init__(msg)
        self.msg = msg


class Loud(Store):
    def __init__(self, root):
        super().__init__(root)


class Base:
    @classmethod
    def make(cls, p):
        return cls._build(p)


class Disk(Base):
    @classmethod
    def _build(cls, p):
        return open(p, "w")


def option(opts):
    return opts.setdefault("x", 1)


class Copy(Disk):
    def again(self, p):
        return type(self)._build(p)


def get(self):
    return self


def pick(**options):
    return options.get("x")
