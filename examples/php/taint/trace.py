"""Runs every case of src/ (a public static method tainted* or clean* of App\\Cases) in a php process of its own under
strace, with each outside input marked, and prints the lines of expected.rofl: ran(Case) and reached(Case, Sink, Source).

    python3 -I trace.py            (from examples/php/taint; needs php 8 with pdo_sqlite and sqlite3, and strace)

A command is a marker in the text a shell is handed (`sh -c ..`, how PHP runs every command of the cases) outside single
quotes: what is quoted is a word of the command, not more of it; a path one in the path of an open, an unlink, a mkdir or a rename; verify/run.php sees the rest (SQL, code, a
document deserialized, a header, a request, the page)."""
import os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
MARKS = {"zqenvq": "env", "zqstdinq": "stdin", "zqfileq": "file", "zqnetq": "network"}
CALLS = {"execve": "command", "openat": "path", "open": "path", "unlink": "path", "unlinkat": "path", "mkdir": "path",
         "mkdirat": "path", "creat": "path", "rename": "path", "renameat": "path", "renameat2": "path"}


def cases():
    text = open(os.path.join(HERE, "src", "App", "Cases.php")).read()
    return re.findall(r"public static function ((?:tainted|clean)\w*)\(", text)


def command(args):
    argv = re.findall(r'"((?:[^"\\]|\\.)*)"', args[args.find("["):args.find("]")])
    if argv and argv[0] in ("sh", "/bin/sh") and "-c" in argv:
        return re.sub(r"'[^']*'", "", argv[-1])
    return ""


def run(case):
    work = tempfile.mkdtemp()
    log = os.path.join(work, "strace.txt")
    with open(os.path.join(work, "data.txt"), "w") as f:
        f.write("zqfileq\n")
    env = dict(os.environ, NAME="zqenvq")
    p = subprocess.run(["strace", "-f", "-s", "512", "-o", log, "-e", "trace=" + ",".join(CALLS), "php",
                        os.path.join(HERE, "verify", "run.php"), case],
                       input="zqstdinq\n", capture_output=True, text=True, cwd=work, env=env, timeout=60)
    hits = set()
    for line in p.stdout.splitlines():
        if line.startswith("hit "):
            _, kind, mark = line.split()
            hits.add((kind, MARKS[mark]))
    for line in p.stderr.splitlines():
        if line.startswith("threw "):
            print(case, line, file=sys.stderr)
    for line in open(log):
        m = re.match(r"\d+\s+(\w+)\((.*)", line)
        if not m or m.group(1) not in CALLS:
            continue
        args = command(m.group(2)) if m.group(1) == "execve" else m.group(2)
        for mark, src in MARKS.items():
            if mark in args:
                hits.add((CALLS[m.group(1)], src))
    return hits


def main():
    ran, reached = [], []
    for c in cases():
        ran.append(c)
        for kind, src in sorted(run(c)):
            reached.append((c, kind, src))
    for c in sorted(ran):
        print(f'ran("{c}").')
    for c, k, s in sorted(reached):
        print(f'reached("{c}", {k}, {s}).')


if __name__ == "__main__":
    sys.exit(main())
