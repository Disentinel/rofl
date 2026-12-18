# Runs every case of src/app.py with each outside input marked and prints what reached a sink:
#   python3 -I trace.py src    ->  ran(Case, SinkKind, SourceKind) lines, and ran(Case) for every case run
import builtins, io, os, re, sqlite3, sys, tempfile, urllib.request
src = os.path.abspath(sys.argv[1])
work = tempfile.mkdtemp()
os.chdir(work)
with open("q.txt", "w") as f:
    f.write("TAINTfile")
MARKS = {"TAINTenv": "env", "TAINTargv": "argv", "TAINTstdin": "stdin", "TAINTfile": "file", "TAINTnet": "network"}
seen = set()
class Stop(Exception):
    pass
def case():
    f = sys._getframe(1)
    while f:
        if f.f_code.co_name.startswith(("tainted_", "clean_")):
            return f.f_code.co_name
        f = f.f_back
def unquoted(kind, what):
    # a command string the shell reads: what stands inside single quotes (shlex.quote) is a word, not a command
    if kind == "command" and isinstance(what, tuple) and len(what) > 1:
        argv = what[1]
        if isinstance(argv, (list, tuple)) and len(argv) == 3 and argv[1] == "-c":
            argv = argv[2]
        if isinstance(argv, str):
            return re.sub(r"'[^']*'", "", argv)
    if kind == "command" and isinstance(what, tuple) and len(what) == 1 and isinstance(what[0], str):
        return re.sub(r"'[^']*'", "", what[0])
    return repr(what)
def reached(kind, what):
    c = case()
    if c is None:
        return False
    text = unquoted(kind, what)
    for m, k in MARKS.items():
        if m in text:
            seen.add((c, kind, k))
    return True
SINKS = {"subprocess.Popen": "command", "os.system": "command", "os.exec": "command", "os.posix_spawn": "command",
         "compile": "code", "exec": "code", "open": "path", "os.remove": "path", "urllib.Request": "request"}
def audit(ev, args):
    k = SINKS.get(ev)
    if k is None:
        return
    if ev == "open" and not any(m in repr(args[0]) for m in MARKS):
        return
    if ev == "compile" and not any(m in repr(args) for m in MARKS):
        return
    if reached(k, args):
        raise Stop(ev)
sys.addaudithook(audit)
os.environ.update(DATA_DIR="TAINTenv", TMP_FILE="TAINTenv", CMD="TAINTenv")
sys.argv = ["app", "TAINTargv"]
builtins.input = lambda *a: "TAINTstdin; id"
real_urlopen = urllib.request.urlopen
def urlopen(url, *a, **k):
    if reached("request", url) and any(m in url for m in MARKS):
        raise Stop("urlopen")
    return io.BytesIO(b"TAINTnet")
urllib.request.urlopen = urlopen
real_connect = sqlite3.connect
def connect(*a, **k):
    con = real_connect(*a, **k)
    con.set_trace_callback(lambda sql: reached("sql", sql))
    return con
sqlite3.connect = connect
sys.path.insert(0, src)
import app
for name in sorted(vars(app)):
    if name.startswith(("tainted_", "clean_")):
        print(f'ran("{name}").')
        try:
            getattr(app, name)()
        except Exception:
            pass
for c, k, s in sorted(seen):
    print(f'reached("{c}", {k}, {s}).')
