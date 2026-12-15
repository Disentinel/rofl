"""Runs every case of src/ (a public static method Tainted* or Clean* of App.Cases, and Tool.Main) in a .NET process of
its own under strace, with each outside input marked, and prints the lines of expected.rofl: ran(Case) and
reached(Case, Sink, Source).

    python3 -I trace.py            (from examples/csharp/taint; needs dotnet 10 and strace)

A command is a marker in the argv of an execve, a path one in the path of an open, an unlink or a mkdir; verify/Run.cs
sees the rest (SQL, a request, a type name, a document deserialized)."""
import os, re, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
MARKS = {"zqenvq": "env", "zqstdinq": "stdin", "zqargvq": "argv", "zqfileq": "file", "zqnetq": "network"}
CALLS = {"execve": "command", "openat": "path", "open": "path", "unlink": "path", "unlinkat": "path", "mkdir": "path",
         "mkdirat": "path", "creat": "path"}
DOTNET = shutil.which("dotnet") or os.path.expanduser("~/.dotnet/dotnet")


def cases():
    for name in sorted(os.listdir(os.path.join(HERE, "src", "App"))):
        text = open(os.path.join(HERE, "src", "App", name)).read()
        cls = re.search(r"class (\w+)", text).group(1)
        for m in re.findall(r"public static void ((?:Tainted|Clean)\w*|Main)\(", text):
            yield cls, m


def run(dll, cls, method):
    work = tempfile.mkdtemp()
    log = os.path.join(work, "strace.txt")
    os.mkdir(os.path.join(work, "tmp"))
    open(os.path.join(work, "tmp", "zqenvq"), "w").close()
    env = dict(os.environ, NAME="zqenvq", OUT="zqenvq.out", NUM="7")
    p = subprocess.run(["strace", "-f", "-s", "512", "-o", log, "-e", "trace=" + ",".join(CALLS), DOTNET, dll, cls, method],
                       input="zqstdinq\n", capture_output=True, text=True, cwd=work, env=env, timeout=60)
    hits = set()
    for line in p.stdout.splitlines():
        if line.startswith("hit "):
            _, kind, mark = line.split()
            hits.add((kind, MARKS[mark]))
        elif line.startswith("threw "):
            print(cls, method, line, file=sys.stderr)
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
    out = tempfile.mkdtemp()
    subprocess.run([DOTNET, "build", os.path.join(HERE, "verify", "Run.csproj"), "-c", "Release", "-o", out, "-v", "q",
                    "-nologo"], check=True, capture_output=True)
    dll = os.path.join(out, "Run.dll")
    ran, reached = [], []
    for cls, m in cases():
        ran.append(m)
        for kind, src in sorted(run(dll, cls, m)):
            reached.append((m, kind, src))
    for c in sorted(ran):
        print(f'ran("{c}").')
    for c, k, s in sorted(reached):
        print(f'reached("{c}", {k}, {s}).')


if __name__ == "__main__":
    sys.exit(main())
