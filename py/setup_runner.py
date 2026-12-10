"""The setup script runner (0.6.11): one runner for every entry point (the window, the command
line, the Python API), so a model gives the same inputs wherever it runs.

Started by the engine (crates/core/src/setup.rs) as `python -X utf8 setup_runner.py`. Each line
in is {"setup": code, "vars": {name: value}}; each line out is
{"overrides": {name: value}, "output": text, "error": null} or {"error": text}.

The script runs in a fresh namespace holding numpy (np), math and the python-control commands
(when installed) and the model variables' values for this run. Every model variable it gives a
new numeric value is used for that run; the model itself is not changed.
"""
import io
import json
import math
import sys
import traceback


def namespace():
    ns = {"__name__": "__setup__", "math": math}
    try:
        import numpy as np
        ns["np"] = np
    except ImportError:
        pass
    try:
        import control
        for k in ["tf", "ss", "feedback", "series", "parallel", "lqr", "place", "pole", "zero", "dcgain", "margin", "c2d", "ss2tf", "tf2ss", "minreal"]:
            if hasattr(control, k):
                ns[k] = getattr(control, k)
        ns["control"] = control
    except ImportError:
        pass
    return ns


def run_setup(code, seeds, base=None):
    """Run the setup script with the model variables' values; return the variables it changed."""
    ns = dict(base if base is not None else namespace())
    ns.update(seeds)
    exec(compile(code, "<setup script>", "exec"), ns)
    over = {}
    for k, v0 in seeds.items():
        v = ns.get(k, v0)
        if isinstance(v, bool):
            continue
        try:
            f = float(v)
        except (TypeError, ValueError):
            raise TypeError(f"The setup script made {k} a {type(v).__name__}; a model variable it sets must be a number") from None
        if f != v0:
            if not math.isfinite(f):
                raise ValueError(f"The setup script made {k} = {f}")
            over[k] = f
    return over


def main():
    out, err = sys.stdout, sys.stderr
    base = namespace()
    for line in sys.stdin:
        if not line.strip():
            continue
        q = json.loads(line)
        buf = io.StringIO()
        sys.stdout = sys.stderr = buf
        try:
            ans = {"overrides": run_setup(q["setup"], q.get("vars", {}), base), "error": None}
        except BaseException as e:  # report every failure instead of dying
            tb = [] if isinstance(e, SyntaxError) else traceback.extract_tb(e.__traceback__)
            tb = [f for f in tb if f.filename == "<setup script>"] or tb[-1:]
            ans = {"error": "".join(traceback.format_list(tb)) + "".join(traceback.format_exception_only(type(e), e))}
        finally:
            sys.stdout, sys.stderr = out, err
        ans["output"] = buf.getvalue()[-4000:]
        out.write(json.dumps(ans) + "\n")
        out.flush()


if __name__ == "__main__":
    main()
