# Changelog

## 0.9.16 — 2026-12-29

Proposals back to Datum Schema.

- **Model › Plant › Propose to Schema** saves a draft loop's results as a proposal (`.dproposal`) for Datum Schema to review: the controller's Kp and Ti, and its action if the P&ID did not give it.
- **A proposal changes nothing by itself.** Each value is tied to the controller on the P&ID and to the snapshot the draft came from, so Schema can show it beside the right object and mark it stale once the plant has changed. It also says which process values were still typical ones, so the reviewer knows what the tuning rests on.
- From the command line: `datum-sim-cli propose MODEL --out FILE.dproposal`. From Python: `Model(plant=..., loop=...)` drafts a loop, and `propose()` writes the proposal.

## 0.9.15 — 2026-12-29

A later snapshot of the same plant updates the draft.

- **With a draft open, Plant Loop on a later snapshot of the same plant lists what changed in that loop:** the controller's action, the valve's side and fail position, tags, ranges, and instruments added or removed. Nothing changes until you click Update Draft.
- **Update Draft keeps your work.** It takes the action, the valve's side and the new tags into the model as one edit, which Undo reverses. Gains, lags and the set point you changed stay as they are.
- An older snapshot, a snapshot of another plant, or one where the loop was removed does not change the draft, and says why.

## 0.9.14 — 2026-12-29

Control loops from a P&ID open as draft models.

- **Model › Plant Loop** opens a plant snapshot written by Datum Schema. It lists the snapshot's control loops, and for each one what the P&ID does not say. Choose a loop and click Create Draft: the draft has the set point, controller, valve, process and transmitter, named with the P&ID's tags.
- **The draft corrects the right way.** The controller's action and the valve's side (inlet or outlet of a tank) come from the P&ID. A combination that would run away is pointed out.
- **Nothing is hidden.** The gains and lags are typical values for the kind of loop, and Model Check lists each one as "not from the plant" until you change it. If the controller's action is not on the P&ID, the draft opens but cannot run until you set it.
- A snapshot that was changed after it was written, or does not follow the format, is refused with every reason.
- The same works from Python and the command line (`new` with a snapshot and a loop).

## 0.9.13 — 2026-12-29

The plant snapshot: the first step of the link with Datum Schema.

- **A shared format for what a P&ID says about its control loops** (`.dplant`). It carries the project's own id and revision, a stable id for every loop and instrument, and ranges with their units and basis. Anything the drawing does not say is marked unknown, never guessed. A hash shows whether the file was changed after it was written. The format is described in `docs/exchange/dplant.md`, with shared test files that Datum Schema tests against too.
- **`datum-sim-cli plant FILE.dplant` checks a snapshot.** It lists the loops and what is known and unknown for each. A snapshot that has been edited, has unknown fields, repeats an id or gives an impossible range is refused, with the reason.
- Opening a snapshot in the app comes next (0.9.14): a preview, and a draft model that marks every assumed value.

## 0.9.12 — 2026-12-29

The verification record for the review's fixes and diagnostics (0.8.8–0.9.11).

- **`docs/verification/2026-12-29-diagnostics.md`** lists every check behind these releases, the test that makes it and its result, the bugs found while checking (all fixed), and what was not verified.

## 0.9.11 — 2026-12-29

Loose ends, and a live tuning fix.

- **Fixed: live tuning did nothing while the model ran.** The panel didn't notice that a run had started, so moving a slider sent nothing, and the panel kept saying "run the model". It now applies changes at once. A change it cannot make safely, such as a new sample time, says so and asks you to run again.
- **A physical network that fails during a run says why**, instead of only "the step became too small": the time, the equation that cannot be met, and either by how much or that a value feeding the network is not a number.
- **Model Check and Check Model report unit clashes** among variables that have units, such as a formula that gives kg²/s² for a damping in N·s/m, or a speed added to a current. A value written as a plain number with a unit is not taken for a clash.

## 0.9.10 — 2026-12-29

Licences checked beyond Rust.

- **Every package the app ships is now checked for its licence**, not only the Rust ones: the window's npm packages, and every package in the bundled Python, with the compiled libraries inside them. CI checks them on every change, and the release job checks the Windows runtime itself before an installer is published. The full list is in `docs/THIRD-PARTY.md`.
- **The bundled Python is an accepted exception** to the family's MIT/BSD/Apache/MPL rule, because the app needs it: CPython (PSF licence); NumPy and SciPy, which carry the GNU Fortran runtime libraries (GPL with the GCC Runtime Library Exception, which allows shipping them); and matplotlib, which python-control loads on import. NOTICE lists everything the runtime carries.

## 0.9.9 — 2026-12-29

Run manifests: what each run used.

- **Every run records what it used**: the model's SHA-256 as it ran (and whether it had changes not saved in its file), each input file's SHA-256, the setup script's, the engine's version, the Python and package versions when the model has Python, the settings and every variable's value with where it came from, and every live change with the time it took effect.
- **Results › Run Report › What the run used** shows it, and **Save Manifest…** writes it as JSON. From the command line: `datum-sim-cli run MODEL --manifest manifest.json`. In Python: `Results.manifest`. Each case of a study records it too, in its summary, its bundle and its report.

## 0.9.8 — 2026-12-29

Whole-state snapshots for chained study cases.

- **A study case that starts where another ended now carries every block's state**, not only the continuous ones: discrete states, held outputs, delays, PID memory, switch positions, noise generators and the modes of physical networks. Splitting a run into two chained cases now gives the same answer as one run. On the digital DC motor they agree to nine digits; before, the discrete PID restarted from zero.
- **If the state cannot carry over**, because a block's sample time or size changed between the cases, the discrete blocks start again and the case's notes say why.
- A Python block's own variables live in Python and still start again; the case says so.

## 0.9.7 — 2026-12-28

Published reference cases.

- **Six small models with answers known in closed form**, in `docs/reference`: a first-order lag, a discrete integrator, an RC circuit, a body heating up, an inertia spinning up against a damper, and a mass–spring–damper. Each comes with its model, its expected answers and their tolerances. A script reruns them all: `python docs/reference/run.py`. One case at a time: `datum-sim-cli study docs/reference/rc-circuit/case.dstudy`. They also run in the engine's tests on every change.
- **How close the engine comes:** about 1e-14 on the exponentials. On the mass–spring–damper, the peak and first crossing are within 1e-8; they are read from logged points.
- **A check with a narrow band now reads as a value and its tolerance**, for example "1.5266205993 ± 1.5e-7 m", with the measured value shown to the same precision.

## 0.9.6 — 2026-12-28

A sturdier Python.

- **The bundled Python is set up safely.** On first start after an install, the Python runtime is unpacked into a staging folder and checked: its Python must start and load numpy, SciPy and python-control. Only then does it take over. If anything goes wrong, the installer's copy and the previous runtime are kept, so a restart can try again. Two copies of the app starting at once no longer unpack over each other.
- **A sampled Python block inside an algebraic loop now settles** on the right answer. It used to keep the answer it gave for the first, unsettled input at each sample.

## 0.9.5 — 2026-12-28

Discrete linearisation.

- **Loop analysis › Discrete** shows the same input–output pair sampled with a zero-order hold, at the model's fastest sample time or one you type in Discrete Ts. You get its poles against the unit circle (counted inside, on and outside it), its frequency response up to the Nyquist frequency, and for a loop the discrete gain and phase margins and whether the closed loop is stable.
- This shows what sampling costs a loop: on the DC motor speed loop, sampling at 10 ms takes the phase margin from 84.8° to 79.0°.
- Fixed: a tab of the Loop analysis page now redraws when a new result arrives.

## 0.9.4 — 2026-12-28

Events found reliably, and safer live tuning.

- **The run report says how events were looked for**, and what could be missed. Without an event resolution, a switching function is checked at each step's end, so the report names the longest step: a pulse shorter than that could pass unseen. With Event resolution set in the run settings, it says how often inside each step the functions are checked.
- **Events at the same instant are all recorded**: two blocks switching together both appear in the timeline, in order.
- **Live tuning refuses a change it cannot make safely.** If a new value would change a block's sample time, its number of states or the size of its outputs, the slider says so and asks you to run again, instead of quietly not changing anything.

## 0.9.3 — 2026-12-28

Physical networks say what failed.

- **A network that cannot be solved now says where.** "Nothing sets the voltage at VS.p" names the node with no path to a reference. A solve that fails during a run names the equation furthest from being met, and by how much, with its unit.
- **Rigidly joined parts with different starting values are refused.** Two inertias joined directly or through a gear share one state. If they had different starting speeds, the run used to take the first one quietly; now it names both parts and their values. A start left at 0 gives way to one that is set.
- **Algebraic loops** now meet a tolerance for each signal on its own, so a large value no longer lets a small one beside it stay wrong. A failure is counted only on steps the solver accepts.

## 0.9.2 — 2026-12-28

Rates and sizes on the diagram, and Model Check.

- **Each block's rate is written above it** while Sample times is on (the clock button above the diagram): "1 ms", "100 µs", "const." or "mixed". The colours stay, and the legend uses the same words.
- **Wires carrying more than one value show their size**, with a slash and the number of values.
- **Simulate › Model Check** checks the model, turns the rates and sizes on, and lists what it found in Issues. That includes a new Rates section: how many blocks run at each rate, and the blocks fed by several rates, with a click to each.

## 0.9.1 — 2026-12-28

The run report: what the solver did and why.

- **Results › Run Report** (or click the RUN chip above the diagram) shows the last run's solver and settings, accepted and rejected steps, function evaluations, and every event the solver located.
- **The event timeline** lists each event with its time, the block that switched and which way. **Only these** shows one block's events. Click an event to see the scopes at that moment, with the cursors on it.
- **Notes point at what is worth a look**, such as many rejected steps (perhaps a stiff model) or a block that switches thousands of times (perhaps chattering).
- **Each block's rate** is listed in words ("every 1 ms", "continuous").
- From the command line: `datum-sim-cli run MODEL --run-report report.json`. In Python: `Results.report`.

## 0.9.0 — 2026-12-28

The close of the first phase, drive studies.

- **Phase 1 is done (0.8.1–0.9.0).** It brought study files with cases and checks, baselines, provenance and bundles, the Studies page, the report and three example studies. It also brought the fixes from an outside review: invalid results stop the run, Python runs only in trusted models, and nothing is repaired silently.
- **Next, phase 2: diagnostics.** When a run goes wrong or looks odd, the app will say where and why: a run report with an event timeline, sample rates on the diagram, physical networks that name the equation that failed, events found reliably, discrete linearisation, a sturdier Python runtime, and published reference cases.

## 0.8.10 — 2026-12-28

Fixes from an outside review: nothing is repaired silently.

- **An unknown solver is now an error.** A model file or a study naming a solver the app doesn't have used to run quietly with the default solver. Now it stops and lists the solvers.
- **A damaged file says what was repaired.** When a model file has invalid run times, steps or tolerances, repeated ids or wires that lead nowhere, the app still opens it. It now tells you what it changed, and Check lists each repair until you save the model.
- A file whose ids are out of range is refused as damaged.

## 0.8.9 — 2026-12-28

Fixes from an outside review: trust before Python runs, and control of Python blocks.

- **A model from a file runs none of its Python until you trust it.** A model can carry Python (a setup script, Python blocks), and that code runs with your rights on the computer. When you open such a model, a bar above the diagram names its Python. **Show Code** shows all of it, and **Trust This Model** lets it run. Until then the model is checked without its setup script, and Run, sweeps and analyses refuse with a message. Trust is remembered for that exact file, so a changed file asks again. New models, the examples and models you saved yourself are trusted. A study whose model is not trusted asks before it runs.
- **A Python block that hangs no longer hangs the app.** Each call has 10 s to answer, and Stop ends a waiting block at once.
- **To File writes only inside the model's folder.** A model can no longer choose to write anywhere else on your computer; use Results › Save as CSV for that.
- SECURITY.md says what the app runs and when; the command line and the Python package still run what you give them.

## 0.8.8 — 2026-12-28

Fixes from an outside review: no invalid result looks good.

- **A signal that is not a number now stops the run.** A division by zero or the root of a negative number used to give a run that finished normally, with NaN in its results, in models with no states. Now the run stops with the signal's name and the time it went wrong.
- **A physical network with no solution stops the run.** Before, a circuit or mechanism whose equations could not be met at some point could still hand out its last guess. The solver now also checks that the equations are met, not only that its steps became small.
- **Long runs past the log's limit (2 million points)** keep their true end time. Checks on a cut-off log are now marked "not judged" instead of being judged on part of the run, and a study case that starts where another ended starts at the right time.

## 0.8.7 — 2026-12-13

The close of the first phase of drive studies (0.8.1–0.8.7).

- **The installed app's self-test now runs a study.** Before each release is published, the installed app opens the PMSM example study, runs it, writes it as a bundle, opens the bundle and reruns it, and the rerun must give the recorded verdict. It also checks the report.
- **Verification record** for the phase (`docs/verification/2026-12-13-studies.md`). It lists what each test checks, how the example studies' numbers compare with hand calculations, where the results hold, and what was not verified.
- **0.9.0 follows a check of 0.8.1–0.8.7 in use.** Anything that check finds is fixed in 0.8.x first.

## 0.8.6 — 2026-12-13

The report and the first example studies.

- **The report.** One page with the verdict, every check, each case's values and where it started, a plot of each checked signal with its limits drawn and the point where the value was read, the baseline's allowed band when there is one, and where every value came from. In the window: Studies › Results › Report…, then Print (or save as PDF from the print dialog) or Save as Web Page. From the command line: `datum-sim-cli study FILE --report report.html`. In Python: `Study.run(report="report.html")`.
- **Three example studies**, built in and passing every check. Open them from the Studies page, or by name: `datum-sim-cli study example:pmsm-shaft`.
  - **PMSM drive: start, load step and stop.** A 15 kW drive turns a load through a flexible shaft. Three cases run one after another, each starting where the last ended. A fourth case runs the start with the switched inverter, from the same parameters, and passes the same checks.
  - **Induction motor: direct-on-line start.** The rated fan, a heavier fan and weak mains. Each case checks the inrush current, the peak torque, the run-up time and the running speed.
  - **Inverter heating.** Rated load in a 40 °C and a 55 °C cabinet, and an overload. The junction settles at the ambient plus the thermal resistance times the loss.
- **New example:** PMSM drive with a flexible shaft and load (37 examples).
- **Fixed:** the Studies page's results table had its header out of line with its columns.

## 0.8.5 — 2026-12-13

The Studies page: build, run and read a study in the window.

- **Simulate › Studies.** Start a study of the open model (save the model first, so the study can name it) or open a `.dstudy` file. Cases have a name, a start (the model's own, or the end of an earlier case), a stop time and their own values, typed as `J = 0.03, Kp = Ki/2`. Each case has a table of checks.
- **Inputs:** mark each variable as measured, specified, fitted, assumed or default, with a reference.
- **Run all**, or one case, gives the verdict and a pass/fail grid: each check with its value, its limit and where it was found. The open model runs, with any unsaved changes, and the page says so.
- **Click a row** to open that case's run in the scopes, with cursor A at the first failure and, when the study has a baseline, the baseline's allowed band drawn around the signal.
- **Save Baseline** and **Make Bundle** from the same page. A bundle opens read-only: its files are checked against their hashes and its cases rerun with the recorded verdict compared.
- The study file itself is one tab away, as text, for anything the tables do not show.

## 0.8.4 — 2026-12-13

Provenance and the bundle: every value a run used says where it came from, and one file holds everything another engineer needs to rerun a study.

- **Provenance.** A study's inputs are marked measured, specified, fitted, assumed or default, each with a reference. Every case now records every value it used, with its unit, its source, its reference and who set it (the model, the setup script or the case). It appears in `summary.json` and in Python's `StudyRun.provenance`.
- **Input files are hashed.** Each file a case reads is recorded with its SHA-256. A study can give a file as `{"file": …, "sha256": …}`, and a run then refuses that file if it has changed.
- **The bundle** (`.dbundle`, from `datum-sim-cli study FILE --bundle OUT.dbundle`) is one zip file. It holds the study, the model, every file the model and the study read, the baseline, the results, the checks, and a manifest with each file's hash and the verdict.
- **Rerun anywhere:** `datum-sim-cli study OUT.dbundle`. Every file is checked against its hash before anything runs, then the cases run and the verdict is compared with the recorded one (exit 1 if it differs). In Python: `ds.Study("x.dbundle").run().rerun`.
- New libraries, recorded in NOTICE: zip (MIT) and sha2 (MIT or Apache-2.0).

## 0.8.3 — 2026-12-13

Baselines: keep a study's runs as the reference and compare later runs with them, within tolerances you state.

- **`datum-sim-cli study FILE --save-baseline`** keeps each case's run, at full precision, in the study's baseline folder. In Python: `Study.run(save_baseline=True)`.
- **Comparison.** When the study names a `"baseline"` folder, every run is compared with it, point by point on the baseline's times. Each signal is allowed a band of an absolute amount, plus a fraction of its value, plus a fraction of its range. You can also allow event times to move by up to a stated shift, and any of these can be set per signal.
- **The policy is saved with the baseline**, so a comparison always means what it meant when the baseline was made. If the study's tolerances change later, the run says so, and you save the baseline again to use the new ones.
- **A failure gives the first point out of tolerance**: its time, the run's value, the baseline's value and the allowed difference, and the largest difference anywhere. Comparisons count in the verdict and the exit code like any other check.

## 0.8.2 — 2026-12-13

Checks on a study's signals, each with a pass or fail and an exit code for build servers.

- **Ten kinds of check**, measured the same way every time: peak, minimum, final value, mean and RMS over an interval, settling time to a band, overshoot, 10–90 % rise time, the time a level is crossed, and crossings that must happen in order.
- **Each result says what it found.** You get the signal, the time or interval, the limit, the value and the unit, for example "Iq peak: 45.2 A at 0.31 s, limit ≤ 40 A: FAIL".
- **A check that cannot be measured is an error, not a failure.** A missing signal is an example; the message says what is logged and how to log every signal.
- **Exit codes:** `datum-sim-cli study` gives 0 when every check passes, 1 when one fails and 2 when something could not be done. `--out` now writes `summary.json` (it replaces 0.8.1's `study.json`), with every check's result and the verdict.
- **Python:** `StudyRun.passed`, `failures`, `checks` and `verdict`.

## 0.8.1 — 2026-12-13

The first release of phase 1, drive studies: a study file of cases that runs the same from the command line and Python.

- **Study files** (`.dstudy`, JSON next to the model). A study names its model and the inputs it sets, then lists cases. Each case can have its own stop time, run settings, variable values, block parameters and input files.
- **A case can start where another ended**, or at a saved operating point. Time and the continuous states carry over; discrete blocks start again from their initial values, and the case's notes say so.
- **`datum-sim-cli study FILE`** runs every case, or one with `--case NAME` together with the cases it starts from. `--out DIR` writes one CSV per case and `study.json` with what each case used. Exit code 2 means a case could not run.
- **Python:** `ds.Study("motor.dstudy").run()` gives each case's results by name, with its notes and errors. The numbers are exactly the command line's.
- Help › Automation shows both.

## 0.8.0 — 2026-12-13

The flight stage is complete, with its verification record and its limits.

- **The flight verification record**: every flight block and example checked against a known answer (the standard atmosphere's table, closed forms for the rigid body, trim and glide by hand, flight modes against textbook approximations, turbulence and sensor statistics), with what each check shows.
- **Where the model holds, said plainly.** The Datum Trainer is invented, so results show how such an aircraft behaves, not how a real one does. The model is for a flat earth that does not turn, subsonic speeds and the standard atmosphere to 32 km, with coefficients linear up to a smoothed stall at about 16°. Spins, ground effect, propeller slipstream and flexible structure are not modelled. The Flight help says so too.
- **The release test flies.** Before each release is published, the installed app now also opens the Mission, runs it with its setup script on the bundled Python, and draws its 3D view.
- Next: drive studies, which start with a plan and questions.

## 0.7.9 — 2026-12-13

Correctness first: three fixes from a review of 0.7.7, and parameter files from Octave.

- **Parameter files mean what they say.** `A^2` is now the matrix power and `A/B` is A times the inverse of B, as the file means them (they were worked out element by element before). `.^`, `./` and `.*` stay element by element. A matrix to a fractional power, or divided by a singular matrix, is refused with its line, never imported wrong.
- **More of the file is read**: transposes (`A'`), ranges (`1:0.5:3`), and Octave files: `#` comments with their units, `**`, `!=`, and `endif`, `endfor`, `endwhile` and the other end words (a file with `endif` used to stop being read there).
- **A narrow pulse is never missed.** Switching (relays, saturations, limits) is now also checked inside each solver step, at least every **Event resolution** (Inspector › Run; automatic: the run's length / 2000). A 6 ms pulse with a 0.2 s step is found, with both edges at their exact times. On the examples it costs nothing you can measure.
- **Linear results say what they assume.** Loop analysis shows the basis: continuous time, or continuous with discrete blocks held at their values (a frozen approximation, not a sampled model).
- The Python tests close every pipe they open.
- Checked against known answers: the matrix results, the Octave file, the pulse's width (6 ms within 1e-9 s at both step sizes) and the basis of a continuous and a digital drive.

## 0.7.8 — 2026-12-11

The road to 1.0: a bigger roadmap.

- **The road to 1.0**: a study of what block-diagram simulators and their add-on modules offer, where Datum Sim stands, and a roadmap that fills the gaps before 1.0. File › Roadmap shows it all.
- **Fifteen more stages**, each a set of small releases: drive studies; easy to find your way; core blocks (logic, enabled and triggered subsystems, matrices, n-D tables, a signal editor, dashboard controls); state machines; diagnostics; signal processing; control and estimation; exchange (FMI, SSP, MAT/HDF5, Modelica); power and energy; vehicles; multibody, mobile robots and drones; fluids and thermal; studies; speed and scale; and opening up (custom parts as equations, shared libraries, Linux and macOS).
- Field-specific stages arrive as **modules** on the Modules tab, each with its blocks, examples, help and a verification record.
- **1.0** now means: every module done, a verification record across the whole app with a public benchmark suite, a complete user guide and a signed installer.
- The planned features shown dimmed on the ribbon now cover the new stages, each with the release that brings it.

## 0.7.7 — 2026-12-11

Watch the aircraft fly, in 3D.

- **Aircraft 3D view**: a new Flight block. Feed it the position and Euler angles of a Rigid body or the Aircraft block. After a run, double-click it to watch the flight: the aircraft flies its path over a ground grid, the path flown so far is drawn in orange and the rest dashed, and its track is drawn on the ground below.
- Play runs faster than real time (10× by default), the slider moves through the flight, and the mouse turns and zooms the camera. The aircraft is drawn larger than life (60× by default) so that it shows over a circuit kilometres across. Both are parameters of the block.
- The Autopilot and Mission examples have a 3D view.
- It is in Modules › Flight › Body and Air, and in Help and Where Is…?.
- Checked against known answers: the view's frames are the run's positions, and its attitudes are true rotations pointing the aircraft along its heading and pitch.

Next: 0.8.0, the flight module's milestone: its verification record, help and documents.

## 0.7.6 — 2026-12-11

The flight module's showcase: a mission.

- **Mission example**: the Datum Trainer flies a rectangular circuit, 4 km by 2.5 km, under its autopilot, in light turbulence, on its sensors. It climbs on the first leg, speeds up on the second, descends on the third and starts again. A Track graph shows its path over the ground.
- The route comes from the model's **setup script**, which works out the four waypoints from the circuit's size, heights and speeds and prints a table of the legs.
- **Mass and CG study**: a script that flies the mission at three masses and with the centre of gravity 15 cm forward and aft. It prints how closely the height is held and the mean throttle and elevator, then plots the five heights. Results › Send to Datum Plot takes the flight data further.
- **Waypoint guidance**: a new Flight block. It turns the aircraft's position into targets (height, heading, airspeed) for each waypoint in turn, and moves on inside a capture radius. It is in Modules › Flight › Wind and Sensors.
- The File page has a **Showcase** tile that opens the mission, and Mission Example is now the Flight group's big button.
- The Aircraft block has a new parameter: the aerodynamic reference point from the centre of gravity.
- Fixed: in What's new, items under an item showed as plain text starting with "-".
- Checked against known answers: the guidance's headings, switching and end of route; the mission flying its four waypoints in order, within the capture radius, holding each height within 10 m.

Next: a 3D view of the aircraft and its path (0.7.7).

## 0.7.5 — 2026-12-11

- **Wind and turbulence**: a new Flight block gives the wind in earth axes. It adds a steady wind, a smooth (1 − cos) gust that rises and then holds, and Dryden turbulence driven by the Band-limited noise block.
- **Aircraft sensors**: an IMU (body rates, attitude and acceleration), a GPS (position and velocity) and an air-data sensor (airspeed and height). Each samples its inputs and adds noise, a bias and a delay of whole samples.
- **The Autopilot example**: the Datum Trainer flies a climb, a 90° turn, a speed change and a descent, in light turbulence with a gust, using only its sensors. In the climb the engine is at full throttle and the airspeed drops to about 52 m/s, which is all the Trainer can do.
- Two masked blocks you can open: **Aircraft** is the whole plane as one block, with its data as parameters; **Autopilot** holds altitude, heading and airspeed using gains and PID blocks.
- Modules › Flight has a new **Wind and Sensors** menu. Help and Where Is…? cover the new blocks.
- Checked against known answers: the gust shape, the turbulence's standard deviation and correlation, the sensors' sampling, delay, bias and noise, and the Autopilot holding height, heading and speed within stated bands.

## 0.7.4 — 2026-12-11

Trim an aircraft and see its flight modes.

- **Aircraft Trim** (Modules › Flight): give an airspeed, height, climb angle and turn rate. It finds steady flight in still air: the angle of attack, pitch and bank, and the throttle and surfaces (the model variables you let it change), with no sideslip in a turn. If the aircraft can't fly like that (too slow, or too steep a climb for its power), it says so.
- **Flight modes**: at the trim, a table of the aircraft's five modes. These are the short period, phugoid, roll, spiral and Dutch roll, each with its eigenvalue, natural frequency, damping, period and time to half amplitude.
- **Start runs here** sets the model to begin at the trim (throttle, surfaces and starting attitude) in one undoable edit. **Save operating point** keeps it for the Analyze tools.
- **Trimmed cruise and flight modes** example: the Datum Trainer cruising at 55 m/s and 1500 m with its engine running, trimmed when the example was made. An elevator doublet shows the quick short period and the slow phugoid.
- Checked against known answers: the trimmed pitching moment is zero and the forces balance. A coordinated turn banks at atan(V·Ω/g). The phugoid period measured in a full nonlinear run matches the table within 2 %.

Next: wind and gusts, sensors, and an autopilot you can open (0.7.5).

## 0.7.3 — 2026-12-11

The flight module gets its aerodynamics, and an aircraft to fly: the **Datum Trainer**, an invented 1000 kg two-seat light plane.

- **Air data**: turns the body's velocity, attitude, the wind and the air into airspeed, angle of attack, sideslip, dynamic pressure and Mach number.
- **Aerodynamics**: the forces and moments on the aircraft from its stability derivatives (lift, drag, side force, roll, pitch and yaw), the body rates and the four surfaces (elevator, aileron, rudder, flap). Past about 16° the wing stalls smoothly. A reference point moves the moments, for centre-of-gravity studies.
- **Propeller and engine**: a fixed-pitch propeller on a piston engine. You get thrust, torque and shaft speed, the engine loses power in thin air, and the shaft speed settles where engine and propeller agree.
- **Actuator**: moves the control surfaces like a servo, with rate and travel limits.
- **The Datum Trainer**: its data (mass, inertia, wing, coefficients, propeller) are the blocks' defaults and the example's variables, so you can change any of them.
- **Glide example** (Modules › Flight › Glide Example, and a new Flight topic in the examples): the Trainer glides with its engine off from 1500 m. It settles at about 1 in 11, and you can watch the long phugoid oscillation die away.
- Each block is checked against known answers. For example, the steady glide angle equals atan(drag/lift) at the trimmed angle of attack, and the propeller's torque times speed equals the engine's power.

Next: trim for level flight, climbs and turns, and a table of the aircraft's flight modes (0.7.4).

## 0.7.2 — 2026-12-11

The flight module begins: a new **Flight** group in the library and on the Modules tab, with the three blocks every aircraft model is built on.

- **Rigid body, six degrees of freedom**: give it the total force and moment about the centre of gravity, in body axes. It gives the position (north, east, down), the velocity, the roll, pitch and yaw angles, the body velocity and rates, and the height. Its attitude is kept as a quaternion, so it can loop, roll and tumble without a singular point. Set the mass, the inertia matrix and where it starts.
- **Standard atmosphere**: the temperature, pressure, density and speed of sound at a height, up to 32 km, with an offset for a hot or cold day.
- **Gravity**: the body's weight in body axes from its attitude. It can stay constant or fall off with height.
- All three are checked against known answers: free fall in any attitude, a steady push, spin without torque (the spin about the middle axis turns over, as it should), and the published atmosphere table at 0, 1, 5, 11 and 20 km.
- Tell Me finds them by everyday words ("fly", "aircraft", "air density").

Next: air data, aerodynamics, a propeller and control-surface actuators, the invented Datum Trainer aircraft, and a glide example (0.7.3).

## 0.7.1 — 2026-12-11

The first step of the flight stage: three general-purpose blocks that the aircraft model will need.

- **Cross product** (Math): a × b of two 3-element vectors, for example a moment from an arm and a force.
- **Matrix product** (Math): A · B of two signals that hold matrices row by row. You give the rows of A and the columns of B. For example, a 3×3 rotation matrix times a vector rotates the vector. Sizes that don't fit are refused with the sizes expected.
- **Band-limited white noise** (Sources): white noise at a set power spectral density, held for each sample time, for turbulence and sensor noise. A vector of powers gives independent signals, and the same seed gives the same signal.
- All three, and the 2-D lookup table, are now checked against known answers. The support matrix lists the tests.

Next: the six-degree-of-freedom rigid body and the standard atmosphere (0.7.2).

## 0.7.0 — 2026-12-11

The scripting stage is complete, with its verification record and a new check on every release.

- **Verification record for scripting** (`docs/verification/2026-12-11-scripting.md`): the Python console, setup scripts on every path, the Python block, building models from code, the .m import and the support matrix, each with the test that checks it and what was not verified.
- **Every release is smoke-tested as installed.** Before a release is published, the build is installed on a clean Windows machine and started in a test mode. There it opens the scripting example, checks it, runs it with its setup script, runs a sweep, runs NumPy in the console and asks the analysis engine for its versions, all through the app's real connections and its bundled Python. If any step fails, nothing is published.
- **Fixed: the sweep dialog refused its own example.** Values typed as a plain list (`0.1 0.5 1`, or `1, 2, 3`) gave an error; only `[0.1 0.5 1]` worked. All of these forms work now, and the command line's `--values` accepts the same forms, including `linspace(0.1, 1, 5)`.

Next: stage FL, a light aircraft simulated in six degrees of freedom (0.7.1 → 0.8.0).

## 0.6.12 — 2026-12-11

The README and a support matrix now come from the source, so they cannot drift from the app.

- **Support matrix** (`docs/SUPPORT.md`): every block, solver and worked example, with its status and the test that checks it. **Verified**: a test checks the block against a known answer. **In a verified example**: it is checked as part of an example's answer. **Unit-tested**: only its own module's test checks it. **Shipped**: in the library and run by the robustness tests, but nothing checks its numbers yet. It also lists everything planned, by release. Nothing is marked validated against measured data yet; that comes with the reference cases of a later stage.
- **README**: brought up to date (robotics, physical parts, control design, Python), with its numbers generated from the source.
- **Fixed: the Backlash block** (Discontinuities) could not be used since 0.5.1: it shared its name with the rotational backlash and took that block's ports. The rotational one is now called Rotational backlash; models saved before open with the right block.
- The dimmed FMU block now says the release it is really planned for.

## 0.6.11 — 2026-12-10

A model now gives the same results wherever it runs.

- **The setup script runs everywhere the model runs.** Before, it ran only when you pressed Run in the window. Sweeps, analyses, the check, the command line and Python used the model's own values, so the same model could give different answers. Now it runs before every run, sweep, check and analysis (loop analysis, trim, PID tuning), and before live tuning, in the window, the command line and Python alike.
- **A clear order:** the model's values, then what the setup script sets, then the run's own values (a sweep value or a live-tuning slider), which win. A sweep runs the setup script once for each case, with that case's value.
- **Every run keeps the inputs it used:** each variable's value and where it came from (the model, the setup script or the run itself), what the setup script set and printed, the run settings and the version. They are on the Results page under "Inputs of this run", in the command line's JSON results and in Python as `results.inputs`.
- **Command line:** setup scripts use the Python that comes with Datum Sim (or `DATUM_PYTHON`). If neither is found, a model with a setup script stops and says what to do, instead of quietly using different values. Its run summary says what the setup script set.
- A setup script has `np`, `math` and the control commands. It computes numbers; plots belong in other scripts.

Next: the README and a support matrix generated from the source (0.6.12).

## 0.6.10 — 2026-12-10

Importing parameter files (.m) now gives exactly what the file means, and shows you first.

- **A preview first.** Import Parameters shows each variable before anything changes: its line, its value, the formula the file wrote, the value it had before, and whether it is new or changes. Click Import to apply it, or Cancel.
- **Values, not formulas.** Each variable keeps the value the file gives it at that line (`wn = 2*pi*50` imports as 314.159…). In `a = 2; b = a; a = 3;`, b is 2, as the file means. Before, b followed a later change of a.
- **`.*` stays element by element.** `C = A.*B` with two matrices now multiplies each entry. Before, it became the matrix product without a warning. Function blocks understand `.*` too.
- **Nothing inside an if, for, while, switch, try or function block is read**, however deep. Before, a line inside a block that never runs could still be imported. Each skipped line is listed.
- **A new unit or note alone counts as a change.**
- Python: `model.import_params("params.m", preview=True)` reports without changing the model.

Next: the same setup values for every run, sweep and analysis, in the window, the command line and Python (0.6.11).

## 0.6.9 — 2026-12-10

Importing parameter files (.m).

- **Import Parameters** (Model › Variables, and on the Variables page) reads a parameter file (.m) into the model's variables. Plain assignments like `J = 0.01;` and `wn = 2*pi*50;` become variables; a value may use names set earlier in the file or already in the model. The file is read, never run.
- A comment after a value becomes the variable's note, and a unit in brackets at its start (`% [N/m] spring rate`) becomes its unit. `motor.R = 1.2` becomes `motor_R`.
- Lines that are not plain assignments (if, for, function calls, text, cells) are skipped, and the report lists each one with its line number and the reason.
- The import is one edit: Undo puts the variables back.
- Python: `model.import_params("params.m")`.

Next: the 0.7.0 milestone (verification record and docs).

## 0.6.8 — 2026-12-10

A fix to the new home page.

- **The File page's sidebar icons** are the family's plain line icons again, as in Datum Plot and the other Datum apps. In 0.6.7, the coloured icons were drawn in solid white there, so filled shapes like Save, New, Open and Print became blobs.

Next: importing parameter files (.m) (0.6.9).

## 0.6.7 — 2026-12-10

A professional look, step 2: **the home page** (File › Home), built against the approved mock-up.

- **New**: drawn tiles to start from.
  - **Blank model**.
  - **Five starter models**, each small, working, and with a known answer checked in the tests:
    - **control loop**: a set point, a PID with Kp, Ki and Kd as variables, a plant and a scope;
    - **motor drive**: a DC motor with a limited PI speed loop and a load step; pick a typical rating in the Inspector;
    - **circuit**: a source charging a capacitor through a resistor, as physical parts;
    - **mechanism**: a mass on a spring and a damper pushed by a force, as physical parts;
    - **robot arm**: a two-link arm with a trajectory, a controller and its view.
  - **From a script**: a blank model with the Python console open.
  - **Open…**.
- **Recent** models show a small picture of their last run.
- **Examples**:
  - "32 ready-made models", with topic chips and a search box;
  - sub-headings within each topic (DC machines, AC machines, drives and inverters; mechanics, circuits, heat and fluids…);
  - each tile shows **the example's real result**, computed by the engine.
- The File page's sidebar icons are white on the orange, and the dark theme's sidebar is orange too.

Next: importing parameter files (.m) (0.6.8).

## 0.6.6 — 2026-12-10

A professional look, step 1: **the window's frame**, built against approved mock-ups.

- **Coloured icons everywhere**: 96 icons drawn in the family style, with ink lines and one or two colours each, in the light and dark themes.
- **A plain left rail**: Diagram, Library, Variables, Scripts · Scopes, Results, Issues · Python, with Options at the foot.
- **A browser beside the diagram**, with three tabs:
  - **Model** lists the blocks and subsystems of the level you are on, the variables with their values and units, scopes, analysis points, operating points, scripts and runs, each with a count. Click a block to select it, double-click a subsystem to go inside, and filter by name. Click the model's name for its run settings.
  - **Library** holds the blocks to drag in, as before.
  - **Results** lists the last run's signals with their final values.
- **A bar above the diagram** shows where you are (Top level › …), chips for the model (checked, warnings, errors), the last run (steps and time) and the solver, and the view tools: grid, snap, sample-time colours, find, zoom and fit.
- **One panel under the diagram** with tabs: Scopes, Console, Scripts, Messages and Results. Click a tab to show it, click it again to hide the panel, and drag its edge to resize it. The first scope opens it by itself.
- **The Inspector appears when you select something**, so the diagram has more room. × or Esc closes it.
- **The title bar shows the model's facts**: blocks, subsystems, solver and time span.

- **Security:** serde_json updated to 1.0.157 for three new advisories (RUSTSEC-2026-0649, -0650, -0659).

Next: the home page (0.6.7), then importing parameter files (.m) (0.6.8).

## 0.6.5 — 2026-12-04

Scripting, step 4: **the Python block** (Library › Math › Python block).

- **A block whose output is a Python function** of time and its input:

  ```python
  def f(t, u):
      return 2 * u[0]
  ```

  `u` is the input as a NumPy array; return a number, or a list of "output width" numbers. `np` and `math` are ready. Use it for what the library doesn't have: a formula, a lookup, logic, a custom controller.
- **Sample time 0** (the default): f is called at every solver step, so it must not keep state.
- **Sample time > 0:** f is called once per sample, in order, so it **may keep state** in globals. That suits a discrete controller written in Python.
- **The code is edited in a code box** in the Inspector. Tab indents, and edits save as you type.
- **If f raises an error,** or returns the wrong number of values, the run stops with the block's name and Python's message.
- **Each Python block runs in its own Python process,** so it is slower than built-in blocks (about half a millisecond per call), and a crash never takes the app down.
- **The command line and the Python API** run Python blocks too. From the Python API they use that same Python; from the command line, DATUM_PYTHON or the Python on the PATH. A Python without numpy says so.

Next: importing parameter files (.m) (0.6.6).

## 0.6.4 — 2026-12-04

Scripting, step 3: **build models from code.**

- In the Python console, `model` can now add and wire blocks. Each one appears on the diagram, and Undo takes it back:
  - `model.add("Gain", "K", k=2)` adds a block and returns its name;
  - `model.add("TransferFcn", num=[1], den=[1, 2, 1])`: lists become vectors;
  - `model.add("Gain", inside="Plant")` adds inside a subsystem;
  - `model.connect("Step", "K")` uses the first output and the first free input; `model.connect("Motor:ω", "Sum:2")` names ports by label or by number;
  - `model.link("Inertia", "Spring:a")` joins physical ports;
  - `model.delete`, `model.rename`, and `model.kinds("pid")` (block types and their parameters).
- Blocks you don't place go in a free spot, and the errors say what is there ("Its parameters: k", "Its outputs: ω, i, θ").
- **The Python API outside the app** does the same: `m = ds.new()`, add, connect, `m.save("built.dsim")`, then open it in the app.
- **New example:** "Scripting: build, tune and compare from Python" (Getting started). Its three scripts are a setup script that picks ζ from a wanted settling time, a study comparing overshoots, and one that adds a filter and a scope from code.
- **Tell Me (Ctrl+K)** now finds a command when all the words you type appear, in any order.

Next: the Python block (0.6.5).

## 0.6.3 — 2026-12-03

Scripting, step 2: **scripts kept with the model, and the setup script.**

- **Model › Scripts** opens the console panel's new Scripts tab. Write the steps you repeat (set gains, run, compare, plot) once, and **▶ Run** runs them in the console with `model`, `np` and the control commands ready.
- Scripts are **saved in the model file**. Edits save as you type, and Undo works as for any edit. Double-click a script to rename it.
- **The setup script** (+ Setup script, or the Setup tick) runs before every Run:
  - It gets the model's variables as numbers. Give one a new value, for example `K, S, E = lqr(A, B, Q, R)` then `Kp = float(K[0, 0])`, and that run uses it; variables that depend on it follow.
  - The model itself is not changed: the Variables panel keeps its values, and the console notes what the setup set.
  - If it fails, the run stops, with the reason in the console and Issues.
  - It runs before Run in the app only. Sweeps, analyses, the command line and the Python API use the model's own values; the model check says so.
- **Security:** two libraries the window uses are updated for newly published advisories (url 2.5.9, cookie 0.18.3).

Next: building models from code (0.6.4).

## 0.6.2 — 2026-12-03

Scripting, step 1: **the Python console** (Model › Python Console). Type Python under the diagram, in the Python that comes with the app:

- **`model` is the model in the window.** `model.vars["Kp"] = 3`, `model.set_param("PID", "P", 2)` and `model.settings(stop=5)` change it like any edit: the diagram and the Variables panel follow, and Undo takes it back. `r = model.run()` runs it and gives `r.t` and every signal as NumPy arrays. `model.sweep(...)` runs it once per value.
- **Control commands:** `tf`, `ss`, `feedback`, `lqr`, `place`, `margin` and more, from python-control. `step(G)`, `bode(G)` and `plot(t, y)` draw their figures right in the console.
- **numpy** is there as `np`. The last expression's value is shown, as in any Python prompt. Errors point to your line.
- Enter runs a command; Shift+Enter starts a new line; ↑ and ↓ recall earlier commands.
- **The console runs in its own process,** so a long or stuck command never freezes the window. **Stop** ends it, and the console then starts afresh.
- Nothing is sent anywhere: it all runs on your computer.

Next: scripts kept with the model, and a setup script that runs before every simulation (0.6.3).

## 0.6.1 — 2026-11-15

**Easier to find your way.** The window is reorganised so every kind of tool has one home, and the tabs follow the work from left to right:

- **Model** builds the diagram. **Simulate** runs it; Live Tuning is now here, next to the speed setting.
- **Analyze** helps you understand and improve the model: analysis points, loop analysis of the whole model (Bode, Nyquist, root locus, sensitivity), Bode, step and poles of a single block, trim, the PID and drive tuners, step specs and spectrum. The Control tab's tools are all here now.
- **Results** holds what came out: scopes, the results table, CSV, Datum Plot and printing.
- **Modules** is sorted by area:
  - motors and drives;
  - robotics, with four menus instead of fourteen buttons;
  - physical parts, one button per domain, which opens that part of the library.
- **The library** comes in four families: signal blocks, motors and drives, robotics, physical parts. Fold what you don't need; the app remembers.
- **Examples by topic**, in the Examples menu and on the File page, with filter chips.
- **Help › Where Is…?** lists everyday tasks in plain words. Click one: its tab opens and its button lights up. **Tell Me (Ctrl+K)** finds the same tasks ("bode", "export", "circuit").
- **Planned features** are quieter, so the working tools come first.

Models and files are unchanged. Next: scripting (0.6.2).

## 0.6.0 — 2026-11-15

Physical parts: the fourth stage of the roadmap is done. 0.6.0 brings together 0.5.1 to 0.5.7. Draw a system as it is built, join the parts by their ports, and the app writes the equations:

- **Rotational and translational mechanics:** inertias, masses, springs, dampers, friction with break-away, backlash, end stops, gears, a rack and pinion and a lead screw.
- **Electrical circuits:** R, L, C, sources, switches, ideal diodes switching at their exact instants (or smooth ones), a transformer and an op-amp.
- **Heat:** heat capacities, conduction, convection and radiation, and heat ports that pass a part's losses to a thermal network.
- **Hydraulics:** pump, valves, pipes, volumes, accumulator, cylinder and relief valve.
- **Motors on ports:** a physical DC motor and PMSM, and a joint flange for robot arms.
- **Six examples:** a gearbox with a flexible shaft, an H-bridge motor drive, a buck converter, a motor heating up, a hydraulic press and a robot joint.

New in 0.6.0: the verification record for the stage (docs/verification/2026-11-15-physical.md): what was checked against known answers, and what was not.

Next on the roadmap: scripting the Datum way (0.6.1 → 0.7.0), then making the app easier to find your way around (0.7.x).

## 0.5.7 — 2026-11-15

Physical parts, step 7: **five worked examples** (Model › Examples). Each one runs and meets its target in the checks:

- **DC motor from an H-bridge, with a gearbox:** four switches driven by PWM, a physical DC motor, a 10:1 gearbox and a load with friction, under a speed PI. The load holds 20 rad/s through a load step.
- **Buck converter:** 24 V to 12 V with a switch, a diode, an inductor and a capacitor, then a load step. The output settles at D·V_in minus the diode's drop.
- **A motor heating up:** the motor's copper loss heats the winding, then the housing, then the air. Over an hour the winding settles at the temperature its thermal resistances predict.
- **Hydraulic press:** pump, relief valve, valve and cylinder. The ram runs down, meets the workpiece and presses at the relief pressure.
- **A robot joint with its motor and gearbox:** joint 1 of a two-link arm is driven by a physical motor through a 50:1 gearbox and a joint flange, and reaches 0.5 rad against gravity.

Next: the milestone 0.6.0.

## 0.5.6 — 2026-11-15

Physical parts, step 6: **hydraulics**.

- **New parts** (Library › Hydraulic):
  - tank, pump (fixed displacement, with leakage), orifice, valve driven by a signal, and pipe (laminar);
  - fluid volume (the oil's compliance, from its bulk modulus) and accumulator;
  - a **double-acting cylinder** with end stops;
  - a **relief valve**, and pressure and flow sensors.
- Pressures are gauge pressures in Pa (1 bar = 10⁵ Pa).
- Checked against known answers:
  - a pump moving a cylinder at q/A, with the chamber pressure and the pump's shaft torque D·Δp/2π;
  - an orifice against its flow law;
  - a relief valve holding its set pressure.

**Fixed:** a physical network whose unknowns have very different sizes could stop solving too early. With pressures of 10⁷ Pa beside flows of 10⁻⁴ m³/s, a flow error went unnoticed (a cylinder ran 36 % slow). Each unknown now meets its own tolerance, and such runs are also much faster (1 565 steps instead of 358 305 in the test).

Next: examples (0.5.7).

## 0.5.5 — 2026-11-15

Physical parts, step 5: **motors on ports**.

- **DC motor (physical)** (Library › Motors): its winding, shaft, case and a heat port. Drive it from a circuit (a source, an H-bridge) and connect its shaft to gears and loads drawn as parts. Its copper loss heats whatever its heat port touches.
- **PMSM d–q (physical)**: the d and q windings, shaft, case and heat port, with the same equations as the PMSM block. Signal outputs: i_d, i_q.
- **Joint flange** (Library › Robot arm): turns a robot arm's joint into a rotational port, so its motor, gear and friction can be drawn as physical parts.
- Checked:
  - the physical DC motor gives the same speed and current as the DC motor block;
  - its heat port passes exactly ∫R·i² dt;
  - the physical PMSM matches the PMSM block;
  - a joint driven through a gear by a motor inertia matches (J_m·N² + J) in the rigid limit.

**Fixed:** connecting a signal to a part's input 1 removed a physical connection on that part's physical port 1, and the window showed that input as connected. The two are now kept apart. A test and a window check cover it.

Next: hydraulics (0.5.6).

## 0.5.4 — 2026-11-15

Physical parts, step 4: **thermal parts and heat ports**.

- **New parts** (Library › Thermal): heat capacity, conduction, convection, radiation, ambient (a fixed temperature), temperature and heat-flow sources driven by a signal, a thermometer and a heat-flow sensor. Temperatures are in °C.
- **Heat ports** (red squares, on the bottom edge) on the resistor, the switch and the diode. They pass the part's loss to a thermal network, so a resistor or a switch warms up as it works. Left unconnected, the heat goes nowhere.
- Checked against known answers:
  - a body cooling through a conductance (exact exponential);
  - a resistor heating a body at exactly its R·i² loss;
  - the steady temperature with convection;
  - radiation against the T⁴ law.

Next: motors on ports (0.5.5).

## 0.5.3 — 2026-11-15

Physical parts, step 3: **electrical circuits**.

- **New parts** (Library › Electrical):
  - resistor, capacitor, inductor and ground;
  - DC voltage and current sources, and sources driven by a signal;
  - a **switch** driven by a signal (from a pulse or PWM block);
  - a **diode**: ideal, switching at the exact instants, or smooth, with no switching events;
  - an **ideal transformer**, an **op-amp** (with output limits, so it also works as a comparator), and voltage and current sensors.
- A diode is never solved in the wrong state: each evaluation settles every diode to on (forward current) or off (below its forward voltage).
- Checked against known answers:
  - RC and RLC step responses (exact);
  - a half-wave rectifier, with the diode switching at the exact instants;
  - a buck converter's average output, D·V_in, to within 0.01 V;
  - a transformer's voltage and current ratios;
  - an inverting amplifier.

**Fixed:** the Pulse and Square wave blocks could lose a pulse at a fast edge with a variable-step solver. A 10 kHz pulse train averaged 0.435 instead of 0.5; it now gives 0.5 exactly. A test checks it.

Next: thermal parts and heat ports (0.5.4).

## 0.5.2 — 2026-11-15

Physical parts, step 2: **translational mechanics**.

- **New parts** (Library › Translational): mass, spring, damper, friction with break-away (stick–slip), **hard stop** (end stops with contact stiffness and damping), fixed point, force and velocity sources driven by a signal, and force, velocity and position sensors.
- **Between rotation and translation:** a **rack and pinion** and a **lead screw**, with efficiency. A pinion's inertia and the rack's mass move as one.
- Checked: a mass on a spring and damper against the exact damped response; an end stop without damping returns the mass at the speed it arrived; a rack and pinion and a lead screw against J + m·r².

Next: electrical parts (0.5.3).

## 0.5.1 — 2026-11-11

Physical parts begin: draw a machine as it is built, and the app writes the equations.

- **Physical ports and connections.** Parts have small square ports in their domain's colour; drag from one to another to connect them. A connection has no arrow: it shares a speed, and the torques at a node add to zero.
- **Rotational parts** (Library › Rotational): inertia, torsion spring, damper, friction with break-away (stick–slip), backlash, gear with efficiency, fixed frame, torque and speed sources driven by a signal, and speed and torque sensors.
- Inertias joined rigidly, directly or through a gear, move as one. A network that cannot be solved is reported with a plain reason and a fix.
- Every solver, linearisation, trim, live tuning and sweeps work with physical parts.
- New example: **motor, gearbox and flexible shaft**, held at speed by a PID.
- Files with physical connections are saved as format 3; other files are unchanged.

Not yet: physical connections cannot cross a subsystem's edge. Next: translational parts (0.5.2).

## 0.5.0 — 2026-11-11

Robotics: the third stage of the roadmap is done. 0.5.0 brings together 0.4.1 to 0.4.8:

- **Robot arms with any number of joints**, from DH tables or **URDF files**. A **6-joint industrial arm** and a **7-joint arm** come with the app.
- A **3D view** with the robots' own parts: play, drag through time, turn the camera, trace the tool's path.
- **Inverse kinematics** for any arm, and straight **tool paths**.
- **Controllers** for any arm (computed torque, PD + gravity), **gravity** and **inverse dynamics** blocks, and **joint motors** with gears.
- A **payload** on a table that a **gripper** picks up, its weight felt by the arm.
- A **task scheduler**.
- **Pick-and-place examples** with both arms.

New in 0.5.0: the verification record for the stage (docs/verification/2026-11-11-robotics.md).

Next on the roadmap: physical components (0.5.1 → 0.6.0), starting with its own plan and questions.

## 0.4.8 — 2026-11-11

Pick and place, with both arms.

- **New examples: Pick and place with the 6-joint arm, and with the 7-joint arm.** Each puts the whole chain together:
  - a **Task scheduler** gives the tool position and the grip step by step;
  - **Inverse kinematics** turns the position into joint angles;
  - a **computed-torque controller** makes the joints follow;
  - the **Payload** is held while the grip is closed, and its weight acts on the arm;
  - the **3D view** shows the arm and the green box. Double-click it and press Play.
- The arm's start pose is solved by inverse kinematics, so the arm starts exactly on its first target.
- The compiler now settles signal widths through loops of robot blocks (arm, controller and payload depend on each other).

Checked: in both examples the box is lifted above 0.2 m, carried, and set down within 2 cm of the place point. In the real app the 7-joint arm runs the task and draws in 3D with the box.

Tuning a joint loop with Loop Analysis is not in this release: an arm's loop carries all its joints at once, and analysis points take single signals.

## 0.4.7 — 2026-11-11

The task scheduler.

- **Task scheduler** (Library › Robot arm) runs a task as steps. Each row is a step's duration and its target values, such as a tool position and a grip.
  - During a step the values glide smoothly from the last step's to this one's.
  - **Switch columns**, such as the grip, jump at the step's start instead.
  - **Wait for condition**: a step also needs its input ≥ 0.5 to end, for example "the payload is held".
  - **Repeat** starts again after the last step.
  - Outputs: the values and the step number.
- Its default steps are a pick and place: approach, go down, close, lift, carry, go down, open, back away.

Checked:
- Steps change at their times.
- Gliding values are exactly half-way at a step's middle, and switch columns jump.
- A step that waits for its condition ends only once the condition rises.

This is a small sequencer for robot tasks. Full state machines (branches, parallel states) stay on the roadmap for 0.7.1.

## 0.4.6 — 2026-11-11

Gripper and contact: pick things up.

- **Payload and table** (Library › Robot arm): an object on a table that the tool can pick up.
  - The table holds it up by spring–damper contact, and it slides with damping.
  - Closing the grip (input ≥ 0.5) with the tool within the capture distance holds it to the tool until the grip opens.
  - It outputs its position, the force on the tool and whether it is held.
- **Robot arm › Tool force input: yes** adds a second input: a force on the tool, so the arm feels a held payload's weight (Jᵀ·F).
- The Robot arm block has a fourth output: the **tool's velocity**.
- **3D view › Show an object: yes** adds a second input for an object's position, drawn as a box.

Checked:
- On the table, the payload rests at the table height less m·g/k.
- Closed on and lifted, it is carried m·g/k_grip below the tool, and the force on the tool equals its weight.
- Opened, it drops back to the table.

The gripper is simple: it holds by a spring–damper when closed nearby. The 7-joint arm's fingers do not move yet.

## 0.4.5 — 2026-11-11

Controllers for any arm, and motors on the joints.

- **Arm controller (any arm)**: computed torque, which cancels the arm's dynamics so each joint follows e'' + Kd·e' + Kp·e = 0, or PD with gravity compensation. Gains are per joint or one for all, with a torque limit. It takes its model from the Robot arm block you name.
- **Gravity torques** and **Inverse dynamics** blocks for any named arm: g(q), and τ = M(q)·q̈ + h(q, q̇).
- **Joint motors**: DC motors driving the joints through gears (resistance, inductance, Kt, Ke, gear ratio, efficiency). Inputs are the voltages and joint speeds; outputs are the joint torques and motor currents.
- **Armature** on the Robot arm block: each motor rotor's inertia seen at its joint (J_m·N²).
- **Joint trajectory** now takes any number of joints: rows of time, q1, q2, … qn.

Checked:
- The 7-joint arm under computed torque follows a joint trajectory within 1e-5 rad.
- Under PD + gravity it settles within 1e-3 rad of the last way point.
- Joint motors at stall give η·N·Kt·V/R within 1e-6.

## 0.4.4 — 2026-11-11

Inverse kinematics for any arm, and tool paths.

- **Inverse kinematics (any arm)** gives the joint values that put a Robot arm's tool at a position, or at a position and orientation (roll, pitch, yaw).
  - It uses damped least squares on the arm's Jacobian and stays within the joint limits.
  - Each solution starts from the last one, so the arm moves smoothly.
  - It takes the robot from the **Robot arm block you name**, so a robot is described only once.
- **Tool path**: straight tool moves through way points (time, x, y, z), each starting and ending at rest. Feed its position to Inverse kinematics to get joint references.

Checked:
- The Jacobian matches finite differences for both library arms.
- Inverse kinematics recovers a pose of the 6-joint and the 7-joint arm, position and orientation, within 1e-9 from a different start, and keeps every joint within its limits.
- Following the default tool path, the 6-joint arm's tool stays on the path within 1e-8 m.
- An IK block that names no arm is a model error that says so.

Arcs in tool paths are not in this release.

## 0.4.3 — 2026-11-11

The robot in 3D.

- **3D view** (Library › Robot arm, or Modules › Add 3D View): feed it the q output of a Robot arm (any joints) block. After a run it shows the robot moving in 3D.
  - **Play**, or drag the time slider.
  - **Turn the camera** by dragging, and zoom with the wheel.
  - The **tool's path** is traced.
- The 6-joint and 7-joint arms are drawn with their own parts. Robots from a DH table or your own URDF file are drawn as a skeleton through their joints.
- The 3D drawing library loads only when a 3D view opens, so the window starts as fast as before.
- **New example: 6-joint arm in 3D, swinging under gravity.**

Checked: the view's frames match the engine's own kinematics. In the window, the 6-joint arm's seven parts all load and draw, and the view opens in the dock with its play bar. In the real app the arm draws with its parts. A UI check now guards the security setting that first stopped them loading.

## 0.4.2 — 2026-11-11

Real robots: a 6-joint industrial arm, a 7-joint arm, and your own from URDF files.

- **Robot arm, any joints › Robot** now offers:
  - **6-joint industrial arm**;
  - **7-joint arm** (its two finger joints are held still until the gripper arrives);
  - **URDF file**: load any robot from its open description file, with an optional tool link.
- Each robot's links, masses, centres of mass, full inertias, joint axes, joint limits and joint damping come from its description file.
- The two arms come from open robot descriptions under BSD and Apache-2.0 licences (see NOTICE). Their light 3D parts are bundled for the 3D view in 0.4.3 (about 0.4 MB).

Checked: both robots load with 6 and 7 moving joints and the limits from their files. For every joint, at a test pose, the engine's gravity torque matches an independent sum of each link's weight times its lever arm within 1e-9. Broken files give clear errors.

## 0.4.1 — 2026-11-11

Robotics begins: robot arms with any number of joints.

- **Robot arm, any joints** (Library › Robot arm, or Modules › Add Arm (Any Joints)) builds an arm from a DH table. Each row is one joint: α, a, d, θ₀, the link's mass, its centre of mass and its inertias. Modified (Craig) and standard DH are both supported.
  - Input: one torque per joint, or one value for all.
  - Outputs: the joint angles, the joint speeds and the tool's position (x, y, z).
  - Gravity, joint friction, a tool offset and initial angles are set on the block.
- The engine computes the dynamics of any chain of rigid links: inverse dynamics, the mass matrix and forward dynamics.
- The default table is a six-joint arm, so you can drop the block in and run it.

Checked:
- As a DH chain, the two-link planar arm gives the closed form's accelerations within 1e-10, and its tip exactly.
- A six-joint arm with full inertias keeps its energy within 1e-8 without torque or friction, in both DH conventions. Its forward and inverse dynamics agree within 1e-9.
- Held by its own gravity torques, the six-joint arm stays still within 1e-6 rad.

Next: robots loaded from description files (0.4.2) and a 3D view (0.4.3).

## 0.4.0 — 2026-11-10

Drives in depth and the robot arm: the second stage of the roadmap is done. 0.4.0 brings together 0.3.1 to 0.3.7:

- **Spectrum and THD** of any signal.
- **Space-vector modulation** and **dead time** in the inverter.
- **Inverter losses** and a **thermal network** for the junction temperature.
- **Saturation and iron losses** in the induction machine.
- **Motor parameters from the nameplate**.
- The **Modules** tab with the **robot arm module**: arm, trajectory, controller, inverse kinematics and an animated Arm view.
- Three new **drive examples**.

New in 0.4.0:
- **Fixed:** an XY graph or the Arm view opened in the scopes dock no longer shows an error.
- The Arm view's Play bar stays visible in a small dock.
- Pictures for the new examples on the File page.
- A verification record for the stage (docs/verification/2026-11-10-drives.md).

Next on the roadmap, after your testing: physical components (0.4.1 → 0.5.0).

## 0.3.7 — 2026-11-10

Three new drive examples (File › New):

- **PMSM drive: inverter losses and junction temperature.** The 15 kW field-oriented drive with the inverter's conduction and switching losses heating a junction through a three-stage thermal network. Watch it warm as the load comes on.
- **Inverter harmonics: switched PWM into an induction motor.** A 2 kHz switched inverter feeds an 11 kW motor. Run it, then use Analyze › Spectrum on a stator current. Try space-vector modulation or another switching frequency.
- **Induction motor start with saturation and iron loss.** The direct-on-line start with a saturating magnetising inductance and an iron-loss output. Set ψ_sat to 0 to compare with the linear motor.

Checked: every example runs. The junction ends above the 40 °C ambient. The harmonics example's current has a finite THD with a fundamental above 5 A. The saturated motor runs up to just below synchronous speed.

## 0.3.6 — 2026-11-10

Modules, starting with the robot arm.

- A new **Robot arm** library group, and its own group on the **Modules** tab:
  - **Robot arm, two links**: a planar arm with a motor torque at each joint, gravity, inertia and joint friction. Its outputs are the joint angles, the joint speeds and the tip position.
  - **Joint trajectory**: smooth motion through way points. Each segment starts and ends at rest.
  - **Arm controller**: computed torque (it cancels the arm's dynamics) or PD with gravity compensation, with torque limits. Give it its own idea of the arm's parameters to see what a wrong model does.
  - **Inverse kinematics**: the joint angles that put the tip at (x, y), elbow up or down.
  - **Arm view**: an animated drawing of the arm after a run, with Play, a time slider and the tip's path.
- **Worked example: Robot arm pick and place.** Run it, double-click the Arm view, press Play.
- More modules (flight, vehicle, a hardware bench) show on the Modules tab as planned.

Checked:
- Without torque or friction, the arm's energy stays constant to 1e-9.
- Gravity compensation holds it still at any pose.
- Inverse kinematics returns the tip exactly, elbow up and down.
- In the example, each joint follows its trajectory within 1e-4 rad.

## 0.3.5 — 2026-11-10

Motor parameters from the nameplate.

- **Inspector › From nameplate…** (squirrel-cage and wound-rotor induction motors) estimates the equivalent circuit from the rating plate and data sheet. You give the rated power, line voltage, frequency, speed, efficiency, power factor and the starting current ratio I_A/I_N.
- You get Rs, Rr, Lls = Llr, Lm and the pole pairs, with the rated current and slip. **Apply** sets the six parameters in one undoable edit.
- Inertia and friction are not on a nameplate: set those yourself.

Checked: a known machine's rated point, turned into a nameplate, gives back its own Rs, Rr, leakage and Lm within 1e-6. An efficiency too high for the slip is refused with a reason.

## 0.3.4 — 2026-11-10

Magnetic saturation and iron losses in the induction machine.

- **Saturation flux ψ_sat** (squirrel-cage, double-cage and wound-rotor motors): the magnetising current becomes ψ/Lm·(1 + (ψ/ψ_sat)^k), so the magnetising inductance halves at ψ_sat. A sharpness k sets the knee. 0 keeps the machine linear, as before.
- **Iron-loss resistance R_fe**: above 0, the motor gets one more output, the iron loss P_fe = 1.5·|e_m|²/R_fe from the magnetising EMF. It is an estimate for loss and efficiency studies; the model's currents do not include it.
- Models made before this release run exactly as they did.

Checked: at no load and synchronous speed, the stator current's peak matches the no-load phasor equation within 0.2 %, linear and saturated. Saturation raises it by more than 30 % on 400 V. The iron loss matches 1.5·(ω·ψ_m)²/R_fe within 0.5 %.

Saturation of the PMSM is not in this release.

## 0.3.3 — 2026-11-10

Inverter losses and junction temperature.

- **Inverter losses** (Library › Drives) gives the conduction and switching losses of a two-level inverter from data-sheet values: the on-state voltage and resistance, and the switching energy at a reference current and voltage. Its inputs are the phase currents and the DC link voltage. It outputs the conduction, switching and total loss.
- **Thermal network** turns heat into temperature: a Foster network of R–C stages from junction to ambient, taken from the data sheet's transient thermal impedance. One stage is a simple thermal mass.
- Feed the losses into the thermal network to watch the junction temperature through a load cycle.

Checked: currents of (10, −5, −5) A on 600 V give exactly 23.5 W of conduction loss and 8 W of switching loss. A 100 W step into a three-stage network follows 40 + Σ 100·Rᵢ·(1 − e^(−t/τᵢ)) within 1e-5 °C.

The roadmap moves up one number from here: saturation is now 0.3.4, nameplate 0.3.5, the robot arm 0.3.6 and drive examples 0.3.7.

## 0.3.2 — 2026-11-10

Space-vector modulation and dead time.

- **Inverter › Modulation: space vector** adds the common-mode offset −(max + min)/2 to the references. The linear range then reaches 2/√3 ≈ 1.155 instead of 1, about 15 % more voltage from the same DC link. It works in the average and the switched model.
- **PWM › Modulation: space vector** does the same for three gate references.
- **Inverter › Dead time**: above 0, the inverter takes the phase currents as a third input. Each leg loses V_dc·t_d·f_s against its current, the average effect of the dead time. It fades smoothly near zero current, over a current band you set.

Checked: references of amplitude 1.1 give phase voltages of exactly 1.1·V_dc/2 with space vector and are clipped without it. A dead time of 2 µs at 10 kHz on 600 V shifts the phase voltages by −4/3 and +2/3 of 12 V, as the formula says.

## 0.3.1 — 2026-11-10

Drives in depth begins: spectrum and harmonic distortion.

- **Analyze › Spectrum** (or a scope's More ▾ › Spectrum and THD) shows the harmonics of any logged signal over the last whole cycles of its fundamental, with the **THD**, the fundamental's amplitude and rms value, the DC part and the largest harmonics.
- Leave the fundamental empty to find it, or type it. Choose how many cycles and how many harmonics.

Checked: a 50 Hz signal with 10 % fifth and 5 % seventh harmonics and an offset gives an 11.18 % THD. Each harmonic and the DC part come out within 1e-4, with the fundamental given or found.

## 0.3.0 — 2026-11-10

Control design, complete: the first stage of the roadmap is done. 0.3.0 brings together 0.2.2 to 0.2.10:

- Every planned feature shows in the window, dimmed, with the release that brings it.
- Analysis points on wires and **Loop Analysis** of the whole model: Bode with gain and phase margins, Nyquist, root locus, sensitivity, closed-loop step and impulse, poles.
- **Trim** and saved operating points.
- The **PID Tuner** (speed and robustness sliders, Ziegler–Nichols, SIMC) and one-click **Drive Tuning**.
- **Live tuning** while the model runs, and real-time pacing.
- **Buses** and solved **algebraic loops**.

New in 0.3.0:
- The PMSM speed-control example is ready for Control: its speed loop opens at the speed PI.
- Loop Analysis tells a truly unstable loop from one with a pole at the origin that the loop does not use, such as a rotor angle.
- A verification record for the whole stage (docs/verification/2026-11-10.md).

## 0.2.10 — 2026-11-10

Algebraic loops are solved.

- A loop with no state in it, such as y = u − k·y or y + y³ = 2, used to be an error. It is now **solved at each step** by Newton's method on one block in the loop, with a warning that names the loop. A small delay or filter in the loop avoids the cost.
- If such a loop has no solution, for example y = 1 + y, the run stops with an error that names the loop.
- Linearising and trim work through these loops too.

Checked: y = 3 − 2y gives 1, and y + y³ = 2 gives 1. A loop with a state, x′ = −y with y = x − 2y, decays as e^(−t/3).

## 0.2.9 — 2026-11-10

Buses: many signals on one wire.

- **Bus Creator** (Library › Routing) groups named signals into one wire. Name them, or leave the names empty to use the incoming signals' names (wire names or block names). Signals may be vectors.
- **Bus Selector** picks signals out of the bus by name, with one output per name, in any order. The bus may pass through subsystem ports and Goto/From tags on the way.
- A name that is not on the bus is a model error that lists the names the bus has.

Checked: three signals, one of them a vector, go through a bus and Goto/From tags and come out unchanged in a different order.

## 0.2.8 — 2026-11-10

Live tuning and real-time pacing.

- **Control › Live Tuning** opens a panel of sliders. Add any model variable: it gets a slider with a range around its value, and you can edit the ends.
- **Move a slider while the model runs** and the scopes respond at once. The blocks that use the variable are rebuilt with the new value at the next step, and the states are kept, so nothing jumps except what you changed.
- **Keep these values** writes the slider values to the variables, as one undoable edit.
- **Simulate › Pacing** runs the model in real time, or at ×0.1 to ×10, so you can follow it and tune by hand. It can change while the model runs.
- Tunable variables and the pace are saved with the model.

Checked: a gain changed live at 1 s gives exactly the same result as a Step block that changes at 1 s. A 2 s run paced at ×50 takes about 40 ms.

## 0.2.7 — 2026-11-10

One-click drive tuning.

- **Control › Drive Tuning** tunes a motor drive's cascade from the motor's own data: resistance, d and q inductances, torque constant and inertia. It works with DC, BLDC, PMSM and three-phase PMSM blocks.
- **Current PIs**, for the q and d axes or the armature, cancel the winding's pole, so the current loop crosses at the bandwidth you choose with 90° of margin.
- **Speed PI**: designed on the motor's mechanics as seen through the closed current loop. The speed PI can give a current or a torque reference.
- Say which PID is the speed loop and which are the current loops. **Apply** sets them in one undoable edit, changing the model variables they use where they use them.

Checked: for a 4-pole-pair PMSM, the current loop crosses at exactly 2000 rad/s with 90°. The speed loop crosses within 10 % of 200 rad/s with more than 60° of margin.

## 0.2.6 — 2026-11-10

The PID Tuner.

- **Control › PID Tuner** tunes a PID block in its real loop. The model is linearised with the loop cut at the PID's output, to give the plant the PID sees.
- **Two sliders.** **Speed** sets the loop's crossover frequency and **Robustness** sets its phase margin. The gains follow as you move them.
  - You see the gains now and after, the margins before and after, the closed-loop step response and |L|.
  - It designs a PI when the plant allows one and a PID when it needs one, or you can choose which.
- **Classic rules** alongside: Ziegler–Nichols (from the ultimate gain and period) and SIMC (from a first-order-plus-dead-time fit).
- **Apply** sets P, I, D and N in one undoable edit. If a gain is a model variable (Kp), the variable changes.
- Loop Analysis now says when the gain is zero because a block is at a limit.
- The DC motor speed example's reference now steps at 0.2 s, so its starting point is not at the PID's limits.

Checked: the DC motor's PID was tuned for 20 rad/s and 60°. Linearising the real model again with the new gains gives a 20 rad/s crossover and a 60° phase margin.

## 0.2.5 — 2026-11-10

Operating points: find where the model rests, and analyse it there.

- **Trim** (Control tab) finds the states where every derivative is zero. It holds the analysis-point outputs you choose at their values and changes the model variables you allow, for example a set point or a load. If it cannot meet everything, it says which equations are unmet.
- **Save** the result as a named operating point, as one undoable edit, kept in the model file.
- **Operating Points** lists the saved points. Loop Analysis can linearise around any of them.
- The pump and tank example is ready: its level is an output and its loop opens at the PI.

Checked: the tank held at 2 m with its set point free gives a set point of 2, a pump flow of Cv·√2, and a PI integral of Cv·√2 / I.

## 0.2.4 — 2026-11-10

More views of the loop in Control › Loop Analysis.

- **Nyquist**: the loop L(jω) with the −1 point. It shows the number of encirclements, the open-loop poles in the right half-plane, and the stability verdict.
- **Root locus**: the closed-loop poles as the loop gain is scaled from 0.001 to 1000 times. It marks the open-loop poles and the poles at today's gain.
- **Sensitivity**: |S| and |T| over frequency, and the peak sensitivity Ms as a robustness figure.
- Each view also has its own button in the Control tab.

Checked against textbook loops: K/(s+1)³ has its phase crossover at √3 rad/s and is stable for K < 8. At K = 10 it has two right-half-plane closed-loop poles and two encirclements.

## 0.2.3 — 2026-11-10

Control design starts: analyse the whole model, not one block.

- **Analysis points**: mark a wire's signal as a **loop opening**, an **input** or an **output** (Control tab, right-click a wire › Analysis point, or the Inspector). A small mark shows on the wire. Points are saved with the model and runs ignore them.
- **Loop Analysis** (Control tab) linearises the whole model between its points. It works around the initial state or the state at a time in the last run, and with motors and nonlinear blocks too.
- From a loop opening to itself you get the loop transfer: a **Bode plot with gain and phase margins**, whether the closed loop is stable, and the closed loop's **step and impulse** responses with rise time, overshoot and settling time.
- From an input to an output you get that transfer's Bode plot, step response and poles.
- **Copy A, B, C, D** puts the linear model on the clipboard.
- The DC motor speed example has a loop opening at its PID already: open it and press Loop Analysis.

Checked against closed forms: the mass–spring–damper's transfer function, and the DC motor position loop against the PID times the motor's voltage-to-angle transfer.

## 0.2.2 — 2026-11-10

The whole road ahead, in the window.

- Every feature still to come now shows on its ribbon tab, dimmed, with the release that brings it. Click one to see the dialog it will have.
- Two new ribbon tabs: **Control** (control design, arriving from 0.2.3) and **Modules** (ready-made systems such as the robot arm, and physical components).
- File › Roadmap lists every planned feature by release.
- View › Planned features hides them when you want the working tools only. When the ribbon is narrow, planned features move under More ▾.

## 0.2.1 — 2026-11-02

Automation: run models from the command line and from Python.

**Command line**: `datum-sim-cli`, installed next to the app.
- `run` a model and write the results as CSV or JSON, or print a summary. Set variables (`--set Kp=120`), block parameters (`--param PID:D=5`) and run settings (`--stop`, `--solver` …), pick signals, and reduce the points.
- `sweep` a variable and write one file per value; `check` a model (exit code 1 on errors, for build servers); `info` lists blocks, parameters, variables and signals; `examples`.

**Python**: `import datum_sim`. Open a model or an example, set variables and parameters, run, and get the results as NumPy arrays (or a pandas table). Sweep a variable, check, save. Install with `pip install "git+https://github.com/Edgar-Mendonca/Datum-Sim#subdirectory=py"`.

**Help › Automation** shows the commands for the open model, ready to copy.

The command line and Python use the app's own engine, so their results are the same as the window's.

## 0.2.0 — 2026-10-29

Reusable models: masks and My blocks.

**Masks**
- Give a subsystem a **mask** (Model › Mask, or the Inspector): parameters of its own with labels, units and defaults, a text on the block, its own help card, and typical ratings saved from the block's values.
- The blocks inside use the parameters by name; a parameter's value can use the model's variables and the parameters of masks around it. A masked subsystem is set in the Inspector like any block, and errors point at it.
- Look under the mask (right-click or the Inspector) to see and change the blocks inside.

**My blocks**
- Save any subsystem to **My blocks**; it appears at the top of the Library for every model. Drag it in or double-click it: each model gets its own copy, so changing a saved block later never changes models that already use it.
- Options › My blocks chooses the folder, so a team can share one on a network drive.

**Worked example**: a masked DC motor block used for two different motors in one model.

**Files**: models are saved in file format 2 (it can hold masks). Files from earlier versions open as before.

## 0.1.6 — 2026-10-29

Wires and the diagram: easier to draw, read and find your way in.

**Wires**
- Drag a wire's middle segment sideways to move it; the bends stay square.
- Alt-drag (or Ctrl-drag) from a wire to branch its signal to another input.
- Double-click a bend to remove it.
- **Signal names**: double-click a wire (or use the Inspector) to name the signal it carries. The name shows on the wire, on the printed diagram and in scope legends and results, and every wire from the same output carries it.

**Diagram**
- **Notes**: text notes on the diagram for explanations, reviews and teaching (Format › Note). Wires run over them and they are printed with the diagram.
- **Find** (Ctrl+F): find a block, or a named signal, anywhere in the model, inside subsystems too; choosing one opens its diagram and selects it.
- **Block colours**: colour blocks to mark the plant, the controller and the sensors (Format › Block Colour, or right-click).
- **Distribute**: space three or more blocks evenly, across or down.

## 0.1.5 — 2026-10-29

Scopes you can measure with, and a probe that reads any wire.

**Scopes**
- **Cursors**: two lines, A and B, that you drag across the plot; a table gives every signal at A and at B, the difference, Δt and 1/Δt.
- **Marks**: rise time (10–90 %), overshoot, peak and settling time (2 %) of the first signal, drawn on the plot.
- **Compare runs**: the last five runs are kept; overlay any of them, dashed in the same colours.
- **Axes**: drag up or down to zoom the y axis; a fixed y range; one plot per input (stacked) on a shared time axis. Layout and range are saved in the Scope block.
- **Pictures**: PNG as shown, PNG at three times the size for print, and SVG for papers and reports.

**Signal probe**
- Simulate › Log all signals logs every signal of the model. After the run, hover any wire to read its value at cursor A (or at the end of the run), inside subsystems too.

**Fixed**
- With every signal logged, the first run no longer opens an empty scope.

## 0.1.4 — 2026-10-29

Discrete control: controllers that run at a sample time, as in a microcontroller, and more motor and drive blocks.

**Discrete control**
- Discrete transfer function and discrete state space.
- Discrete integrator (forward Euler, backward Euler or trapezoidal) with limits and a reset input.
- Discrete PID with a filtered derivative, output limits and anti-windup (clamping or back-calculation).
- Rate transition, to pass a signal between sample times (hold, or a one-sample delay).
- **Sample-time colours** (View › Sample-time colours): every block is coloured by how often its output changes, with a legend: continuous, each sample time, constant, or several rates.

**Blocks**
- A reset input on the Integrator (rising, falling or either edge), located exactly.
- Goto and From: send a signal by name without a wire, within one diagram or across the whole model.
- Sources: square wave, triangle wave, chirp (frequency sweep), repeating sequence.
- Terminator, to end an output you do not need.

**Motors and drives**
- Switched reluctance motor (6/4, 12/8 …) with an asymmetric bridge, and typical ratings.
- DC link (with a diode rectifier that only charges it), inverter DC current, and a current sensor with gain, offset, bandwidth and noise.

**Worked examples**: a digital PMSM drive (10 kHz current loop, 1 kHz speed loop) whose DC link rises while the motor brakes; a DC motor with a digital and a continuous PID side by side; switched reluctance motor speed control.

**Checked**: the discrete blocks against their difference equations; power balance for the induction, synchronous, DC and BLDC machines; the switched reluctance motor's torque and energy balance. See [the verification record](https://github.com/Edgar-Mendonca/Datum-Sim/blob/HEAD/docs/verification/2026-10-29.md).

**Fixed**
- A signal resting at exactly zero (such as a reset input between pulses) could make the variable-step solvers take endless tiny steps.

## 0.1.3 — 2026-10-29

- Windows now lists the publisher as Datum.

## 0.1.2 — 2026-10-28

The motor library: DC, induction and synchronous motors, BLDC and stepper motors, and the pieces of a drive.

**Motors**
- DC motors: separately excited, shunt, series and compound, each with its field circuit.
- Induction motors: squirrel-cage, double-cage and wound-rotor (rotor voltages as an input, for starting resistors or a rotor-side drive), fed with three-phase voltages.
- Synchronous motors: permanent-magnet with three-phase inputs (surface or interior magnets), synchronous reluctance, and the wound-field salient-pole motor with damper windings used for large medium and high voltage drives.
- BLDC motor with ideal six-step commutation and Hall signals; two-phase hybrid stepper motor.
- **Typical ratings**: choose a rating in the Inspector (for example 400 V 11 kW, 3.3 kV 500 kW, 11 kV 5 MW) and every value is filled in at once, as one step you can undo. Replace them with nameplate data when you have it.

**Drives** (a new library group)
- Three-phase source, three-phase inverter (average model, or switched with the switching instants located exactly), PWM, encoder.
- Clarke and Park transforms and their inverses.

**Worked examples**: induction motor direct-on-line start, induction motor V/f speed control, PMSM field-oriented control with an inverter, BLDC speed control, a 3.3 kV synchronous motor on the grid taking a load step, a DC series motor starting a heavy load, and a stepper motor making full steps.

**Checked**: the induction motors' torque against the exact equivalent circuit at three slips, the DC motors' and the synchronous motor's steady states, the three-phase PMSM against the d–q PMSM, BLDC no-load speed, the stepper's step angle, the inverter's mean voltages and the encoder. See [the verification record](docs/verification/2026-10-28.md).

**Fixed**
- A zero-crossing that fell exactly on zero at the end of a step could be missed; the variable-step solvers now keep its sign and locate it.

## 0.1.1 — 2026-10-28

Dragging blocks from the library works on Windows, and small fixes from first use.

**Fixed**
- Blocks can be dragged from the Library onto the diagram again on Windows: a ghost of the block follows the pointer and the block lands where you drop it.

**Better**
- A wrong parameter shows its error in the Inspector as soon as you change it, before you press Run.
- When the scopes open under the diagram for the first time, the diagram fits itself into the smaller space.
- Dots show where a wire splits to several inputs.

## 0.1.0 — 2026-10-28

The first version: draw a model as blocks and wires, press Run and watch the scopes.

**Models**
- A block diagram editor: drag blocks from the library, connect outputs to inputs, and the wires find their own way around the blocks. Move, resize, flip, rename, copy and paste, undo and redo, zoom and pan, a minimap for big diagrams.
- About 45 blocks: sources (step, ramp, sine, pulse, clock, table, CSV file, random noise), math (gain, sum, product, divide, min/max, function, saturation), continuous (integrator with limits, derivative, transfer function, zero-pole-gain, state space, PID with anti-windup, transport delay), discontinuities (dead zone, rate limiter, relay, backlash, quantiser), discrete (zero-order hold, unit delay), routing (mux, demux, switch, selector), 1-D and 2-D lookup tables, and sinks (scope, XY graph, display, CSV file).
- Motors: a DC motor block and a permanent-magnet synchronous motor block (d–q model).
- Subsystems: select blocks and make them one block; open it to see inside; ungroup it again.
- Model variables: name a value once (R, L, Kp …) and use it in any parameter.

**Running**
- Five solvers: variable step (Dormand–Prince), stiff (Rosenbrock), and fixed-step RK4, Heun and Euler. Jumps in the inputs are hit exactly; relay switching and integrator limits are located exactly.
- Run, stop, pause and single step, with live scopes.
- Clear errors that point at the block: unknown names, sizes that do not fit, algebraic loops.
- Parameter sweeps: run the model for several values of a variable and compare the runs.

**Results and analysis**
- Scopes with cursors, zoom and PNG pictures; results as CSV, ready for Datum Plot.
- Bode plot, stability margins, step response and poles and zeros of linear blocks, and the rise time, overshoot and settling time of any signal, from the built-in Python engine.

**Worked examples**: mass–spring–damper, DC motor speed control (the motor built from blocks in a subsystem), DC motor position control, PMSM speed control, pump and tank level control, vehicle cruise control and a room thermostat.

**And** the Datum family window: ribbon, File page, options, print to PDF, a ? card beside every tool, light and dark themes, recovery of unsaved work and updates from inside the app.
