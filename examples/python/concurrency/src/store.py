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


async def work():
    await asyncio.sleep(0)


class Account:
    def __init__(self, balance):
        self.balance = balance

    async def withdraw(self, amount):
        if self.balance >= amount:
            await asyncio.sleep(0)
            self.balance -= amount
