# Plan: phase 2, diagnostics (0.9.1 → 0.9.7, then 0.10.0)

Written 2026-12-28 at 0.8.10. The user asked for the phase to be built overnight, one release at a time, each only after the last one's CI is green, up to 0.9.7 ("you can start with 0.9.0, complete one by one and complete till 0.9.7"). There was no question round, so the defaults below stand. The user checks the phase afterwards; 0.10.0 closes it after that check.

**The goal** (the motto's "trust the result"): when a run goes wrong, or looks odd, the app says **where** and **why**: which event fired, which block runs at which rate, which equation of a physical network failed and by how much. The rest of the outside review's engine findings (2026-12-28) about the solver are folded in here rather than given a stage of their own.

## Releases

| Release | What it adds | Audit item |
| --- | --- | --- |
| 0.9.0 | Phase 1 closed (drive studies, 0.8.1–0.8.10); this plan | |
| 0.9.1 | **Run report and event timeline**: steps, rejected steps, function evaluations, events, each event with its time, the block that caused it and why (a zero crossing, a sample hit, a switch), in the window (Results › Run report), in the CLI's `--report-run` JSON and in Python | |
| 0.9.2 | **Rates and sizes on the diagram**: each block's rate written beside it when the sample-time colours are on; signal sizes on wires that carry more than one value; a message in Issues selects its block | |
| 0.9.3 | **Physical networks say what failed**: the residual of each equation named after its part and scaled by its own quantity; a network that cannot be solved names the worst equation; storage parts tied together with conflicting initial values are reported; algebraic loops use a tolerance per signal | SIM-07, SIM-06 |
| 0.9.4 | **Events, edge cases**: a signal that touches zero and turns back, two events at the same instant, and a pulse shorter than a step are all found; the event resolution is stated in the run report; live tuning only swaps a block when its states and their meaning are unchanged | SIM-08, SIM-09 |
| 0.9.5 | **Discrete linearisation**: the z-domain model at one sample rate next to the continuous one (zero-order hold), its poles, and margins from the discrete loop | |
| 0.9.6 | **Python reliability**: the bundled runtime unpacks into a staging folder, is checked, then takes over, and the old one is kept until the new one works; a continuous Python block's cache is keyed by its inputs, not only the time | SIM-13, SIM-14 |
| 0.9.7 | **Reference cases** published: each with its model, data, a script that runs it, and its expected answers from closed forms; a page listing them | |
| 0.10.0 | Close of the phase after the user's check: the verification record | |

Left for later (the studies stage): full snapshots for chained cases (SIM-10) and run manifests for ordinary runs (SIM-16).

## Defaults (no question round)

- **Where the run report lives:** in the window, a "Run report" page under Results (the bottom panel's Results tab gets a link). From the command line, a `--run-report FILE.json` option on `run`. In Python, `Results.report`. One owner: `compile::RunReport` in the engine.
- **Event names:** each event says what it was in words: "zero crossing of Relay 'Thermostat'", "sample hit of PID 'Speed PI' (every 1 ms)", "switch of Diode 'D1' (on)". The timeline keeps the first 10 000 events and counts the rest.
- **Rates on the diagram:** text in the block's corner ("1 ms", "cont.", "const."), only while the sample-time colours are on, so the diagram stays clean.
- **Discrete linearisation:** zero-order hold, through the exact matrix exponential of the continuous model (no Python needed). The sample time defaults to the model's fastest discrete rate.
- **Reference cases:** in `docs/reference/`, each a folder with `model.dsim`, `case.json` (inputs and expected answers with tolerances) and `run.py`. A test runs every one.

## How each release is checked

- Engine tests against known answers (the timeline of a bouncing ball and of a thermostat; residuals of a circuit with a known solution; the discrete form of 1/(s+1) at h, e^(−h)).
- UI checks for everything visible, and a real-app check.
- The full checks, then the release and its installed-app smoke test, then CI green before the next release starts.
