import contextlib
import json
import subprocess
import sys
import threading

import lib

MISSING = "/nonexistent/rofl/errors/missing.txt"


def fail_raise():
    raise ValueError("bad")


def fail_int():
    return int("x")


def fail_json():
    return json.loads("{")


def fail_open():
    with open(MISSING) as f:
        return f.read()


def fail_helper():
    return lib.parse("x")


def fail_method():
    return lib.Store(MISSING).load()


def fail_custom():
    return lib.check(-1)


def fail_wrong_handler():
    try:
        return int("x")
    except KeyError:
        return 0


def fail_rethrow():
    try:
        return int("x")
    except ValueError:
        print("parse failed")
        raise


def fail_rethrow_name():
    try:
        return json.loads("{")
    except ValueError as e:
        raise e


def fail_chained():
    try:
        return open(MISSING).read()
    except OSError as e:
        raise RuntimeError("no config") from e


def fail_wrapped():
    try:
        return json.loads("{")
    except ValueError:
        raise lib.AppError("bad input")


def fail_in_handler():
    try:
        return int("x")
    except ValueError:
        return open(MISSING).read()


def fail_past_finally():
    try:
        return int("x")
    finally:
        print("cleanup")


def fail_subprocess():
    return subprocess.check_output([sys.executable, "-c", "raise SystemExit(3)"])


def fail_next():
    return next(iter([]))


def fail_exit():
    sys.exit(2)


def fail_nested_try():
    try:
        try:
            return int("x")
        except KeyError:
            return 1
    except OSError:
        return 2


def ok_caught():
    try:
        return int("x")
    except ValueError:
        return 0


def ok_base():
    try:
        return open(MISSING).read()
    except OSError:
        return ""


def ok_lookup_base():
    try:
        return lib.lookup("k")
    except LookupError:
        return None


def ok_exception():
    try:
        lib.check(-1)
    except Exception:
        pass


def ok_custom_base():
    try:
        return lib.check(-1)
    except lib.AppError:
        return 0


def ok_bare():
    try:
        sys.exit(1)
    except:
        pass


def ok_tuple():
    try:
        return json.loads("{")
    except (KeyError, ValueError):
        return None


def ok_suppress():
    with contextlib.suppress(OSError):
        return open(MISSING).read()


def ok_quiet_cm():
    with lib.Quiet():
        return int("x")


def ok_finally_return():
    try:
        return int("x")
    finally:
        return 1


def ok_helper_catches():
    return lib.safe_parse("x")


def ok_outer_catches():
    try:
        try:
            return int("x")
        except KeyError:
            return 1
    except ValueError:
        return 2


def thread_fails():
    t = threading.Thread(target=lib.work)
    t.start()
    t.join()
