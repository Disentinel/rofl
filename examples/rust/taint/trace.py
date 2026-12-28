"""Runs every case of src/cases.rs, src/checks.rs and src/ways.rs (a pub fn tainted_* or clean_*) in a process of its own under strace, with each
outside input marked, and prints the lines of expected.rofl: ran(Case) and reached(Case, Sink, Source).

    python3 -I trace.py            (from examples/rust/taint; needs cargo and strace)

A command is a marker in the argv of an execve, a path one in the path of an open, an unlink or a mkdir, a request a
connect to the port that stands for an input (the environment's ADDR is 127.0.0.1:18432), a foreign call a marker
verify/run.rs's zq_ffi prints. The network's input is what a server of this script on 18431 sends."""
import os, re, socket, subprocess, sys, tempfile, threading

HERE = os.path.dirname(os.path.abspath(__file__))
MARKS = {"zqenvq": "env", "zqstdinq": "stdin", "zqargvq": "argv", "zqfileq": "file", "zqnetq": "network"}
PORTS = {"18432": "env"}
CALLS = {"execve": "command", "openat": "path", "open": "path", "unlink": "path", "unlinkat": "path", "mkdir": "path",
         "mkdirat": "path", "creat": "path", "connect": "request"}


CHECKED = False   # a case of src/checks.rs is run: its input is marked together with its danger


def serve():
    s = socket.socket()
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind(("127.0.0.1", 18431))
    s.listen()
    while True:
        c, _ = s.accept()
        c.sendall(b"zqnetq\n")
        c.close()


# what came through a check and is dangerous no more: one name of a path, a word after `--`
def still(kind, args, mark):
    before = args[:args.index(mark)]
    if CHECKED and kind == "path":
        return ".." in before or before.endswith('"/')
    return '"--"' not in before


def run(exe, case):
    work = tempfile.mkdtemp()
    log = os.path.join(work, "strace.txt")
    os.mkdir(os.path.join(work, "tmp"))
    open(os.path.join(work, "tmp", "zqenvq"), "w").close()
    open(os.path.join(work, "input.txt"), "w").write("zqfileq\n")
    os.mkdir(os.path.join(work, "links"))
    os.symlink("../input.txt", os.path.join(work, "links", "zqfileq"))
    env = dict(os.environ, CASE=case, NAME="zqenvq", OUT="zqenvq.out", NUM="7", ADDR="127.0.0.1:18432",
               DOTS="tmp/../../zqenvq/x", ROOTED="/zqenvq/x", DASH="-zqenvq")
    p = subprocess.run(["strace", "-f", "-s", "512", "-o", log, "-e", "trace=" + ",".join(CALLS), exe, "zqargvq"],
                       input="zqstdinq\n", capture_output=True, text=True, cwd=work, env=env, timeout=60)
    if p.returncode != 0:
        print(case, "failed", p.stderr[-300:], file=sys.stderr)
    hits = set()
    for line in p.stdout.splitlines():
        if line.startswith("hit ffi "):
            hits |= {("ffi", src) for mark, src in MARKS.items() if mark in line}
    for line in open(log):
        m = re.match(r"\d+\s+(\w+)\((.*)", line)
        if not m or m.group(1) not in CALLS:
            continue
        call, args = m.groups()
        if call == "execve":
            if "/run\"" in args.split(",")[0]:
                continue
            args = args[args.find("["):args.find("]")]
        if call == "connect":
            port = re.search(r"htons\((\d+)\)", args)
            if port and port.group(1) in PORTS:
                hits.add(("request", PORTS[port.group(1)]))
            continue
        for mark, src in MARKS.items():
            if mark in args and still(CALLS[call], args, mark):
                hits.add((CALLS[call], src))
    return hits


def main():
    global CHECKED
    subprocess.run(["cargo", "build", "--release", "-q"], cwd=os.path.join(HERE, "verify"), check=True)
    exe = os.path.join(HERE, "verify", "target", "release", "run")
    threading.Thread(target=serve, daemon=True).start()
    cases, checked = [re.findall(r"pub fn ((?:tainted|clean)_\w+)\(", open(os.path.join(HERE, "src", f)).read())
                      for f in ("cases.rs", "checks.rs")]
    cases += checked + re.findall(r"pub fn ((?:tainted|clean)_\w+)\(", open(os.path.join(HERE, "src", "ways.rs")).read())
    reached = []
    for c in sorted(cases):
        CHECKED = c in checked
        reached += [(c, k, s) for k, s in sorted(run(exe, c))]
    for c in sorted(cases):
        print(f'ran("{c}").')
    for c, k, s in sorted(reached):
        print(f'reached("{c}", {k}, {s}).')


if __name__ == "__main__":
    sys.exit(main())
