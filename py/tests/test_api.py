"""The Python API against the real engine (skipped when datum-sim-cli is not built or installed).
Run: DATUM_SIM_CLI=target/debug/datum-sim-cli python -m unittest discover -s py/tests"""
import json
import math
import os
import sys
import tempfile
import unittest

import numpy as np
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import datum_sim as ds  # noqa: E402

try:
    CLI = ds.find_cli()
except ds.DatumSimError:
    CLI = None


@unittest.skipIf(CLI is None, "datum-sim-cli is not built")
class Api(unittest.TestCase):
    def test_run_and_closed_form(self):
        # The mass-spring-damper: x'' + 2 zeta wn x' + wn^2 x = F/m with a step at 0.5 s.
        with ds.example("msd") as m:
            m.set(zeta=0.2).settings(rtol=1e-9, atol=1e-11)
            r = m.run(stop=10)
            name = r.names[0]
            wn, z = math.sqrt(10.0), 0.2
            wd = wn * math.sqrt(1 - z * z)
            t = 3.0 - 0.5
            exact = 1 - math.exp(-z * wn * t) * (math.cos(wd * t) + z / math.sqrt(1 - z * z) * math.sin(wd * t))
            self.assertAlmostEqual(r.at(name, 3.0), exact, delta=1e-5)

    def test_params_sweep_save_and_errors(self):
        with ds.example("dcmotor") as m:
            self.assertIn("PID", m.blocks)
            m.set_param("PID", "P", 50)
            self.assertEqual(m.blocks["PID"]["params"]["P"], "50")
            runs = m.sweep("Kp", [50, 150], points=100)
            self.assertEqual([v for v, _ in runs], [50.0, 150.0])
            self.assertLessEqual(len(runs[0][1].t), 100)
            with self.assertRaises(ds.DatumSimError):
                m.set_param("Nope", "k", 1)
            with self.assertRaises(KeyError):
                m.run()["no such signal"]
            with tempfile.TemporaryDirectory() as d:
                p = os.path.join(d, "copy.dsim")
                m.save(p)
                with ds.open(p) as m2:
                    self.assertEqual(m2.blocks["PID"]["params"]["P"], "50")

    def test_import_params(self):
        with tempfile.TemporaryDirectory() as d, ds.example("msd") as m:
            p = os.path.join(d, "params.m")
            with open(p, "w") as fh:
                fh.write("k = 40;  % [N/m] stiffer spring\nwn = sqrt(k/m);\ndisp(k)\n")
            r = m.import_params(p, preview=True)
            self.assertEqual((r["applied"], m.variables["k"]), (False, "10"))
            r = m.import_params(p)
            self.assertEqual((r["added"], r["changed"]), (1, 1))
            self.assertEqual([v["change"] for v in r["vars"]], ["changed", "added"])
            self.assertEqual([s["line"] for s in r["skipped"]], [3])
            self.assertEqual(m.variables["k"], "40")
            r = m.run(stop=20)
            self.assertAlmostEqual(r.final(r.names[0]), 0.25, delta=0.01)

    def test_plant_draft_and_proposal(self):
        """0.9.14 and 0.9.16: a loop of a plant snapshot as a draft, then a proposal back to Schema."""
        fx = Path(__file__).resolve().parents[2] / "docs" / "exchange" / "fixtures"
        with ds.Model(plant=fx / "unknowns.dplant", loop="LIC-201") as m:
            self.assertFalse(m.check()["ok"])
            m.set(Act=1, Kp=3)
            r = m.run(signals="PV")
            self.assertAlmostEqual(r.final("PV"), 60, delta=0.5)
            with tempfile.TemporaryDirectory() as d:
                p = m.propose(Path(d) / "p.dproposal")
                back = json.loads((Path(d) / "p.dproposal").read_text(encoding="utf-8"))
            self.assertEqual(back, p)
            self.assertEqual([i["kind"] for i in p["items"]], ["tuning", "action"])
            self.assertEqual(p["items"][0]["values"][0]["value"], 3)
        with self.assertRaises(ds.DatumSimError):
            ds.Model(plant=fx / "bad-hash.dplant", loop="FIC-101")

    def test_examples_list(self):
        ids = [i for i, _ in ds.examples()]
        self.assertIn("msd", ids)
        self.assertIn("pmsmdigital", ids)



@unittest.skipIf(CLI is None, "datum-sim-cli is not built")
class Build(unittest.TestCase):
    def test_build_save_and_open(self):
        # A mass-spring-damper built from nothing, saved, opened again and run (0.6.4).
        with ds.new() as m:
            m.add("Step", "F", time=0, final=1)
            m.add("Sum", "Forces", signs="+--")
            m.add("Gain", "Inv m", k=1)
            m.add("Integrator", "v")
            m.add("Integrator", "x")
            m.add("Gain", "c", k=2)
            m.add("Gain", "k", k=10)
            m.add("Scope", "Position")
            m.connect("F", "Forces").connect("Forces", "Inv m").connect("Inv m", "v").connect("v", "x")
            m.connect("v", "c").connect("c", "Forces:2").connect("x", "k").connect("k", "Forces:3").connect("x", "Position")
            self.assertEqual(sorted(b for b in m.blocks), sorted(["F", "Forces", "Inv m", "v", "x", "c", "k", "Position"]))
            with tempfile.TemporaryDirectory() as d:
                path = os.path.join(d, "built.dsim")
                m.save(path)
                with ds.open(path) as m2:
                    r = m2.run(stop=20, rtol=1e-9, atol=1e-11)
                    self.assertAlmostEqual(r.final(r.names[0]), 0.1, delta=1e-4)  # F/k
            with self.assertRaises(ds.DatumSimError) as e:
                m.add("Gian")
            self.assertIn("not a block type", str(e.exception))
            self.assertTrue(any(k["kind"] == "PID" for k in m.kinds("pid")))

    def test_python_block(self):
        # A Python block (0.6.5) built and run through the command line: y = 2·sin(2πt) + 1.
        with ds.new() as m:
            m.add("Sine", "S", amp=1, freq=1)
            m.add("PyBlock", "P", code="def f(t, u):\n    return 2 * u[0] + 1\n")
            m.add("Scope", "Y")
            m.connect("S", "P").connect("P", "Y")
            r = m.run(stop=1, rtol=1e-9)
            y = r[r.names[0]]
            self.assertLess(float(abs(y - (2 * np.sin(2 * np.pi * r.t) + 1)).max()), 1e-9)
            m.set_param("P", "code", "def f(t, u):\n    raise RuntimeError('no torque table')\n")
            with self.assertRaises(ds.DatumSimError) as e:
                m.run(stop=1)
            self.assertIn("no torque table", str(e.exception))

@unittest.skipIf(CLI is None, "datum-sim-cli is not built")
@unittest.skipIf(CLI is None, "datum-sim-cli is not built")
class RunReport(unittest.TestCase):
    def test_events_in_the_report(self):
        """The run report (0.9.1): the thermostat's relay events, with times, in Python."""
        with ds.example("thermostat") as m:
            r = m.run()
        ev = r.report["events"]
        self.assertTrue(len(ev) > 0)
        self.assertEqual(len(ev), r.report["stats"]["events"])
        self.assertTrue(all(e["kind"] == "Relay" for e in ev))
        self.assertEqual(r.report["solver"], "rk45")
        # The run manifest (0.9.9).
        self.assertEqual(len(r.manifest["model_sha256"]), 64)
        self.assertEqual(r.manifest["settings"]["solver"], "rk45")


class Studies(unittest.TestCase):
    """A study file (0.8.1): the same numbers from Python as from the command line."""

    def test_example_study_and_report(self):
        """A built-in example study (0.8.6) runs by name; the report page is written."""
        with tempfile.TemporaryDirectory() as d:
            rf = os.path.join(d, "r.html")
            st = ds.Study("example:induction-start").run(report=rf)
            self.assertTrue(st.passed)
            self.assertEqual(len(st.failures), 0)
            with open(rf, encoding="utf-8") as f:
                h = f.read()
            self.assertIn(">PASS</span>", h)
            self.assertIn("Induction motor: direct-on-line start", h)
        with self.assertRaises(ds.DatumSimError):
            ds.Study("example:nope").run()

    def test_study_matches_the_command_line(self):
        import json
        import subprocess
        with tempfile.TemporaryDirectory() as d:
            with ds.example("msd") as m:
                m.save(os.path.join(d, "msd.dsim"))
            study = {
                "study": "Step and release", "model": "msd.dsim", "signals": ["Position"],
                "cases": [
                    {"name": "step", "stop": 10},
                    {"name": "stiff spring", "stop": 10, "set": {"k": 40}},
                    {"name": "release", "stop": 14, "from": "step", "params": {"Force": {"final": 0}}},
                ],
            }
            path = os.path.join(d, "msd.dstudy")
            with open(path, "w", encoding="utf-8") as f:
                json.dump(study, f)
            st = ds.Study(path).run()
            self.assertTrue(st.ok)
            self.assertEqual(st.cases, ["step", "stiff spring", "release"])
            self.assertEqual(st.start["release"], 10.0)
            self.assertIn("'step'", st.notes["release"][0])
            self.assertAlmostEqual(st["stiff spring"].final("Position"), 0.25, delta=1e-3)
            self.assertTrue(st.passed)  # no checks, every case ran
            out = os.path.join(d, "out")
            subprocess.run([CLI, "study", path, "--out", out], check=True, capture_output=True)
            for case, f in (("step", "step.csv"), ("stiff spring", "stiff-spring.csv"), ("release", "release.csv")):
                csv = np.loadtxt(os.path.join(out, f), delimiter=",", skiprows=1)
                np.testing.assert_array_equal(csv[:, 0], st[case].t)
                np.testing.assert_array_equal(csv[:, 1], st[case]["Position"])
            # One case runs with the case it starts from; a case that could not run says why.
            one = ds.Study(path).run(case="release")
            self.assertEqual(one.cases, ["step", "release"])
            # Checks (0.8.2): a deliberate failure is named with its value and limit.
            study["cases"][0]["checks"] = [
                {"signal": "Position", "kind": "final", "min": 0.99, "max": 1.01, "unit": "m"},
                {"signal": "Position", "kind": "peak", "max": 1.5, "unit": "m"},
            ]
            with open(path, "w", encoding="utf-8") as f:
                json.dump(study, f)
            st = ds.Study(path).run()
            self.assertFalse(st.passed)
            self.assertEqual(st.verdict, {"passed": 1, "failed": 1, "errors": 0})
            self.assertEqual(len(st.failures), 1)
            fail = st.failures[0]
            self.assertEqual((fail["case"], fail["kind"], fail["limit"]), ("step", "peak", "≤ 1.5 m"))
            self.assertAlmostEqual(fail["value"], st["step"]["Position"].max(), places=12)
            # Baselines (0.8.3): saved, then a run compared with itself passes.
            study["baseline"] = "base"
            study["cases"][0]["checks"] = []
            with open(path, "w", encoding="utf-8") as f:
                json.dump(study, f)
            saved = ds.Study(path).run(save_baseline=True)
            self.assertTrue(saved.baseline_saved.endswith("base"))
            st = ds.Study(path).run()
            self.assertTrue(st.passed, st.failures)
            self.assertEqual({k["kind"] for k in st.checks["step"]}, {"baseline"})
            # Bundles (0.8.4): written, then rerun from the file to the recorded verdict.
            bundle = os.path.join(d, "msd.dbundle")
            made = ds.Study(path).run(bundle=bundle)
            self.assertTrue(os.path.isfile(bundle) and made.bundle)
            self.assertEqual({p["source"] for p in made.provenance["step"]}, {"default"})
            again = ds.Study(bundle).run()
            self.assertTrue(again.rerun["same"], again.rerun["words"])
            np.testing.assert_array_equal(again["step"]["Position"], made["step"]["Position"])
            study["cases"].append({"name": "broken", "set": {"nope": 1}})
            with open(path, "w", encoding="utf-8") as f:
                json.dump(study, f)
            st = ds.Study(path).run()
            self.assertFalse(st.ok)
            with self.assertRaises(ds.DatumSimError):
                st["broken"]
            self.assertIn("nope", st.errors["broken"])


if __name__ == "__main__":
    unittest.main()
