"""Runs every case of src/ (a public static method tainted* or clean* of a class, and Tool.main) in a JVM of its own under
strace, with each outside input marked, and prints the lines of expected.rofl: ran(Case) and reached(Case, Sink, Source).

    python3 -I trace.py            (from examples/java/taint; needs javac, java and strace)

A command is a marker in the argv of an execve, a path one in the path of an open, an unlink or a mkdir; verify/Run.java
sees the rest (SQL, a request, a class name, a deserialized object)."""
import os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
MARKS = {"zqenvq": "env", "zqstdinq": "stdin", "zqargvq": "argv", "zqfileq": "file", "zqnetq": "network"}
CALLS = {"execve": "command", "openat": "path", "open": "path", "unlink": "path", "unlinkat": "path", "mkdir": "path",
         "mkdirat": "path", "creat": "path"}


def cases():
    for name in sorted(os.listdir(os.path.join(HERE, "src", "app"))):
        text = open(os.path.join(HERE, "src", "app", name)).read()
        cls = name[:-5]
        for m in re.findall(r"public static void ((?:tainted|clean)\w*|main)\(", text):
            yield cls, m


def run(classes, cls, method):
    work = tempfile.mkdtemp()
    log = os.path.join(work, "strace.txt")
    os.mkdir(os.path.join(work, "tmp"))
    open(os.path.join(work, "tmp", "zqenvq"), "w").close()
    env = dict(os.environ, NAME="zqenvq", OUT="zqenvq.out", NUM="7")
    p = subprocess.run(["strace", "-f", "-s", "512", "-o", log, "-e", "trace=" + ",".join(CALLS),
                        "java", "-cp", classes, "Run", cls, method],
                       input="zqstdinq\n", capture_output=True, text=True, cwd=work, env=env, timeout=60)
    hits = set()
    for line in p.stdout.splitlines():
        if line.startswith("hit "):
            _, kind, mark = line.split()
            hits.add((kind, MARKS[mark]))
    for line in open(log):
        m = re.match(r"\d+\s+(\w+)\((.*)", line)
        if not m or m.group(1) not in CALLS:
            continue
        args = m.group(2)
        if m.group(1) == "execve":
            args = args[args.find("["):args.find("]")]
        for mark, src in MARKS.items():
            if mark in args:
                hits.add((CALLS[m.group(1)], src))
    return hits


def main():
    classes = tempfile.mkdtemp()
    sources = [os.path.join(HERE, "src", "app", f) for f in os.listdir(os.path.join(HERE, "src", "app"))]
    subprocess.run(["javac", "-nowarn", "-d", classes, *sources, os.path.join(HERE, "verify", "Run.java")], check=True,
                   capture_output=True)
    ran, reached = [], []
    for cls, m in cases():
        case = m
        ran.append(case)
        for kind, src in sorted(run(classes, cls, m)):
            reached.append((case, kind, src))
    for c in sorted(ran):
        print(f'ran("{c}").')
    for c, k, s in sorted(reached):
        print(f'reached("{c}", {k}, {s}).')


if __name__ == "__main__":
    sys.exit(main())
