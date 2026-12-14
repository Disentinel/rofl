import socket
from .store import Store


class Client:
    def __init__(self, host):
        self.sock = socket.create_connection((host, 80))


def fetch(host):
    c = Client(host)
    s = Store(host)
    return c, s
