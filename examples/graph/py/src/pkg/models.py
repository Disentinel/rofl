import os
from .base import Base, helper as h

class Response(Base):
    def __init__(self, code):
        self.code = code

    def ok(self):
        return self.check(self.code) and h(self.code)

def make(code):
    r = Response(code)
    return r.ok()

def build(code) -> Response:
    return Response(code)
