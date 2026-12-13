import sys, os
src = sys.argv[1]
sys.path.insert(0, src)
seen = set()
frames = {}  # id(frame) -> (qual, {value: input})
def qual(f):
    co = f.f_code
    mod = os.path.splitext(os.path.basename(co.co_filename))[0]
    q = co.co_qualname.replace(".<locals>", "")
    return mod + "." + q
def inputs(f):
    co = f.f_code
    n = co.co_argcount + co.co_kwonlyargcount
    names = list(co.co_varnames[:n])
    loc = f.f_locals
    out = {}
    for nm in names:
        v = loc.get(nm)
        if isinstance(v, str): out.setdefault(v, nm)
    i = n
    if co.co_flags & 4:
        for v in loc.get(co.co_varnames[i], ()):
            if isinstance(v, str): out.setdefault(v, co.co_varnames[i] + "[]")
        i += 1
    if co.co_flags & 8:
        for v in loc.get(co.co_varnames[i], {}).values():
            if isinstance(v, str): out.setdefault(v, co.co_varnames[i] + "[]")
    slf = loc.get("self")
    if slf is not None and names and names[0] == "self":
        for k, v in vars(slf).items():
            if isinstance(v, str): out.setdefault(v, f"{type(slf).__module__}.{type(slf).__name__}.{k}")
    return out
def tracer(f, ev, arg):
    if not f.f_code.co_filename.startswith(src): return None
    if ev == "call":
        frames[id(f)] = (qual(f), inputs(f), f.f_locals.get("self"))
        return tracer
    if ev == "return" and id(f) in frames:
        q, ins, slf = frames.pop(id(f))
        if isinstance(arg, str) and arg in ins: seen.add((q, ins[arg], "result"))
        if slf is not None:
            for k, v in vars(slf).items():
                if isinstance(v, str) and v in ins and "." not in ins[v]:
                    seen.add((q, ins[v], f"{type(slf).__module__}.{type(slf).__name__}.{k}"))
    return tracer
EFFECTS = {"os.remove": [("disk_delete", 0)], "shutil.copyfile": [("disk_read", None), ("disk_write", None)]}
def audit(ev, args):
    if ev not in EFFECTS: return
    f = sys._getframe(1)
    while f:
        if id(f) in frames:
            q, ins, _ = frames[id(f)]
            for i, a in enumerate(args[:2]):
                a = os.fspath(a) if isinstance(a, os.PathLike) else a
                if isinstance(a, str) and a in ins:
                    for e, _ in EFFECTS[ev]:
                        seen.add((q, ins[a], f"{e}@{i}"))
        f = f.f_back
sys.addaudithook(audit)
import main
sys.settrace(tracer)
main.run()
sys.settrace(None)
for s in sorted(seen): print(s)
