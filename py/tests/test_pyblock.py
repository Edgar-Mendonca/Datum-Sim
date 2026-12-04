"""The Python block's process (0.6.5) and how the Python API chooses its Python.

0.6.5's first release build failed on Windows: the command line started Python blocks with the
`python` on the PATH, which had no numpy. The Python API now hands its own interpreter to the
command line (DATUM_PYTHON), and a Python without numpy says so plainly."""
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


class PyBlockProcess(unittest.TestCase):
    def test_a_python_without_numpy_says_so(self):
        # numpy is blocked inside Python itself (sys.modules), not through PYTHONPATH, which the
        # app's embedded runtime ignores (its first try failed on the Windows build this way).
        run = "import runpy, sys; sys.modules['numpy'] = None; runpy.run_path(sys.argv[1], run_name='__main__')"
        p = subprocess.run([sys.executable, "-X", "utf8", "-c", run, os.path.join(PY, "pyblock.py")], input=json.dumps({"load": "def f(t, u):\n    return 1\n"}) + "\n",
                           capture_output=True, text=True)
        a = json.loads(p.stdout.strip().splitlines()[0])
        self.assertIn("needs numpy", a["error"])
        self.assertIn("DATUM_PYTHON", a["error"])

    def test_load_call_and_errors(self):
        p = subprocess.Popen([sys.executable, "-X", "utf8", os.path.join(PY, "pyblock.py")], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        try:
            def ask(q):
                p.stdin.write(json.dumps(q) + "\n")
                p.stdin.flush()
                return json.loads(p.stdout.readline())
            self.assertEqual(ask({"load": "def f(t, u):\n    return [u[0], t]\n", "width": 2}), {"ok": True})
            self.assertEqual(ask({"t": 0.5, "u": [3.0]}), {"y": [3.0, 0.5]})
            self.assertIn("output width is 2", ask({"load": "def f(t, u):\n    return 1\n", "width": 2}) and ask({"t": 0, "u": [1]})["error"])
            self.assertIn("must define a function f", ask({"load": "x = 1\n"})["error"])
        finally:
            p.kill()
            p.wait()
            p.stdin.close()
            p.stdout.close()


@unittest.skipIf(CLI is None or os.name == "nt", "needs datum-sim-cli, and a shell script as a fake python")
class ApiChoosesItsPython(unittest.TestCase):
    def test_python_blocks_use_the_apis_python(self):
        # A useless `python3` (and `python`) first on the PATH, as on the Windows build machine.
        with tempfile.TemporaryDirectory() as d:
            for name in ("python3", "python"):
                path = os.path.join(d, name)
                with open(path, "w") as f:
                    f.write("#!/bin/sh\nexit 1\n")
                os.chmod(path, 0o755)
            old = {k: os.environ.get(k) for k in ("PATH", "DATUM_PYTHON")}
            os.environ["PATH"] = d + os.pathsep + os.environ["PATH"]
            os.environ.pop("DATUM_PYTHON", None)
            try:
                with ds.new() as m:
                    m.add("Constant", "C", value=2)
                    m.add("PyBlock", "P", code="def f(t, u):\n    return 3 * u[0]\n")
                    m.add("Scope", "Y")
                    m.connect("C", "P").connect("P", "Y")
                    r = m.run(stop=0.1)
                    self.assertEqual(r.final(r.names[0]), 6.0)
            finally:
                for k, v in old.items():
                    if v is None:
                        os.environ.pop(k, None)
                    else:
                        os.environ[k] = v


if __name__ == "__main__":
    unittest.main()
