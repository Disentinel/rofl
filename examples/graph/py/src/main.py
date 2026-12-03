from pkg.models import make, build
import pkg.base

def run():
    log = print
    log(make(200))
    build(1).ok()
    pkg.base.helper(1)
