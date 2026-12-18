import os
import subprocess


def run(cmd):
    subprocess.call(cmd, shell=True)


def decorate(c):
    return "nice " + c


def spawn(*args):
    subprocess.run(args)


def ignore(x):
    os.system("ls")
    return len(x)


def run2(label, cmd):
    print(label)
    os.system(cmd)
