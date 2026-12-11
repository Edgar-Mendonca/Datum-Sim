"""The Python console (0.6.2) driven as the app drives it: code in, output, figures and results out,
and its model requests answered by the real engine (datum-sim-cli serve, standing in for the app's
open model). Skipped when datum-sim-cli is not built."""
import json
import os
import subprocess
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
PY = os.path.dirname(HERE)
sys.path.insert(0, PY)
import datum_sim as ds  # noqa: E402

try:
    CLI = ds.find_cli()
except ds.DatumSimError:
    CLI = None


class Harness:
    """The app's side: sends code, collects what comes back, answers model requests."""

    def __init__(self, example="msd"):
        self.p = subprocess.Popen([sys.executable, "-X", "utf8", os.path.join(PY, "console.py")], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, encoding="utf-8", bufsize=1)
        assert json.loads(self.p.stdout.readline()) == {"ready": True}
        # The app gives its engine a Python for setup scripts; so does this stand-in.
        self.engine = subprocess.Popen([CLI, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                       text=True, encoding="utf-8", bufsize=1, env=dict(os.environ, DATUM_PYTHON=sys.executable)) if CLI else None
        self.requests = []
        self.n = 0
        if self.engine:
            self.cli({"cmd": "new", "example": example})

    def cli(self, q):
        self.engine.stdin.write(json.dumps(q) + "\n")
        self.engine.stdin.flush()
        return json.loads(self.engine.stdout.readline())

    def run(self, code):
        self.n += 1
        q = {"id": self.n, "code": code}
        self.p.stdin.write(json.dumps(q) + "\n")
        self.p.stdin.flush()
        out, plots = "", []
        while True:
            v = json.loads(self.p.stdout.readline())
            self.assert_id(v)
            if "out" in v:
                out += v["out"]
            elif "plot" in v:
                plots.append(v["plot"])
            elif "model" in v:
                self.requests.append(v["model"])
                a = self.cli({"id": v["mid"], **v["model"]})
                self.p.stdin.write(json.dumps({"mid": v["mid"], "ok": a["ok"], "result": a.get("result"), "error": a.get("error")}) + "\n")
                self.p.stdin.flush()
            elif v.get("done"):
                return {"out": out, "plots": plots, "result": v["result"], "error": v["error"]}

    def assert_id(self, v):
        if v.get("id") != self.n:
            raise AssertionError(f"answer for {v.get('id')} while running {self.n}: {v}")

    def close(self):
        for p in (self.p, self.engine):
            if p:
                p.kill()
                p.wait()
                p.stdin.close()
                p.stdout.close()


class Console(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.h = Harness()

    @classmethod
    def tearDownClass(cls):
        cls.h.close()

    def test_expressions_output_and_errors(self):
        h = self.h
        self.assertEqual(h.run("1 + 1")["result"], "2")
        self.assertEqual(h.run("print('hello')")["out"], "hello\n")
        h.run("a = 21")
        self.assertEqual(h.run("a * 2")["result"], "42", "the namespace lasts")
        r = h.run("x = 1\ny = 2\nx + y")
        self.assertEqual(r["result"], "3", "the last expression of a block is its result")
        e = h.run("1 / 0")["error"]
        self.assertIn("ZeroDivisionError", e)
        self.assertIn("<console>", e)
        self.assertIn("SyntaxError", h.run("def (")["error"])
        self.assertEqual(h.run("1 + 2")["result"], "3", "it keeps working after errors")

    def test_control_commands_and_plots(self):
        h = self.h
        r = h.run("G = tf([1], [1, 1])\nt, y = step(G)\nround(float(y[-1]), 2)")
        self.assertIsNone(r["error"], r["error"])
        self.assertEqual(r["result"], "1.0")
        self.assertEqual(len(r["plots"]), 1)
        p = r["plots"][0]
        self.assertEqual(len(p["x"]), len(p["series"][0]["y"]))
        r = h.run("m, ph, w = bode(feedback(G, 1))\nround(float(ph[-1]))")
        self.assertEqual(len(r["plots"]), 2)
        self.assertTrue(r["plots"][0]["logx"])
        r = h.run("plot([0, 1, 2], [1, 4, 9], [0, 1, 2], labels=['sq', 'lin'], title='T')")
        self.assertEqual([s["name"] for s in r["plots"][0]["series"]], ["sq", "lin"])
        self.assertIn("x has 3 points", h.run("plot([0, 1, 2], [1, 2])")["error"])

    @unittest.skipIf(CLI is None, "datum-sim-cli is not built")
    def test_model_is_the_open_model(self):
        h = self.h
        r = h.run('model.vars["zeta"] = 1\nres = model.run(points=80)\nlen(res.t) <= 80')
        self.assertIsNone(r["error"], r["error"])
        self.assertEqual(r["result"], "True")
        self.assertIn({"cmd": "set_var", "name": "zeta", "value": 1}, h.requests)
        self.assertEqual(h.run('model.vars["zeta"]')["result"], "'1'")
        e = h.run('model.set_param("Nope", "k", 1)')["error"]
        self.assertIn("DatumSimError", e)
        self.assertIn("model", h.run("model")["result"])



@unittest.skipIf(CLI is None, "datum-sim-cli is not built")
class ScriptingExample(unittest.TestCase):
    """The worked example's scripts (0.6.4) run without errors and do what their notes say."""

    def test_the_examples_scripts(self):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "s.dsim")
            subprocess.run([CLI, "example", "scripting", "--out", path], check=True, capture_output=True)
            with open(path, encoding="utf-8") as f:
                scripts = {s["name"]: s for s in json.load(f)["scripts"]}
        h = Harness("scripting")
        try:
            # The setup script runs with every run (0.6.11): its zeta is used, the model keeps its own.
            with ds.example("scripting") as m:
                r = m.run()
                z = next(v for v in r.inputs["vars"] if v["name"] == "zeta")
                self.assertEqual(z["from"], "setup")
                self.assertAlmostEqual(float(z["value"]), 4 / (3 * 10 ** 0.5), places=9)
                self.assertIn("settling time", r.inputs["setup"]["output"])
            r = h.run(scripts["Compare dampings"]["code"])
            self.assertIsNone(r["error"], r["error"])
            self.assertEqual(r["out"].count("overshoot"), 5)
            self.assertEqual(len(r["plots"]), 1)
            self.assertEqual(h.run('model.vars["zeta"]')["result"], "'0.2'", "zeta is put back")
            r = h.run(scripts["Build from code"]["code"])
            self.assertIsNone(r["error"], r["error"])
            self.assertIn("Filter", h.run("list(model.blocks)")["result"])
            self.assertIn("'Filter'", h.run("model.signals")["result"], "its output now reaches a scope")
        finally:
            h.close()


@unittest.skipIf(CLI is None, "datum-sim-cli is not built")
class MissionExample(unittest.TestCase):
    """The Mission example's scripts (0.7.6): the setup script builds the route the model shows,
    and the study script flies five cases and plots them."""

    def test_the_missions_scripts(self):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "m.dsim")
            subprocess.run([CLI, "example", "mission", "--out", path], check=True, capture_output=True)
            with open(path, encoding="utf-8") as f:
                scripts = {s["name"]: s for s in json.load(f)["scripts"]}
        with ds.example("mission") as m:
            r = m.run()
            setup = r.inputs["setup"]
            self.assertEqual(setup["set"], {}, "the model's waypoints are the ones the script builds")
            self.assertEqual(setup["output"].count(" km, "), 4)
            self.assertIn("4.0 km", setup["output"])
        h = Harness("mission")
        try:
            r = h.run(scripts["Mass and CG study"]["code"])
            self.assertIsNone(r["error"], r["error"])
            self.assertEqual(sum(1 for line in r["out"].splitlines() if line.strip()[:1].isdigit()), 5, r["out"])
            self.assertEqual(len(r["plots"]), 1)
            self.assertEqual(h.run('model.vars["mass"]')["result"], "'1000'", "the mass is put back")
        finally:
            h.close()

if __name__ == "__main__":
    unittest.main()
