# Plan: phase 1, drive studies (0.8.1 → 0.8.7)

Written 2026-12-13 at 0.8.0. The first phase built in one go (ROADMAP §3, "How a phase works"): the questions in §6 are answered once, then every release below is built and published in a row, and the user checks the phase at its end.

**The goal** (the depth study, PLAN-0.8 §3): take an engineer from a motor-drive diagram to a **checked, shareable, reproducible study**. Another engineer opens the bundle, reruns it and reaches the same pass/fail verdict.

## 1. What exists already

- Run overrides (`--set`, `--param`), sweeps, and the record of each run's effective inputs (0.6.11). The setup script runs on every path.
- Run comparison on the scopes (the last five runs), CSV and JSON results, the command line and the Python API.
- The drive examples (PMSM, digital PMSM, induction start, inverter losses and heating) and the physical rotational parts (inertia, spring, damper, gear) for a flexible shaft.

## 2. The study file

One JSON file (`.dstudy`) next to the model, readable and diffable. Sketch:

```json
{
  "study": "PMSM speed loop",
  "model": "pmsm-shaft.dsim",
  "inputs": {
    "Rs": { "value": "0.12", "unit": "Ω", "source": "specified", "ref": "datasheet rev B, p. 4" },
    "Jload": { "value": "0.05", "unit": "kg·m²", "source": "assumed", "ref": "design estimate" }
  },
  "cases": [
    { "name": "start", "stop": 0.5, "set": { "w_ref": 100 },
      "checks": [ { "signal": "Speed", "kind": "settling", "band": 0.02, "max": 0.15, "unit": "s" } ] },
    { "name": "load step", "stop": 1.0, "set": { "TL": 10 }, "from": "start",
      "checks": [ { "signal": "Iq", "kind": "peak", "max": 40, "unit": "A" } ] }
  ],
  "baseline": "baseline/"
}
```

- **Cases:** a name, stop time, solver settings if different, overrides (`set`, block parameters), initial conditions (a saved operating point or another case's end state), and input signals from CSV files (stored by hash).
- **Checks (0.8.2):** peak, minimum, final value, mean, RMS over an interval, settling time to a band, overshoot, rise time, the time a signal crosses a level, and the order of events. Each result: the signal, the time or interval, the limit, the value, the unit, pass or fail.
- **Baselines (0.8.3):** a saved run per case. The comparison states its policy (absolute and relative tolerance, time alignment, interpolation, how event times may shift), and the policy is saved with the baseline. A failure gives the first point out of tolerance.
- **Provenance (0.8.4):** each input is measured, specified, fitted, assumed or default, with a reference. The model's own variables count as default until marked.

## 3. The releases

| Release | What it adds | Checked by |
| --- | --- | --- |
| 0.8.1 | The study file; `study.rs` in the engine; `datum-sim-cli study FILE [--case NAME] [--out DIR]`; `ds.Study` in the Python API | A study of the mass–spring–damper with three cases against closed forms; the same results from the CLI and Python |
| 0.8.2 | Checks, the summary (`summary.json`), the exit code (0 all pass, 1 a failure, 2 an error) | Each check kind against a signal with a known answer; a deliberately failing check names the signal, time, limit and value |
| 0.8.3 | Baselines: `--save-baseline`, compare, tolerance envelope | A run compared with itself passes; a changed gain fails at the first point the envelope says |
| 0.8.4 | Provenance in the file and the results; the bundle (`.dbundle`): model, study, inputs with hashes, versions, results, checks, summary | A bundle reruns in a fresh folder to the same verdict; a changed input file is caught by its hash |
| 0.8.5 | The Studies page: the case table, the inputs table with sources, Run all, the pass/fail grid, open a case's run at its first failure, the envelope on the scopes | UI checks; a real-app check |
| 0.8.6 | The report (printable, from the window and `--report`); the first studies as examples: **PMSM with a flexible shaft and load** (start, load step, controlled stop; average and switched inverter from one set of parameters), **induction motor start**, **inverter heating** | Each study passes its own checks; the average and switched variants agree within the stated tolerance on speed and mean current |
| 0.8.7 | The close of the phase: the verification record; a rerun of an example study from its bundle on a second machine (the release workflow's installed app) | The record; the installed-app smoke test |

**0.9.0 waits for the user's check** (the user, 2026-12-13): the phase stops at 0.8.7, the user tries the releases, and anything found is fixed in 0.8.x before the version moves on.

## 4. What it will not do (this phase)

- Scripted assertions in Python (checks are the fixed kinds above; the setup script still works).
- Monte Carlo, optimisation and fitting (phase 14).
- Measured data: none is available yet (the user, 2026-12-10). Inputs can be marked "measured" when there is some.

## 5. Size

Seven releases; the number jump to 0.9.0 comes after the user's check. If one grows, it is split and the phase gets one more release rather than shipping late.

## 6. Questions (answered 2026-12-13: all defaults)

1. **Format of the study file:** JSON, like the model files? *Default: JSON (`.dstudy`).*
2. **The bundle:** one zip file, or a plain folder? *Default: one zip file (`.dbundle`), using a zip library with a permissive licence, recorded in NOTICE.*
3. **The report:** a page that prints to PDF from the window (like the model printout), or a PDF file written directly? *Default: printable page, saved as HTML from the command line.*
4. **Release cadence inside the phase:** publish each release through the updater as it is done, or hold them and publish all at the end? *Default: publish each as it is done (you can try any of them), summary at the end.*
5. **First studies:** the PMSM with a flexible shaft and load (agreed), plus the induction start and inverter heating. Any other drive or machine you want included? *Default: those three.*
