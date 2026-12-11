# Datum Sim: what it covers

An internal planning file: what a block-diagram simulator for dynamic systems is expected to do, what Datum Sim does today, and where each missing piece sits on the roadmap (`docs/ROADMAP.md`).

- **History:** first written 2026-11-02 at 0.2.1 as a comparison with other tools. Rewritten 2026-12-10 at 0.6.10 after the user's technical study of 0.6.9. The table's plans updated 2026-12-11 at 0.7.8 to the road to 1.0 (`docs/PLAN-roadmap.md`, which also lists what the field offers by area).
- **Rule (FAMILY §13, the user 2026-12-10):** no commercial product is named, compared with or kept anywhere in this repository, internal files included. Open standards (FMI, Modelica) and open-source tools named for their licences are fine.

Marks: ✓ done (with the release) · ◐ partly · ⬜ planned (with the stage) · — not planned.

## 1. Where we are (0.6.10)

- **165 block kinds** (including notes, routing and subsystem helpers).
- **32 worked examples**, plus 5 starter models on the home page.
- **5 solvers:** Euler, Heun, RK4, Dormand–Prince 5(4), Rosenbrock 2(3) for stiff systems.
- **Checks:**
  - 122 engine tests against known answers;
  - command-line and Python API tests;
  - about 150 UI checks;
  - 8 dated verification records in `docs/verification/`.
- **Delivery:** Windows installer with Python included, updating itself. CI builds and tests on Windows, Linux and macOS.

## 2. Coverage by area

| Area | What we have | What is missing | Where it is planned |
| --- | --- | --- | --- |
| Editor and modelling | Wires that route themselves, nested subsystems, masks, My blocks, buses, Goto/From, notes, Find, undo and recovery, the model browser | Variants, model diff, linked libraries, model references | F (0.21.x) |
| Signal blocks | Sources, math, continuous and discrete control, discontinuities, 1-D and 2-D tables, Function and Python blocks | Logic and comparison blocks, enabled and triggered subsystems, matrix signals, n-D tables, a signal editor, data stores, dashboard controls; filters, spectra and multirate | K (0.10.x); signal processing SP (0.13.x) |
| Engine | Fixed and variable step, stiff solver, exact events, multirate discrete, algebraic loops solved | Event and step diagnostics, a model check, compiled fast mode | Diagnostics V (0.12.x); speed F (0.21.x) |
| Motors and drives | 14 motor types with LV/MV/HV ratings, average and switched inverters, FOC, SVPWM, dead time, losses, thermal, FFT/THD, nameplate fit | Device-level switching detail, PMSM saturation, iron losses that feed back into the currents, measured-data validation | V |
| Physical parts | Rotational, translational, electrical, thermal and hydraulic networks; motors on ports | Physical subsystem ports, batteries, grids, general 3-D mechanics, vehicles, magnetics, gases, thermal liquids, custom parts as equations | D, P, VE, M, FT, X (0.15.x → 0.22.x) |
| Robotics | Serial arms, DH and URDF, dynamics, IK, controllers, scheduler, pick and place, 3-D view | Collision, contact, arc tool paths, mobile robots, drones | M (0.18.x) |
| Control design | Analysis points, whole-model linearisation, trim, Bode, Nyquist, root locus, PID and drive tuning, live tuning, sweeps | Frequency response from a simulation, Kalman filters and observers, LQR/LQG, MIMO, MPC, identification from data | CE (0.14.x) |
| Results | Live scopes, cursors, step marks, run comparison, probe, stacked plots, PNG/SVG/CSV | MAT/HDF5, runs saved with their effective inputs | Inputs with each run: ✓ 0.6.11; formats: D (0.15.3) |
| Studies | Parameter sweeps | Case tables with pass/fail checks, reports, Monte Carlo, optimisation, fitting to data | Cases and reports: DS (0.8.x); the rest: E (0.20.x) |
| Logic | Fcn with `if()` | State machines, truth tables, flow charts | L (0.11.x) |
| Exchange | Native JSON model, CSV, parameter files (.m), URDF | FMU import and export, SSP, Modelica through an external compiler | D (0.15.x) |
| Scripting | Command line, Python API (open, build, run, sweep), console, scripts, setup scripts, Python block | — | ✓ (0.6.11) |
| Delivery | Windows installer and updater | Linux and macOS installers, signed installer | Smoke test ✓ 0.7.0; Linux and macOS X (0.22.3); signed installer 1.0 |
| Not planned | — | Production code generation, hardware in the loop, certification kits, fixed-point types | — |

## 3. Where we stand out

- **Speed to a first result:** a small installer, examples and starters on the home page.
- **Free under the MIT licence.**
- **Motors and drives:** machine ratings from LV to HV in one click.
- **Checks in public:** every block and solver is checked against a known answer, with dated records.
- **Python built in**, with nothing to set up.
- **One consistent family window.**

## 4. What the 0.6.9 study changed (agreed 2026-12-10)

**Correctness before breadth.** The order is now:
1. **0.6.10:** the parameter-file import made exact.
   - Values are kept, not formulas.
   - `.*` stays element-wise.
   - Nothing inside a control-flow block is read.
   - A change of unit or note alone counts.
   - A preview comes before anything changes.
2. **0.6.11:** setup parity.
   - One prepare step for Run, sweeps, analyses, the command line and Python.
   - The command line uses the installed app's Python, or stops with a clear error.
   - The effective inputs are recorded with each run.
3. **0.6.12:** a README and support matrix generated from the source.
   - Each feature is marked shipped, verified, validated against measurements, or planned.
4. **0.7.0:** the scripting verification record and a smoke test of the packaged app.
5. **Drive Study** (before stage U):
   - case tables, pass/fail checks, run comparison;
   - inputs marked measured, assumed, fitted or default;
   - a report another engineer can rerun.
6. **Then** stage U (ease of use), stage V (diagnostics and reference cases), stage D (exchange), E and F.

**Validation:** no measured equipment data is available yet (the user, 2026-12-10). Reference cases use closed forms and independent open-source solvers until data comes.
