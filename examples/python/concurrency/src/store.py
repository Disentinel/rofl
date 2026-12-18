import asyncio


async def save(key):
    await asyncio.sleep(0)
    return key


async def load(key):
    await asyncio.sleep(0)
    return 1


async def fetch(url):
    await asyncio.sleep(0)
    return url + "!"


async def to_list(x):
    await asyncio.sleep(0)
    return list(x or [])


async def work():
    await asyncio.sleep(0)


class Account:
    def __init__(self, balance):
        self.balance = balance
        self.cached = None
        self.notified = False
        self.conf = None

    async def withdraw(self, amount):
        if self.balance >= amount:
            await asyncio.sleep(0)
            self.balance -= amount


OUTBOX = "outbox.txt"


async def notify(text):
    await asyncio.sleep(0)
    with open(OUTBOX, "a") as f:
        f.write(text + "\n")


async def read_conf():
    await asyncio.sleep(0)
    with open(__file__) as f:
        return len(f.read())
