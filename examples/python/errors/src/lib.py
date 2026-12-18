import json


class AppError(Exception):
    pass


class ConfigError(AppError):
    pass


def parse(text):
    return int(text)


def check(n):
    if n < 0:
        raise ConfigError("negative")
    return n


def lookup(key):
    raise KeyError(key)


def safe_parse(text):
    try:
        return int(text)
    except ValueError:
        return 0


def work():
    return json.loads("{")


class Store:
    def __init__(self, path):
        self.path = path

    def load(self):
        with open(self.path) as f:
            return f.read()


class Quiet:
    def __enter__(self):
        return self

    def __exit__(self, kind, value, tb):
        return True
