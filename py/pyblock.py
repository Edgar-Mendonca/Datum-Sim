"""Datum Sim's Python block (0.6.5): the engine starts one of these per Python block when a run
first needs it. Lines in: {"load": code, "width": n}, then {"t": t, "u": [...]} for each call.
Lines out: {"ok": true}, {"y": [...]}, or {"error": "..."}.

The code defines f(t, u): t is the time in seconds and u the block's input as a NumPy array; it
returns a number, or a list or array of `width` numbers. numpy (np) and math are ready. With a
sample time, f is called once per sample in order, so it may keep state in globals.
"""
import json
import math
import sys
import traceback

_wire = sys.stdout
sys.stdout = sys.stderr  # prints in f must not break the protocol


def _send(obj):
    _wire.write(json.dumps(obj) + "\n")
    _wire.flush()


def _err(e):
    tb = traceback.extract_tb(e.__traceback__)
    tb = [f for f in tb if f.filename == "<Python block>"]
    return "".join(traceback.format_list(tb)) + "".join(traceback.format_exception_only(type(e), e)).strip()


def main():
    try:
        import numpy as np
    except ImportError:  # said on the first request, instead of the process dying unexplained
        np = None
    f, width = None, 1
    for line in sys.stdin:
        q = json.loads(line)
        try:
            if np is None:
                raise ImportError(f"the Python block needs numpy, and this Python has none ({sys.executable}); set DATUM_PYTHON to a Python with numpy")
            if "load" in q:
                width = int(q.get("width", 1))
                ns = {"np": np, "math": math, "__name__": "__pyblock__"}
                exec(compile(q["load"], "<Python block>", "exec"), ns)
                f = ns.get("f")
                if not callable(f):
                    raise NameError("the code must define a function f(t, u)")
                _send({"ok": True})
                continue
            y = f(q["t"], np.asarray(q["u"], dtype=float))
            y = np.atleast_1d(np.asarray(y, dtype=float)).ravel()
            if y.size != width:
                raise ValueError(f"f returned {y.size} value{'s' if y.size != 1 else ''}; the block's output width is {width}")
            if not np.all(np.isfinite(y)):
                raise ValueError(f"f returned {y.tolist()} at t = {q['t']:g}")
            _send({"y": y.tolist()})
        except Exception as e:  # the engine stops the run with this message
            _send({"error": _err(e)})


if __name__ == "__main__":
    main()
