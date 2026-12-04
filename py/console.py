"""Datum Sim's Python console (0.6.2): one process the app starts when the console is first used,
kept until it is stopped or restarted. Each line from the app is {"id": .., "code": ".."}; the code
runs in one namespace that lasts for the session, and the console answers with lines:

  {"id": .., "out": "text"}                     printed output, as it comes
  {"id": .., "plot": {...}}                     a figure for the console's plot area
  {"id": .., "model": {"cmd": ..}, "mid": n}    a request on the open model; the app answers on
                                                stdin with {"mid": n, "ok": .., "result" | "error"}
  {"id": .., "done": true, "result": "repr", "error": "traceback"}

The namespace holds `model` (the window's open model, as the Python API's Model: variables,
parameters, run settings, run, sweep), numpy as `np`, the control commands (tf, ss, feedback,
lqr, step, bode …) and `plot`. Everything is local: the console sends nothing anywhere but the app.
"""
import ast
import json
import math
import os
import sys
import traceback

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

_wire = sys.stdout  # the protocol; print() goes through _Out instead
_cur = {"id": None}
_mid = [0]


def _send(obj):
    _wire.write(json.dumps(obj, allow_nan=False, default=str) + "\n")
    _wire.flush()


class _Out:
    """print() and errors from the code: sent to the app as they come."""

    def __init__(self, err=False):
        self.err = err

    def write(self, s):
        if s:
            _send({"id": _cur["id"], "out": s, **({"err": True} if self.err else {})})
        return len(s)

    def flush(self):
        pass

    def isatty(self):
        return False


class _AppEngine:
    """The Python API's engine, answered by the app on its open model instead of datum-sim-cli."""

    def ask(self, cmd, **args):
        _mid[0] += 1
        _send({"id": _cur["id"], "model": {"cmd": cmd, **args}, "mid": _mid[0]})
        line = sys.stdin.readline()
        if not line:
            raise SystemExit(0)
        a = json.loads(line)
        if not a.get("ok"):
            from datum_sim.api import DatumSimError
            raise DatumSimError(a.get("error", "unknown error"))
        return a["result"]

    def close(self):
        pass


def _model():
    from datum_sim.api import Model

    class AppModel(Model):
        """The model in the window. Changes are edits of the open model: they show on the diagram
        and Undo takes them back. Open, start and save models from the File page."""

        def __init__(self):  # noqa: D107 (no engine process: the app answers)
            self._e = _AppEngine()

        def close(self):
            pass

        def __repr__(self):
            i = self.info()
            return f"<model {i['name']!r}: {len(i['blocks'])} blocks, variables {', '.join(v['name'] for v in i['vars']) or 'none'}>"

        @property
        def vars(self):
            """Model variables as a dict you can change: model.vars["Kp"] = 3."""
            return _Vars(self)

    return AppModel()


class _Vars(dict):
    def __init__(self, m):
        super().__init__({v["name"]: v["expr"] for v in m.info()["vars"]})
        self._m = m

    def __setitem__(self, k, v):
        self._m.set(**{k: v})
        super().__setitem__(k, str(v))


def _thin(a, n=4000):
    """At most n points for a figure (every k-th; the last kept)."""
    import numpy as np
    a = np.asarray(a, dtype=float).ravel()
    if a.size <= n:
        return a
    k = math.ceil(a.size / n)
    return np.concatenate([a[::k], a[-1:]])


def _clean(v):
    return [None if not math.isfinite(x) else float(x) for x in v]


def plot(x, *ys, labels=None, title="", xlabel="", ylabel="", logx=False):
    """Draw a figure in the console: plot(t, y), plot(t, y1, y2, labels=["a", "b"]), or plot(y)."""
    import numpy as np
    if not ys:
        ys, x = (x,), np.arange(len(np.asarray(x)))
    x = np.asarray(x, dtype=float).ravel()
    series = []
    for k, y in enumerate(ys):
        y = np.asarray(y, dtype=float)
        rows = [y] if y.ndim == 1 else list(y)
        for r in rows:
            if r.size != x.size:
                raise ValueError(f"x has {x.size} points but a y has {r.size}")
            series.append(r)
    keep = _thin(np.arange(x.size)).astype(int)
    names = list(labels) if labels else [f"y{i + 1}" for i in range(len(series))]
    _send({"id": _cur["id"], "plot": {"title": title, "xlabel": xlabel, "ylabel": ylabel, "logx": bool(logx),
                                      "x": _clean(x[keep]), "series": [{"name": names[i] if i < len(names) else f"y{i + 1}", "y": _clean(s[keep])} for i, s in enumerate(series)]}})


def step(sys_, T=None, show=True):
    """Step response of an LTI system (tf, ss): returns (t, y) and draws it."""
    import control
    r = control.step_response(sys_, T=T)
    t, y = r.time, r.outputs
    if show:
        plot(t, y, title="Step response", xlabel="Time (s)")
    return t, y


def impulse(sys_, T=None, show=True):
    """Impulse response of an LTI system: returns (t, y) and draws it."""
    import control
    r = control.impulse_response(sys_, T=T)
    if show:
        plot(r.time, r.outputs, title="Impulse response", xlabel="Time (s)")
    return r.time, r.outputs


def bode(sys_, omega=None, show=True):
    """Bode plot of an LTI system: returns (magnitude, phase in degrees, ω in rad/s) and draws
    the magnitude in dB and the phase against ω."""
    import numpy as np
    import control
    r = control.frequency_response(sys_, omega)
    mag, ph, w = np.squeeze(r.magnitude), np.degrees(np.unwrap(np.squeeze(r.phase))), np.asarray(r.omega)
    if show:
        plot(w, 20 * np.log10(mag), title="Bode: magnitude", xlabel="ω (rad/s)", ylabel="dB", logx=True)
        plot(w, ph, title="Bode: phase", xlabel="ω (rad/s)", ylabel="°", logx=True)
    return mag, ph, w


HELP = """In this console:
  model            the model in the window: model.vars["Kp"] = 3, model.set_param("PID", "P", 2),
                   r = model.run(stop=5), r.t, r["Speed"], model.signals, model.blocks, model.sweep(...)
                   model.add("Gain", "K", k=2), model.connect("Step", "K"), model.link(..), model.kinds("pid")
  np               numpy
  tf ss feedback series parallel lqr place pole zero dcgain margin c2d   (python-control)
  step(G)  impulse(G)  bode(G)   responses, drawn here
  plot(t, y, ...)  a figure here
Enter runs; Shift+Enter starts a new line; ↑ and ↓ recall earlier commands. Stop ends a long run
(the console then starts afresh)."""


def _namespace():
    import numpy as np
    ns = {"__name__": "__console__", "np": np, "plot": plot, "step": step, "impulse": impulse, "bode": bode, "math": math}
    try:
        import control
        for k in ["tf", "ss", "feedback", "series", "parallel", "lqr", "place", "pole", "zero", "dcgain", "margin", "c2d", "ss2tf", "tf2ss", "minreal"]:
            if hasattr(control, k):
                ns[k] = getattr(control, k)
        ns["control"] = control
    except ImportError:
        pass
    ns["model"] = _model()
    ns["help_console"] = lambda: print(HELP)
    return ns


def _run(code, ns):
    """Run the code; if it ends with an expression, its value is the result (as in a REPL)."""
    tree = ast.parse(code, "<console>", "exec")
    last = None
    if tree.body and isinstance(tree.body[-1], ast.Expr):
        last = ast.Expression(tree.body.pop().value)
    exec(compile(tree, "<console>", "exec"), ns)
    if last is not None:
        v = eval(compile(last, "<console>", "eval"), ns)
        if v is not None:
            ns["_"] = v
            return repr(v)
    return None


def _setup(code, seeds, base):
    """The setup script (0.6.3): run in a fresh namespace holding the console's tools and the
    model variables' current values; every model variable it gives a new numeric value is used
    for the coming run. The model itself is not changed, and the console's own variables are not
    touched."""
    ns = dict(base)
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
    sys.stdout, sys.stderr = _Out(), _Out(err=True)
    ns = _namespace()
    base = dict(ns)  # the tools, for setup scripts' fresh namespaces
    _send({"ready": True})
    for line in sys.stdin:
        if not line.strip():
            continue
        q = json.loads(line)
        if "code" not in q and "setup" not in q:
            continue  # a stray model answer
        _cur["id"] = q.get("id")
        done = {"id": q.get("id"), "done": True, "result": None, "error": None}
        try:
            if "setup" in q:
                done["overrides"] = _setup(q["setup"], q.get("vars", {}), base)
            else:
                done["result"] = _run(q["code"], ns)
        except SystemExit:
            raise
        except BaseException as e:  # report every failure instead of dying
            tb = [] if isinstance(e, SyntaxError) else traceback.extract_tb(e.__traceback__)
            tb = [f for f in tb if f.filename in ("<console>", "<setup script>")] or tb[-1:]
            done["error"] = "".join(traceback.format_list(tb)) + "".join(traceback.format_exception_only(type(e), e))
        _send(done)


if __name__ == "__main__":
    main()
