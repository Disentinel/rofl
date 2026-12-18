import asyncio
import multiprocessing
import threading
import time
from concurrent.futures import ThreadPoolExecutor

from store import Account, fetch, load, notify, read_conf, save, to_list, work

hits = {}
total = 0
counter = 0
stats = {}
cache = {}
account = Account(100)
lock = asyncio.Lock()
tlock = threading.Lock()
background = set()


# ---------------------------------------------------------------- a coroutine nobody awaits

async def fail_forgot_await():
    save("a")


async def fail_forgot_sleep():
    asyncio.sleep(0.01)


async def ok_awaited():
    await save("a")


def make_save():
    return save("b")


async def ok_returned_awaited():
    await make_save()


# ---------------------------------------------------------------- a task nobody keeps

async def fail_task_dropped():
    asyncio.create_task(work())
    await asyncio.sleep(0.01)


async def fail_future_dropped():
    asyncio.ensure_future(work())
    await asyncio.sleep(0.01)


async def ok_task_kept():
    t = asyncio.create_task(work())
    await t


async def ok_task_in_set():
    t = asyncio.create_task(work())
    background.add(t)
    t.add_done_callback(background.discard)
    await asyncio.sleep(0.01)


async def ok_gather():
    await asyncio.gather(work(), work())


async def ok_task_group():
    async with asyncio.TaskGroup() as tg:
        tg.create_task(work())


# ---------------------------------------------------------------- an async function run where nobody awaits it

def fail_thread_runs_async():
    t = threading.Thread(target=save, args=("c",))
    t.start()
    t.join()


def fail_executor_runs_async():
    with ThreadPoolExecutor() as ex:
        ex.submit(save, "d")


async def ok_to_thread():
    await asyncio.to_thread(time.sleep, 0)


# ---------------------------------------------------------------- shared state written across an await

async def race_dict():
    n = hits.get("k", 0)
    await asyncio.sleep(0)
    hits["k"] = n + 1


async def race_global():
    global total
    total += await load("x")


async def race_attr():
    balance = account.balance
    await asyncio.sleep(0)
    account.balance = balance - 10


async def race_method():
    await account.withdraw(60)


async def race_cache_count():
    if "k" not in cache:
        cache["k"] = 0
    cache["k"] = cache["k"] + await load("k")


async def calm_memo():
    if "m" not in cache:
        v = await load("m")
        cache["m"] = v


async def calm_memo_return():
    if account.cached is not None:
        return account.cached
    n = await load("n")
    account.cached = n
    return n


async def calm_convert():
    if not isinstance(account.cached, list):
        account.cached = await to_list(account.cached)


async def calm_named_check():
    got = cache.get("s")
    if got:
        return got
    v = await load("s")
    cache["s"] = v
    return v


async def calm_blind():
    seen = hits.get("b")
    await asyncio.sleep(0)
    hits["b"] = 7
    return seen


async def calm_lock():
    async with lock:
        n = hits.get("l", 0)
        await asyncio.sleep(0)
        hits["l"] = n + 1


async def calm_read_after():
    await asyncio.sleep(0)
    hits["a"] = hits.get("a", 0) + 1


async def calm_local():
    seen = {}
    n = seen.get("k", 0)
    await asyncio.sleep(0)
    seen["k"] = n + 1
    return seen


# ---------------------------------------------------------------- threads over shared state

def bump():
    global counter
    for _ in range(20):
        v = counter
        time.sleep(0)
        counter = v + 1


def bump_locked():
    global counter
    for _ in range(20):
        with tlock:
            v = counter
            time.sleep(0)
            counter = v + 1


def count_key():
    for _ in range(20):
        v = stats.get("k", 0)
        time.sleep(0)
        stats["k"] = v + 1


def square(x):
    y = x * x
    return y


def thread_race_counter():
    ts = [threading.Thread(target=bump) for _ in range(2)]
    for t in ts:
        t.start()
    for t in ts:
        t.join()


def thread_race_dict():
    a = threading.Thread(target=count_key)
    b = threading.Thread(target=count_key)
    a.start()
    b.start()
    a.join()
    b.join()


def thread_race_executor():
    with ThreadPoolExecutor(max_workers=2) as ex:
        ex.submit(bump)
        ex.submit(bump)


def thread_calm_lock():
    ts = [threading.Thread(target=bump_locked) for _ in range(2)]
    for t in ts:
        t.start()
    for t in ts:
        t.join()


def thread_calm_local():
    with ThreadPoolExecutor(max_workers=2) as ex:
        return list(ex.map(square, range(4)))


def thread_calm_process():
    ps = [multiprocessing.Process(target=bump) for _ in range(2)]
    for p in ps:
        p.start()
    for p in ps:
        p.join()


# ---------------------------------------------------------------- awaits one after another

async def loop_fetch():
    out = []
    for u in ["a", "b", "c"]:
        out.append(await fetch(u))
    return out


async def calm_loop_carried():
    cursor = ""
    for _ in range(3):
        cursor = await fetch(cursor)
    return cursor


async def serial_two():
    a = await fetch("a")
    b = await fetch("b")
    return a + b


async def calm_serial_needed():
    a = await fetch("a")
    b = await fetch(a)
    return b


def ok_callback_later():
    loop = asyncio.new_event_loop()
    loop.call_soon(square, 3)
    loop.run_until_complete(asyncio.sleep(0))
    loop.close()


# ---------------------------------------------------------------- work done twice: outside the program, or not

async def race_notify():
    if not account.notified:
        await notify("hi")
        account.notified = True


async def calm_read_conf():
    if account.conf is None:
        account.conf = await read_conf()


async def calm_try_load():
    try:
        return account.loaded
    except AttributeError:
        account.loaded = await load("t")
        return account.loaded
