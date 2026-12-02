from pkg.models import make
import pkg.base

def run():
    log = print
    log(make(200))
    pkg.base.helper(1)
