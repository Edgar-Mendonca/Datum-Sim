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

    def __init__(self):
        self.p = subprocess.Popen([sys.executable, "-X", "utf8", os.path.join(PY, "console.py")], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, encoding="utf-8", bufsize=1)
        assert json.loads(self.p.stdout.readline()) == {"ready": True}
        self.engine = subprocess.Popen([CLI, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                       text=True, encoding="utf-8", bufsize=1) if CLI else None
        self.requests = []
        self.n = 0
        if self.engine:
            self.cli({"cmd": "new", "example": "msd"})

    def cli(self, q):
        self.engine.stdin.write(json.dumps(q) + "\n")
        self.engine.stdin.flush()
        return json.loads(self.engine.stdout.readline())

    def run(self, code):
        self.n += 1
        self.p.stdin.write(json.dumps({"id": self.n, "code": code}) + "\n")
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


if __name__ == "__main__":
    unittest.main()
