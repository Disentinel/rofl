import os
import shlex
import sqlite3
import subprocess
import sys
import urllib.request

import helpers


class Job:
    def __init__(self, cmd):
        self.cmd = cmd

    def go(self):
        os.system(self.cmd)


class Quiet:
    def __init__(self, name):
        self.name = name
        self.cmd = "ls"

    def go(self):
        print(self.name)
        os.system(self.cmd)


def tainted_fstring_shell():
    name = input()
    subprocess.run(f"ls {name}", shell=True)


def tainted_input_eval():
    eval(input())


def tainted_env_open():
    open(os.environ["DATA_DIR"] + "/x.txt")


def tainted_getenv_remove():
    os.remove(os.getenv("TMP_FILE"))


def tainted_argv_system():
    os.system("echo " + sys.argv[1])


def tainted_helper():
    helpers.run(input())


def tainted_wrap():
    cmd = helpers.decorate(os.environ["CMD"])
    os.system(cmd)


def tainted_args():
    helpers.spawn("ls", "-l", input())


def tainted_file_sql():
    q = open("q.txt").read()
    con = sqlite3.connect(":memory:")
    con.execute("SELECT '%s'" % q)


def tainted_format_request():
    urllib.request.urlopen("http://example.invalid/?q={}".format(input()))


def tainted_network_open():
    data = urllib.request.urlopen("http://example.invalid/").read()
    open(data.decode())


def tainted_method_chain():
    name = input().strip().replace("..", "")
    os.system("rm " + name)


def tainted_list_args():
    subprocess.run(["grep", sys.argv[1], "f.txt"])


def tainted_field():
    Job(input()).go()


def tainted_path_join():
    open(os.path.join("/srv", input()))


def tainted_quote_path():
    open(shlex.quote(input()))


def clean_int():
    n = int(input())
    os.system("sleep %d" % n)


def clean_quote():
    subprocess.run("ls " + shlex.quote(input()), shell=True)


def clean_const():
    x = input()
    print(x)
    os.system("ls")


def clean_len():
    os.system("echo " + str(len(sys.argv[1])))


def clean_helper_drop():
    helpers.ignore(input())


def clean_other_arg():
    helpers.run2(input(), "ls")


def clean_field_other():
    Quiet(input()).go()
