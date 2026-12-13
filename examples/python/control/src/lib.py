from probe import seen

seen("A20")


def fail(msg):
    raise RuntimeError(msg)


def stop(code):
    if code:
        raise SystemExit(code)
    raise SystemExit(0)


def public_api(x):
    return _scale(x)


def _scale(x):
    return x * 2


def _orphan():
    seen("N20")
    return 0
