# Runs every case of src/app.py and prints what Python saw:
#   python3 -I trace.py src  ->  ran(Case); escaped(Case, Class) for the class that left the case and each of its bases;
#   rethrown(Case, How) when it left from a handler: the exception the handler took (same), a new one raised `from` it
#   (chained) or a new one raised while handling it (wrapped); handled(File, Line) for each `except` (by its line) whose
#   body ran; unhandled(Case, thread) for an exception that ended a thread the case started
import ast, os, sys, threading
src = os.path.abspath(sys.argv[1])
sys.path.insert(0, src)
bodies = {}
for name in os.listdir(src):
    if name.endswith(".py"):
        tree = ast.parse(open(os.path.join(src, name)).read())
        for h in ast.walk(tree):
            if isinstance(h, ast.ExceptHandler):
                bodies[(os.path.join(src, name), h.body[0].lineno)] = (name, h.lineno)
import app
mon = sys.monitoring
TOOL = mon.PROFILER_ID
mon.use_tool_id(TOOL, "errors-trace")
handled = set()
caught = []
def on_line(code, line):
    h = bodies.get((code.co_filename, line))
    if h:
        handled.add(h)
        caught.append(sys.exception())
mon.register_callback(TOOL, mon.events.LINE, on_line)
mon.set_events(TOOL, mon.events.LINE)
dead = []
threading.excepthook = lambda a: dead.append(a.exc_value)
out = []
for name in sorted(vars(app)):
    if not name.startswith(("fail_", "ok_", "thread_")):
        continue
    out.append(f'ran("{name}").')
    caught.clear()
    dead.clear()
    try:
        getattr(app, name)()
    except BaseException as e:
        for c in type(e).__mro__[:-1]:
            out.append(f'escaped("{name}", "{c.__name__}").')
        if any(e is x for x in caught):
            out.append(f'rethrown("{name}", same).')
        elif e.__cause__ is not None:
            out.append(f'rethrown("{name}", chained).')
        elif e.__context__ is not None:
            out.append(f'rethrown("{name}", wrapped).')
    if dead:
        out.append(f'unhandled("{name}", thread).')
mon.set_events(TOOL, 0)
for f, l in sorted(handled):
    out.append(f'handled("{f}", {l}).')
print("\n".join(out))
