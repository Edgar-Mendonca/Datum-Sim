"""Datum Sim from Python: open, change, run and sweep models and get the results as NumPy arrays.

    import datum_sim as ds
    m = ds.open("motor.dsim")            # or ds.example("dcmotor")
    m = ds.new()                          # or build one from nothing (0.6.4):
    m.add("Step", final=1); m.add("Gain", "K", k=2); m.add("Scope")
    m.connect("Step", "K"); m.connect("K", "Scope")
    m.set(Kp=120)                         # model variables
    m.set_param("PID", "D", 5)            # a block parameter, by name or path ("Motor/Gain")
    r = m.run(stop=5)                     # Results
    r.t, r["DC motor/ω"]                  # NumPy arrays
    for value, r in m.sweep("Kp", [50, 100, 150]): ...
    st = ds.Study("motor.dstudy").run()   # a study's cases (0.8.1)
    st["load step"]["Speed"], st.notes["load step"]

It talks to the engine through the command-line program `datum-sim-cli` (its `serve` mode), so
results are exactly the app's. The program is found from DATUM_SIM_CLI, the PATH, the installed
app, or a build of this repository.
"""

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np

__all__ = ["open", "example", "examples", "new", "Model", "Results", "Study", "StudyRun", "DatumSimError", "find_cli"]


class DatumSimError(RuntimeError):
    """The engine refused a request (an unknown block, a model error, a bad value...)."""


def find_cli():
    """The path of datum-sim-cli, or raise with what to do."""
    exe = "datum-sim-cli.exe" if os.name == "nt" else "datum-sim-cli"
    cands = [os.environ.get("DATUM_SIM_CLI"), shutil.which("datum-sim-cli")]
    if os.name == "nt":
        for base in (os.environ.get("LOCALAPPDATA"), os.environ.get("ProgramFiles")):
            if base:
                cands.append(os.path.join(base, "Datum Sim", exe))
    # Next to this package in the installed app (resources/py/datum_sim), or a repository build.
    here = Path(__file__).resolve()
    for up in here.parents[:4]:
        cands += [str(up / exe), str(up / "target" / "release" / exe), str(up / "target" / "debug" / exe)]
    for c in cands:
        if c and os.path.isfile(c):
            return c
    raise DatumSimError(
        "datum-sim-cli was not found. Install Datum Sim, or set DATUM_SIM_CLI to the program "
        "(in the app's folder, e.g. %LOCALAPPDATA%\\Datum Sim\\datum-sim-cli.exe)."
    )


class _Engine:
    """One `datum-sim-cli serve` process: JSON requests in, answers out."""

    def __init__(self, cli=None):
        # Python blocks (0.6.5) run in this same Python (it has numpy), unless DATUM_PYTHON says
        # otherwise.
        env = dict(os.environ)
        env.setdefault("DATUM_PYTHON", sys.executable)
        self.p = subprocess.Popen(
            [cli or find_cli(), "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL, text=True, encoding="utf-8", bufsize=1, env=env,
        )
        self.n = 0

    def ask(self, cmd, **args):
        self.n += 1
        self.p.stdin.write(json.dumps({"id": self.n, "cmd": cmd, **args}) + "\n")
        self.p.stdin.flush()
        line = self.p.stdout.readline()
        if not line:
            raise DatumSimError("The engine stopped unexpectedly.")
        a = json.loads(line)
        if not a.get("ok"):
            raise DatumSimError(a.get("error", "unknown error"))
        return a["result"]

    def close(self):
        if self.p.poll() is None:
            self.p.stdin.close()
            try:
                self.p.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.p.kill()
        for f in (self.p.stdin, self.p.stdout):
            if f and not f.closed:
                try:
                    f.close()
                except OSError:
                    pass


class Results:
    """One run: `t` and each signal as NumPy arrays, by the names in the scope legends."""

    def __init__(self, d):
        self.t = np.asarray(d["t"], dtype=float)
        self.names = [s["name"] for s in d["signals"]]
        self._y = {s["name"]: np.asarray(s["y"], dtype=float) for s in d["signals"]}
        self.stats = d.get("stats", {})
        self.truncated = d.get("truncated", False)
        # What the run used (0.6.11): engine version, every model variable's value and where it
        # came from ("model", "setup" or "run"), what the setup script set and printed, settings.
        self.inputs = d.get("inputs", {})
        # The run report (0.9.1): solver, steps, rejected steps, events with their blocks and
        # times ("events": [{"t", "block", "kind", "dir"}]), each block's rate, notes.
        self.report = d.get("report", {})
        # The run manifest (0.9.9): the model's and its input files' SHA-256, engine and Python
        # versions, the settings and values used.
        self.manifest = d.get("manifest", {})

    def __getitem__(self, name):
        try:
            return self._y[name]
        except KeyError:
            raise KeyError(f"No signal {name!r}. Signals: {', '.join(self.names)}") from None

    def __iter__(self):
        return iter(self.names)

    def __len__(self):
        return len(self.names)

    def final(self, name):
        """The value at the end of the run."""
        return float(self[name][-1])

    def at(self, name, t):
        """The value at time t (linear between logged points)."""
        return float(np.interp(t, self.t, self[name]))

    def to_dict(self):
        return {"time": self.t, **self._y}

    def to_pandas(self):
        """A DataFrame indexed by time (needs pandas)."""
        import pandas as pd
        return pd.DataFrame(self._y, index=pd.Index(self.t, name="time"))

    def __repr__(self):
        return f"<Results {len(self.t)} points, {len(self.names)} signals: {', '.join(self.names)}>"


class Model:
    """A model held by the engine. Changes stay in memory until `save`."""

    def __init__(self, path=None, example=None, cli=None, plant=None, loop=None):
        """Open a .dsim file, start from an example, or (0.9.14) draft one `loop` of a plant
        snapshot (`plant`, a .dplant file written by Datum Schema)."""
        self._e = _Engine(cli)
        if path is not None:
            self._e.ask("open", path=str(Path(path).resolve()))
        elif plant is not None:
            if not loop:
                raise ValueError("Give the loop to draft, e.g. loop='LIC-101'")
            self._e.ask("new", plant=Path(plant).read_text(encoding="utf-8"), loop=loop)
        else:
            self._e.ask("new", **({"example": example} if example else {}))

    # ---- reading the model
    def info(self):
        """Name, variables, run settings, every block (path, kind, parameters) and the signals."""
        return self._e.ask("info")

    @property
    def variables(self):
        return {v["name"]: v["expr"] for v in self.info()["vars"]}

    @property
    def blocks(self):
        return {b["path"]: b for b in self.info()["blocks"]}

    @property
    def signals(self):
        """The signals a run logs (into scopes; every signal after log_all=True)."""
        return self.info()["signals"]

    # ---- changing it
    def set(self, **variables):
        """Set model variables: m.set(Kp=120, Ki="Kp/4"). New names are added."""
        for k, v in variables.items():
            self._e.ask("set_var", name=k, value=v)
        return self

    def import_params(self, path, preview=False):
        """Read plain assignments (J = 0.01; wn = 2*pi*50;) from a parameter file (.m) into the model
        variables. The file is read, never run; each variable keeps the value the file gives it at
        that line. Returns {applied, added, changed, read, vars: [{line, name, value, formula, unit,
        note, old, change}], skipped: [{line, text, why}]}. preview=True changes nothing."""
        return self._e.ask("import_params", path=os.fspath(path), preview=bool(preview))

    def set_param(self, block, key, value):
        """Set a block parameter: m.set_param("PID", "P", 120) or ("Motor/Gain", "k", "2*R")."""
        self._e.ask("set_param", block=block, key=key, value=value)
        return self

    def settings(self, **sim):
        """Run settings: start, stop, solver ("rk45", "stiff", "rk4", "heun", "euler"), step,
        max_step, event_res, rtol, atol, log_all."""
        self._e.ask("set_sim", sim=sim)
        return self

    def check(self):
        """The model's errors and warnings: {"ok": bool, "issues": [...]}."""
        return self._e.ask("check")

    # ---- building it (0.6.4)
    def add(self, kind, name=None, inside=None, at=None, **params):
        """Add a block and return its name (or path inside a subsystem):
        m.add("Gain", "Kp", k=2); m.add("TransferFcn", num=[1], den=[1, 2, 1]);
        m.add("Gain", inside="Plant"). `at` = (x, y) places it; otherwise it goes in a free
        place (Model › Arrange tidies up). kinds() lists the block types and their parameters."""
        q = {"kind": kind, "params": params}
        if name is not None:
            q["name"] = name
        if inside is not None:
            q["inside"] = inside
        if at is not None:
            q["x"], q["y"] = float(at[0]), float(at[1])
        return self._e.ask("add", **q)["name"]

    def connect(self, src, dst):
        """A signal wire from an output to an input: m.connect("Step", "Sum"),
        m.connect("PID", "Motor:V"), m.connect("Motor:ω", "Sum:2"). Without a port: the first
        output, and the first free input. Ports are numbered from 1 or named by their labels."""
        self._e.ask("connect", **{"from": _port(src), "to": _port(dst)})
        return self

    def link(self, a, b):
        """A physical connection between two physical ports (0.5.x parts):
        m.link("Inertia", "Spring:a"), m.link("Resistor:n", "Ground")."""
        self._e.ask("link", **{"from": _port(a), "to": _port(b)})
        return self

    def delete(self, block):
        """Delete a block (with its wires)."""
        self._e.ask("delete", block=block)
        return self

    def rename(self, block, name):
        self._e.ask("rename", block=block, name=name)
        return self

    def kinds(self, search=None):
        """The block types: [{"kind", "name", "category", "what", "params": [...]}];
        with `search`, those whose kind, name or category contains it."""
        ks = self._e.ask("kinds")
        if search:
            s = search.lower()
            ks = [k for k in ks if s in k["kind"].lower() or s in k["name"].lower() or s in k["category"].lower()]
        return ks

    # ---- running it
    def run(self, signals=None, points=0, **sim):
        """Run with the current settings (and any given here: stop=5, solver="stiff", ...).
        `signals` picks signals by name; `points` reduces the results (peaks kept)."""
        if sim:
            self.settings(**sim)
        q = {"points": int(points)}
        if signals:
            q["signals"] = [signals] if isinstance(signals, str) else list(signals)
        return Results(self._e.ask("run", **q))

    def sweep(self, var, values, signals=None, points=0):
        """Run once per value of a model variable (in parallel). Yields (value, Results)."""
        q = {"var": var, "values": [float(v) for v in values], "points": int(points)}
        if signals:
            q["signals"] = [signals] if isinstance(signals, str) else list(signals)
        return [(r["value"], Results(r["results"])) for r in self._e.ask("sweep", **q)["runs"]]

    def save(self, path):
        self._e.ask("save", path=str(Path(path).resolve()))
        return self

    def propose(self, path=None):
        """A proposal back to Datum Schema from a drafted loop (0.9.16): the controller's tuning,
        and its action if the P&ID did not give it. Returned as a dict; written to `path` if given."""
        p = self._e.ask("propose")
        if path is not None:
            Path(path).write_text(json.dumps(p, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        return p

    def close(self):
        self._e.close()

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.close()

    def __del__(self):
        try:
            self.close()
        except Exception:
            pass


class StudyRun:
    """A study's cases after a run: `run["step"]` is that case's Results (it raises if the case
    could not run); `cases` in file order, `errors` and `notes` by case, `ok` when every case ran.
    Checks (0.8.2): `checks` by case (each a dict with signal, kind, value, unit, at, limit, pass,
    text), `failures` (the checks that failed or could not be made), `passed` when every check
    passed and every case ran, `verdict` {passed, failed, errors}."""

    def __init__(self, d):
        self.study = d.get("study", "")
        self.inputs = d.get("inputs", {})
        self.cases = [c["name"] for c in d["cases"]]
        self.start = {c["name"]: c.get("start", 0.0) for c in d["cases"]}
        self.notes = {c["name"]: c.get("notes", []) for c in d["cases"]}
        self.errors = {c["name"]: c["error"] for c in d["cases"] if not c.get("ok")}
        self._r = {c["name"]: Results(c["results"]) for c in d["cases"] if c.get("ok")}
        self.ok = not self.errors
        self.checks = {c["name"]: c.get("checks", []) for c in d["cases"]}
        self.failures = [dict(k, case=n) for n, ks in self.checks.items() for k in ks if not k.get("pass")]
        self.verdict = d.get("verdict", {})
        self.passed = bool(d.get("pass", False))
        self.baseline_saved = d.get("baseline_saved")
        # Provenance (0.8.4): every value each case used, with its source and reference, and the
        # input files it read with their SHA-256. A bundle's rerun: `rerun` {recorded, same, words}.
        self.provenance = {c["name"]: c.get("provenance", []) for c in d["cases"]}
        self.files = {c["name"]: c.get("files", []) for c in d["cases"]}
        self.bundle = d.get("bundle")
        self.rerun = d.get("rerun")

    def __getitem__(self, case):
        if case in self.errors:
            raise DatumSimError(f"Case {case!r} could not run: {self.errors[case]}")
        try:
            return self._r[case]
        except KeyError:
            raise KeyError(f"No case {case!r}. Cases: {', '.join(self.cases)}") from None

    def __iter__(self):
        return iter(self.cases)

    def __len__(self):
        return len(self.cases)

    def __repr__(self):
        v = self.verdict
        return (f"<StudyRun {self.study!r}: {len(self.cases)} cases, {len(self.errors)} could not run; "
                f"checks {v.get('passed', 0)} passed, {v.get('failed', 0)} failed>")


class Study:
    """A study file (.dstudy, 0.8.1) or a bundle (.dbundle, 0.8.4): cases to run on one model, the
    same as `datum-sim-cli study` and the window run them."""

    def __init__(self, path, cli=None):
        # "example:ID": a built-in example study (0.8.6), e.g. "example:pmsm-shaft".
        self.path = str(path) if str(path).startswith("example:") else Path(path).resolve()
        if not isinstance(self.path, str) and not self.path.is_file():
            raise DatumSimError(f"No study file {self.path}")
        self._cli = cli

    def run(self, case=None, signals=None, points=0, save_baseline=False, bundle=None, report=None):
        """Run every case (or one, with the cases it starts from). Returns a StudyRun. When the study
        names a baseline, each case is also compared with it (kind "baseline" in `checks`).
        save_baseline=True saves these runs as the baseline instead (0.8.3). bundle="x.dbundle" also
        writes a bundle; Study("x.dbundle").run() reruns one and compares its verdict (0.8.4).
        report="x.html" saves the report page: verdict, checks, plots and provenance (0.8.6)."""
        q = {"path": str(self.path), "points": int(points), "save_baseline": bool(save_baseline)}
        if bundle is not None:
            q["bundle"] = str(Path(bundle).resolve())
        if report is not None:
            q["report"] = str(Path(report).resolve())
        if case is not None:
            q["case"] = case
        if signals:
            q["signals"] = [signals] if isinstance(signals, str) else list(signals)
        e = _Engine(self._cli)
        try:
            return StudyRun(e.ask("study", **q))
        finally:
            e.close()


def open(path, cli=None):  # noqa: A001 (the natural name, as in other tools)
    """Open a .dsim model."""
    return Model(path=path, cli=cli)


def _port(p):
    """("Block", 2) or "Block:2" or "Block"."""
    return list(p) if isinstance(p, tuple) else p


def new(cli=None):
    """A new, empty model to build (then save it)."""
    return Model(cli=cli)


def example(name, cli=None):
    """A worked example by id (see examples())."""
    return Model(example=name, cli=cli)


def examples(cli=None):
    """The worked examples: [(id, name), ...]."""
    e = _Engine(cli)
    try:
        return [(x["id"], x["name"]) for x in e.ask("examples")]
    finally:
        e.close()


if __name__ == "__main__":
    # python -m datum_sim.api MODEL: print a quick summary (handy to check the setup).
    m = open(sys.argv[1]) if len(sys.argv) > 1 else example("msd")
    r = m.run()
    print(r)
    for n in r:
        print(f"  {n}: final {r.final(n):.6g}")
