import urllib3
import os
import sys
import time
import random
import socket
import shutil
import subprocess
import platform
import sqlite3
import urllib.request
from urllib.request import urlopen
import requests

def fetch(url):
    return requests.get(url).text

def save(path, data):
    with open(path, "w") as f:
        f.write(data)

def clean(path):
    os.remove(path)
    os.path.exists(path)

def run():
    subprocess.run(["ls"])
    return urlopen("http://x").read()

def legacy(url):
    return urllib.request.urlopen(url)

def sock(host):
    s = socket.create_connection((host, 80))
    return socket.gethostbyname(host)

def tree(a, b):
    shutil.copytree(a, b)
    shutil.rmtree(a)
    for name in os.listdir(b):
        os.makedirs(name)

def clock():
    time.sleep(1)
    return time.time()

def dice():
    return random.randint(1, 6)

def sysinfo():
    return platform.system(), os.cpu_count(), os.getenv("HOME")

def db():
    return sqlite3.connect("x.db")

def stop():
    sys.exit(1)

def pure(xs):
    return len(xs) + max(xs) + os.path.join("a", "b").count("a")

def main():
    save("a", fetch("http://y"))
    clean("a")
    print(os.environ.get("HOME"))

def raw(addr):
    s = socket.socket()
    s.connect(addr)
    sess = requests.Session()
    sess.get("http://z")

class Client:
    def __init__(self):
        self.pool = urllib3.PoolManager()

    def fetch(self, u):
        return self.pool.request("GET", u)


def env_home():
    return os.environ["HOME"]


def env_set(v):
    os.environ["HOME"] = v


def read_default(p):
    return open(p).read()


def read_bytes(p):
    return open(p, "rb").read()


def write_named(p):
    with open(p, mode="w") as f:
        f.write("x")


def complain(m):
    sys.stderr.write(m)
    print(m, file=sys.stderr)


def clock_ref():
    return [time.time]


def set_env(d):
    os.environ.update(d)
    del os.environ["OLD"]


def child_env(cmd):
    env = dict(os.environ)
    subprocess.run(cmd, env=os.environ)
    return env


def test_env(monkeypatch):
    monkeypatch.setenv("HOME", "/tmp")
    monkeypatch.setitem(os.environ, "LANG", "C")
    monkeypatch.setitem({}, "k", "v")
    monkeypatch.chdir("/tmp")
    os.umask(0o22)


def width(s):
    return len(s) + max(len(s), 1)


def apply(f, x):
    return f(x)
