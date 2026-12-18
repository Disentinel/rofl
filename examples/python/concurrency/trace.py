# Runs every case of src/app.py and prints what Python saw:
#   python3 -I trace.py src  ->  ran(Case);
#   never_ran(Case, Line)   a coroutine made at Line of app.py was never awaited (Python warns as it collects it)
#   never_ran(Case, Name)   the coroutine of the function Name, made by a library (a thread, an executor), never awaited
#   unkept(Case, Line)      a task made at Line of app.py: nobody awaited it, asked its result or hung a callback on it
#   lost(Case)              run twice at once (two tasks of a `race_`/`calm_` case gathered; the threads a `thread_`
#                           case starts), it leaves the module's state other than run one after the other (the
#                           threads run in turn, an executor of one worker): an update was lost
#   twice(Case)             run so, it starts the functions of store.py more often than one after the other: work was
#                           done twice where the second run would have found it done
#   acted(Case)             run so, it appends more lines to store.py's outbox than one after the other: an act
#                           outside the program was done twice
import asyncio, concurrent.futures, gc, importlib, inspect, os, sys, tempfile, threading, traceback, warnings
src = os.path.abspath(sys.argv[1])
os.chdir(tempfile.mkdtemp())
sys.path.insert(0, src)
APP = os.path.join(src, "app.py")
sys.set_coroutine_origin_tracking_depth(8)
import app

def at_app(frames):
    for f, line, *_ in frames:
        if f == APP:
            return line
    return None

made = []
class Tracked(asyncio.Task):
    def __init__(self, *a, **k):
        super().__init__(*a, **k)
        self.kept = False
        self.line = at_app((fr.filename, fr.lineno) for fr in reversed(traceback.extract_stack()))
        made.append(self)
    def __await__(self):
        self.kept = True
        return super().__await__()
    def add_done_callback(self, *a, **k):
        self.kept = True
        return super().add_done_callback(*a, **k)
    def result(self):
        self.kept = True
        return super().result()
    def cancel(self, *a, **k):
        self.kept = True
        return super().cancel(*a, **k)
def factory(loop, coro, **k):
    return Tracked(coro, loop=loop, **k)

def run(fn):
    if inspect.iscoroutinefunction(fn):
        async def main():
            asyncio.get_running_loop().set_task_factory(factory)
            await fn()
        asyncio.run(main())
    else:
        fn()

PLAIN = (int, float, str, list, dict, set, tuple, type(None))
def value(v):
    if isinstance(v, PLAIN):
        return repr(v)
    if type(v).__module__ in ("app", "store"):
        return value(vars(v))
    return None
def state(m):
    return {k: value(v) for k, v in vars(m).items() if not k.startswith("_")}

STORE = os.path.join(src, "store.py")
starts = [0]
def on_start(code, offset):
    if code.co_filename == STORE:
        starts[0] += 1
mon = sys.monitoring
mon.use_tool_id(mon.PROFILER_ID, "concurrency-trace")
mon.register_callback(mon.PROFILER_ID, mon.events.PY_START, on_start)

def outbox():
    try:
        with open("outbox.txt") as f:
            return len(f.readlines())
    except FileNotFoundError:
        return 0

def counted(name, serial):
    starts[0] = 0
    if os.path.exists("outbox.txt"):
        os.remove("outbox.txt")
    mon.set_events(mon.PROFILER_ID, mon.events.PY_START)
    try:
        st = twice(name, serial)
    finally:
        mon.set_events(mon.PROFILER_ID, 0)
    return st, starts[0], outbox()

def twice(name, serial):
    m = importlib.reload(app)
    fn = getattr(m, name)
    if name.startswith("thread_"):
        if serial:
            start, join, init = threading.Thread.start, threading.Thread.join, concurrent.futures.ThreadPoolExecutor.__init__
            def inline(t):
                t.ours = getattr(t._target, "__module__", "") in ("app", "store")
                return t.run() if t.ours else start(t)
            threading.Thread.start = inline
            threading.Thread.join = lambda t, *a: None if getattr(t, "ours", False) else join(t, *a)
            concurrent.futures.ThreadPoolExecutor.__init__ = lambda s, *a, **k: init(s, max_workers=1)
            try:
                fn()
            finally:
                threading.Thread.start, threading.Thread.join = start, join
                concurrent.futures.ThreadPoolExecutor.__init__ = init
        else:
            fn()
    else:
        async def both():
            if serial:
                await fn()
                await fn()
            else:
                await asyncio.gather(fn(), fn())
        asyncio.run(both())
    return state(m)

out = []
for name in sorted(vars(app)):
    if not name.startswith(("fail_", "ok_", "race_", "calm_", "thread_", "loop_", "serial_")):
        continue
    out.append(f'ran("{name}").')
    made.clear()
    with warnings.catch_warnings(record=True) as ws:
        warnings.simplefilter("always")
        run(getattr(app, name))
        gc.collect()
    for w in ws:
        coro = getattr(w, "source", None)
        if inspect.iscoroutine(coro):
            line = at_app(coro.cr_origin or ())
            out.append(f'never_ran("{name}", {line}).' if line else f'never_ran("{name}", "{coro.cr_code.co_name}").')
    for t in made:
        if not t.kept and t.line:
            out.append(f'unkept("{name}", {t.line}).')
    if name.startswith(("race_", "calm_", "thread_")):
        (both, n_both, o_both), (one, n_one, o_one) = counted(name, False), counted(name, True)
        if both != one:
            out.append(f'lost("{name}").')
        if n_both > n_one:
            out.append(f'twice("{name}").')
        if o_both > o_one:
            out.append(f'acted("{name}").')
print("\n".join(sorted(set(out), key=out.index)))
