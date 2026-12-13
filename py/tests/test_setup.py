"""Setup scripts (0.6.11): one runner (py/setup_runner.py) for every entry point, and the same
inputs from the window, the command line and Python."""
import json
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
PY = os.path.dirname(HERE)
sys.path.insert(0, PY)
import datum_sim as ds  # noqa: E402

try:
    CLI = ds.find_cli()
except ds.DatumSimError:
    CLI = None


class Runner(unittest.TestCase):
    """py/setup_runner.py as the engine drives it: a request per line, an answer per line."""

    def setUp(self):
        self.p = subprocess.Popen([sys.executable, "-X", "utf8", os.path.join(PY, "setup_runner.py")], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, encoding="utf-8", bufsize=1)

    def tearDown(self):
        self.p.kill()
        self.p.wait()
        self.p.stdin.close()
        self.p.stdout.close()

    def ask(self, code, seeds):
        self.p.stdin.write(json.dumps({"setup": code, "vars": seeds}) + "\n")
        self.p.stdin.flush()
        return json.loads(self.p.stdout.readline())

    def test_runner(self):
        # The variables it changes come back as numbers; others, and its own names, do not.
        r = self.ask("K, S, E = lqr([[0, 1], [0, 0]], [[0], [1]], [[1, 0], [0, 1]], [[1]])\nKp = float(K[0, 0])\nKd = float(K[0, 1])\nhelper = 5\nm = m\nprint('gains', round(Kp, 3))",
                     {"Kp": 0.0, "Kd": 0.0, "m": 2.0})
        self.assertIsNone(r["error"], r["error"])
        self.assertEqual(set(r["overrides"]), {"Kp", "Kd"})
        self.assertAlmostEqual(r["overrides"]["Kp"], 1.0, places=6)
        self.assertAlmostEqual(r["overrides"]["Kd"], 3 ** 0.5, places=6)
        self.assertEqual(r["output"], "gains 1.0\n", "what it prints comes back")
        self.assertIn("NameError", self.ask("helper", {})["error"], "each run starts from a fresh namespace")
        self.assertIn("must be a number", self.ask("Kp = 'fast'", {"Kp": 1.0})["error"])
        e = self.ask("x = 1\nraise ValueError('bad gain')", {"Kp": 1.0})["error"]
        self.assertIn("<setup script>", e)
        self.assertIn("bad gain", e)
        self.assertIsNone(self.ask("k = 2 * k", {"k": 1.0})["error"], "the process lives on after an error")


@unittest.skipIf(CLI is None, "datum-sim-cli is not built")
class Parity(unittest.TestCase):
    """The reference case: msd with a setup script that makes the spring four times stiffer. The
    Python API, the command line and the engine's own test (api.rs setup_runs_on_every_path) must
    agree: x settles at F/k = 10/40 = 0.25 for a run, a sweep and a check alike."""

    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.path = os.path.join(self.d, "setup.dsim")
        with ds.example("msd") as m:
            m.save(self.path)
        with open(self.path) as f:
            doc = json.load(f)
        doc["scripts"] = [{"name": "stiffer", "code": "k = 4 * k\nprint('k is', k)\n", "setup": True}]
        with open(self.path, "w") as f:
            json.dump(doc, f)

    def test_python_api(self):
        with ds.Model(self.path) as m:
            r = m.run(stop=20)
            self.assertAlmostEqual(r.final(r.names[0]), 0.25, delta=0.01)
            k = next(v for v in r.inputs["vars"] if v["name"] == "k")
            self.assertEqual((k["value"], k["from"]), ("40", "setup"))
            self.assertEqual(r.inputs["setup"]["set"], {"k": 40.0})
            self.assertEqual(r.inputs["setup"]["output"], "k is 40.0\n")
            self.assertEqual(r.inputs["version"], m._e.ask("version")["version"])
            # A sweep runs the setup script for each case.
            for _, rr in m.sweep("zeta", [0.3, 0.6]):
                self.assertAlmostEqual(rr.final(rr.names[0]), 0.25, delta=0.01)
                self.assertEqual(rr.inputs["setup"]["set"], {"k": 40.0})
            self.assertEqual(m.check()["issues"], [])

    def test_command_line(self):
        env = dict(os.environ, DATUM_PYTHON=sys.executable)
        out = subprocess.run([CLI, "run", self.path, "--stop", "20"], capture_output=True, text=True, env=env)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("setup script 'stiffer': k = 40", out.stdout)
        final = float(out.stdout.split("Position")[1].split("final")[1].split()[0])
        self.assertAlmostEqual(final, 0.25, delta=0.01)

    def test_command_line_without_python(self):
        env = {k: v for k, v in os.environ.items() if k not in ("DATUM_PYTHON", "LOCALAPPDATA")}
        out = subprocess.run([CLI, "run", self.path], capture_output=True, text=True, env=env)
        self.assertEqual(out.returncode, 1)
        self.assertIn("The setup script 'stiffer' stopped the run", out.stderr)
        self.assertIn("set DATUM_PYTHON", out.stderr)


if __name__ == "__main__":
    unittest.main()
