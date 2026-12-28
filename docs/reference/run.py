"""Run every reference case (0.9.7) and print each answer against its closed form.

    python docs/reference/run.py      (needs datum-sim-cli built or installed; see py/README)

Exit code 0 when every case passes, 1 otherwise. The same cases run in the engine's tests
(`study::tests::reference_cases_pass`) and from the command line:
    datum-sim-cli study docs/reference/first-order/case.dstudy"""
import glob
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "py"))
import datum_sim as ds  # noqa: E402

bad = 0
for f in sorted(glob.glob(os.path.join(HERE, "*", "case.dstudy"))):
    r = ds.Study(f).run()
    print(f"{os.path.basename(os.path.dirname(f))}: {'pass' if r.passed else 'FAIL'}")
    for ks in r.checks.values():
        for c in ks:
            print(f"  {c['text']}")
    bad += 0 if r.passed else 1
print(f"{bad} case(s) failed" if bad else "every case passed")
sys.exit(1 if bad else 0)
