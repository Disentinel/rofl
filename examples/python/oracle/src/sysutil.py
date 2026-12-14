# Process and file chores in the manner of pip's and setuptools' utilities: each reaches outside.
import os
import sys
import time
import shutil
import subprocess
import tempfile
import socket
import json
from pathlib import Path


def read_config(path):
    with open(path) as f:
        return json.load(f)


def write_lines(path, lines):
    with open(path, "w") as f:
        f.writelines(lines)


def home_cache():
    return os.path.join(os.environ.get("XDG_CACHE_HOME", os.path.expanduser("~/.cache")), "app")


def rotate(path):
    if os.path.exists(path):
        shutil.move(path, path + ".1")


def git_head():
    return subprocess.check_output(["git", "rev-parse", "HEAD"]).decode().strip()


def elapsed(fn):
    start = time.monotonic()
    fn()
    return time.monotonic() - start


def warn(msg):
    sys.stderr.write(msg + "\n")


def scratch():
    return tempfile.mkdtemp(prefix="build-")


def resolve(host):
    return socket.gethostbyname(host)


def ask_name():
    return input("name: ")


def banner(title):
    print(title.center(40, "="))


def quit_with(code):
    sys.exit(code)


def load_all(paths):
    return [read_config(p) for p in paths]
