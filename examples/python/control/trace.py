"""Run src/app.py as Python runs it and check expected.rofl against what ran: python3 -I trace.py"""
import ast, os, re, subprocess, sys, json

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "src")
RUN = r'''
import sys, json, runpy
sys.path.insert(0, sys.argv[2])
import probe
SRC = sys.argv[2]
entered, returned = set(), set()
mon = sys.monitoring
mon.use_tool_id(mon.PROFILER_ID, "trace")
def key(code):
    return (code.co_filename, code.co_firstlineno)
def start(code, off):
    if code.co_filename.startswith(SRC):
        entered.add(key(code))
def ret(code, off, val):
    if code.co_filename.startswith(SRC):
        returned.add(key(code))
mon.register_callback(mon.PROFILER_ID, mon.events.PY_START, start)
mon.register_callback(mon.PROFILER_ID, mon.events.PY_RETURN, ret)
mon.set_events(mon.PROFILER_ID, mon.events.PY_START | mon.events.PY_RETURN)
sys.argv = ["app.py", sys.argv[1]]
try:
    runpy.run_path(SRC + "/app.py", run_name="__main__")
except SystemExit:
    pass
mon.set_events(mon.PROFILER_ID, 0)
print(json.dumps({"seen": probe.SEEN, "entered": sorted(entered), "returned": sorted(returned)}))
'''


def defs():
    """each def by (file, first line) -> module.Class.name, each probe tag -> the def around it (or the module)"""
    names, around = {}, {}
    for f in sorted(os.listdir(SRC)):
        if not f.endswith(".py"):
            continue
        path, mod = os.path.join(SRC, f), f[:-3]
        tree = ast.parse(open(path).read())

        def walk(node, qual, fn):
            for c in ast.iter_child_nodes(node):
                if isinstance(c, (ast.FunctionDef, ast.ClassDef)):
                    q = qual + "." + c.name
                    if isinstance(c, ast.FunctionDef):
                        line = c.decorator_list[0].lineno if c.decorator_list else c.lineno
                        names[(path, line)] = q
                        walk(c, q, q)
                    else:
                        walk(c, q, fn)
                elif isinstance(c, ast.Call) and getattr(c.func, "id", None) == "seen":
                    around[c.args[0].value] = fn
                    walk(c, qual, fn)
                else:
                    walk(c, qual, fn)
        walk(tree, mod, mod)
    return names, around


def main():
    names, around = defs()
    runs, returned = [], set()
    for x in ("0", "1", "2", "6"):
        out = subprocess.run([sys.executable, "-I", "-c", RUN, x, SRC], cwd=SRC, capture_output=True, text=True, check=True)
        r = json.loads(out.stdout.splitlines()[-1])
        runs.append((set(r["seen"]), {names[tuple(e)] for e in r["entered"] if tuple(e) in names}))
        returned |= {names[tuple(e)] for e in r["returned"] if tuple(e) in names}
    text = open(os.path.join(HERE, "expected.rofl")).read()
    bad = []
    said = set()
    for kind, arg in re.findall(r'\b(always|maybe|never|raises|reached|unreached)\("([^"]+)"\)', text):
        if kind in ("always", "maybe", "never"):
            said.add(arg)
            fn = around.get(arg)
            if fn is None:
                bad.append(f"{arg}: no such probe"); continue
            ran_when = [arg in seen for seen, ent in runs if fn in ent or "." not in fn]
            ok = {"always": ran_when and all(ran_when), "never": not any(arg in s for s, _ in runs),
                  "maybe": not all(ran_when)}[kind]
            if not ok:
                bad.append(f"{kind}({arg}): ran {ran_when} in {fn}")
        elif kind == "raises":
            if arg in returned or not any(arg in ent for _, ent in runs):
                bad.append(f"raises({arg}): returned, or never entered")
        elif kind == "reached":
            if not all(arg in ent for _, ent in runs):
                bad.append(f"reached({arg}) not entered on every run")
        elif kind == "unreached":
            if any(arg in ent for _, ent in runs):
                bad.append(f"unreached({arg}) entered")
    missing = set(around) - said
    for t in sorted(missing):
        bad.append(f"{t}: a probe expected.rofl does not judge")
    print(f"{len(said)} probes, {len(runs)} runs")
    for b in bad:
        print("WRONG", b)
    sys.exit(1 if bad else 0)


main()
