"""The Python API against the real engine (skipped when datum-sim-cli is not built or installed).
Run: DATUM_SIM_CLI=target/debug/datum-sim-cli python -m unittest discover -s py/tests"""
import math
import os
import sys
import tempfile
import unittest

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

if __name__ == "__main__":
    unittest.main()
