# Datum Sim: project memory

> **Paste this file at the start of each new session**, or just open the repo: `CLAUDE.md` tells Claude to read it.
> It records what exists, why, and what comes next. Update it at the end of every session.

| | |
| --- | --- |
| **Product** | Datum Sim: model and simulate dynamic systems (block diagrams, control design, motors; physical components later) |
| **Current version** | 0.2.1 (2026-11-02) |
| **Repo** | `Edgar-Mendonca/Datum-Sim` · branch `claude/dreamy-babbage-dyf9nr` (the first branch pushed, so the default branch) |
| **Stack** | Rust engine (`crates/core`), Tauri 2, SolidJS + strict TypeScript, uPlot for scopes; bundled CPython 3.13 with numpy, SciPy and python-control for analysis |
| **Identifier** | `com.edgarmendonca.datumsim` · files `.dsim` · installer `DatumSim-x.y.z-setup.exe` |
| **Accent** | Orange `#C2410C` (`--blue2` `#A3360A`, `--sky` `#F6C3A5`, `--pale` `#FCEEE6`, `--sel` `#F9E0D1`, `--sel2` `#F0C2A6`; dark `#F08A5D`; dark File sidebar `#5C220A`) |
| **Code size** | about 9 500 lines: engine 5 300 (Rust), shell 1 150 (Rust), window 2 000 (TS), Python 250, tests in each |
| **Installer** | `DatumSim-0.2.1-setup.exe`, 90 MB with the Python runtime inside (built by `release.yml`) |
| **Reference repos** | `Edgar-Mendonca/Datum` (FAMILY, MEMORY, brain), `Edgar-Mendonca/Datum-Plan` (reference code), `Edgar-Mendonca/Datum-Plot` (bundled Python), `morluto/rea` (how a hard tool is built and tested) |

---

## 1. Architecture

`crates/core` is the engine (pure Rust, no Tauri): the model and its edits, the block library, the compiler, the solvers, results, wire routing and sweeps. `src-tauri` is the shell: commands, files, the run thread, the Python engine and the updater. `ui` is the window: it draws what the engine returns and sends edits as operations. `py` is the Python analysis engine.

### How a run works

1. `compile.rs` flattens subsystems (their In and Out blocks become pass-throughs), evaluates every parameter with the model variables, infers signal widths (iterating to a fixed point), and sorts blocks by direct feedthrough (Kahn's algorithm). A cycle without a state is an algebraic loop error naming its blocks.
2. Each block (`rt.rs`) has `out` (outputs from state and inputs), `deriv` (continuous states), `update` (at accepted steps: discrete states, modes, histories), `next_hit` (times the solver must land on: jumps and samples) and `zc` (zero-crossing surfaces).
3. `solve::drive` steps the system: fixed step (Euler, Heun, RK4) or variable step (Dormand–Prince 5(4) with dense output; Rosenbrock 2(3) for stiff systems). It never steps over a hit, locates zero-crossings by bisection on the dense output, and calls the model at every accepted step (log, update, stop/pause).
4. The shell runs this on a thread and streams new samples to the window (`sim-live`, about 20 a second); `sim-done` ends it. Full results stay in Rust; the scopes ask for each zoom level reduced with peaks kept (`decimate_multi`).

### Files

| File | What it does |
| --- | --- |
| `crates/core/src/expr.rs` | Our expression parser: numbers, variables, + − * / ^, comparisons, functions, matrices `[1 2; 3 4]`; fast slot evaluation for the Function block |
| `crates/core/src/model.rs` | Model, diagrams, blocks (colour, mask), wires (name), variables, run settings; `.dsim` format 2 read (migrations from 1, repair of damaged files) and write |
| `crates/core/src/doc.rs` | Edit operations (add, move, resize, set parameter, rename, flip, delete, connect, bend points, paste, group into a subsystem, ungroup, variables, settings, batch) with snapshot undo; copy |
| `crates/core/src/discrete.rs` | Discrete blocks (0.1.4): discrete TF and state space, discrete integrator (3 methods, limits, reset), discrete PID (filtered D, clamping/back-calculation); square, triangle, chirp, repeating-sequence sources. Discrete blocks keep their own state and change only at sample hits |
| `crates/core/src/checks.rs` | Checks on signals (0.8.2): `Check` (kind, interval, max/min, target, band/tol, level/dir, events), `measure`, `run_checks`, `crossing`, `num` |
| `crates/core/src/baseline.rs` | Baselines (0.8.3): `Policy`, `Tol`, `Saved`, `save`, `load`, `read_case`, `compare` |
| `crates/core/src/report.rs` | The study report (0.8.6): `html(st, runs, dir, when)` one self-contained page (verdict, checks table, per case its values and a plot of each checked signal with limits, the reading point and the baseline band, provenance, input files); `utc`, `now` |
| `crates/core/studies/*.dstudy` | Example studies (0.8.6), built in via `study::EXAMPLES`: `pmsm-shaft`, `induction-start`, `inverter-heating`; open as `example:ID` |
| `crates/core/src/bundle.rs` | Bundles (0.8.4): `write`, `open` (unpacks to a temp folder removed on drop, checks every hash and refuses unlisted files or paths outside), `compare_verdict`, `sha256_hex` |
| `crates/core/src/study.rs` | Studies (0.8.1): the `.dstudy` file (`Study`, `Input`, `Case`), `run` (cases in file order, one with those it starts from), `case_json`, `slug` |
| `crates/core/src/api.rs` | Automation (0.2.1): `Session` with JSON requests (open, new, info, set_var, set_param, set_sim, check, run, sweep, save); blocks by path (names may hold '/'); results as JSON with point reduction |
| `crates/cli/` | `datum-sim-cli`: run, sweep, check, info, examples, example, serve (JSON lines for Python); exit codes 0/1/2; integration tests on the real binary |
| `py/datum_sim/api.py`, `py/pyproject.toml` | The Python API (`import datum_sim`): Model, Results (NumPy), sweep; talks to `datum-sim-cli serve`; finds it via DATUM_SIM_CLI, PATH, the installed app or a repo build |
| `crates/core/src/blocks.rs` | The block library: names, categories, parameters with units and hints, help text, sizes, ports, port names and positions, labels, typical ratings (from `motors.rs`); planned blocks |
| `crates/core/src/rt.rs` | How each block runs (about 45 kinds, including the DC motor and the d–q PMSM), transfer function → state space, roots → polynomials; hands motor and drive kinds to `motors.rs` |
| `crates/core/src/motors.rs` | The motor library (0.1.2): DC (sep. excited, shunt, series, compound), induction (cage, double cage, wound rotor; αβ frame, flux states), PMSM3, SynRM, wound-field synchronous with dampers, BLDC, stepper; Clarke/Park, three-phase source, inverter, PWM, encoder; typical-ratings presets from per-unit values |
| `crates/core/src/physical.rs` | Physical parts (stage C, 0.5.1–0.6.0): `Network` (across/through nodes, rigid links merged by weighted union-find, capacitive groups as states, the rest by Newton with per-unknown convergence, diode modes settled each evaluation), `NetRt` (one block per network; feedthrough found by probing), the parts of every domain (`ports_of`, `signals_of`, `part`), `plan` and `build`. `compile.rs` `lift_physical` turns each network into a `PhysNet` flat and its parts into `PhysTap`s |
| `py/console.py`, `src-tauri/src/console.rs`, `ui/src/console.tsx` | The Python console (0.6.2): its own Python process (not the analysis worker), JSON lines (code in; out, plot, model requests, done out); `model` is the Python API's Model with an engine the app answers through `datum_core::api::app_request` on the open model (changes under the lock as undoable edits, reads and runs on a copy); Stop kills the process |
| `crates/core/src/pyblock.rs`, `py/pyblock.py` | The Python block (0.6.5): one Python process per block, started on its first evaluation (a check never starts Python) and shared by its clones; `{"load"}` then `{"t","u"}` lines; continuous (pure f) or sampled (f once per sample, cached between out() and update(), may keep state); errors become the block's `fault()`, which the run loop turns into the run's error. The host sets the interpreter: the app (`py::pyblock_paths`, the runtime unpacked before a run that needs it), the CLI (DATUM_PYTHON or python3/python, the script beside the program or in the repository) |
| `crates/core/src/compile.rs` | Flatten, parameters, widths, sorting, signal layout, logged channels; the run loop; CSV; decimation; the linear model of one block for analysis |
| `crates/core/src/solve.rs` | Euler, Heun, RK4, Dormand–Prince 5(4), Rosenbrock 2(3); the stepping loop with hits and zero-crossings; solver conformance tests |
| `src-tauri/src/smoke.rs`, `ui/src/smoke.ts` | The smoke test (0.7.0): `--smoke FILE` makes the window drive the real bridge (open, check, run with a setup script, sweep, console, analysis engine) and write a report; exit 0/1/2 (passed, failed, timed out) |
| `crates/core/src/flight.rs` | The flight module (stage FL, 0.7.2 on): the 6-DOF rigid body (quaternion attitude, NED earth axes, body x forward z down), the standard atmosphere (`isa`), gravity; air data, aerodynamics (`Coef::loads`, stability derivatives with a smooth stall blend), propeller and engine, actuators (0.7.3); the Datum Trainer's data (`TRAINER`, the blocks' defaults and the examples' variables); aircraft trim and flight modes (0.7.4); Wind (Dryden filters), the sampled sensors IMU, GPS and AirDataSensor (`Sensor`, using `rt::Noise`) (0.7.5); Waypoint guidance (`Waypoints`, 0.7.6); the aircraft 3D view's frames (`frames`, 0.7.7); `width_hint` lets the body → gravity loop settle in `compile.rs` |
| `ui/src/aircraft3d.tsx` | The aircraft 3D view (0.7.7): three.js, as `robot3d.tsx`; frames from the `aircraft_frames` command; the plane from boxes in body axes, placed by S·R (S = diag(1, −1, −1): earth north-east-down to the picture's north-west-up); path, flown part, ground track, grid, drop line; Play at the block's speed |
| `ui/src/flight.tsx` | Modules › Flight › Aircraft Trim (0.7.4): the flight asked for, the free variables, the trim, the modes table, Start runs here (one Batch edit) and Save operating point |
| `crates/core/src/support.rs`, `crates/core/examples/support.rs` | The support matrix (0.6.12): reads the engine's tests and `ui/src/features.ts`, writes `docs/SUPPORT.md` and the README's facts |
| `crates/core/src/setup.rs`, `py/setup_runner.py` | Setup scripts for every entry point (0.6.11): the runner process, its cache and time limit; `compile::prepare` applies them |
| `crates/core/src/mfile.rs` | Parameter files (.m): split into statements (comments, `%{ %}`, `...`, `;`/`,`, matrices), translate to `expr` syntax, evaluate, merge into the model's variables (0.6.9) |
| `crates/core/src/measure.rs` | Value at a time (probe, cursors) and step-response marks (10–90 % rise, peak, overshoot, 2 % settling) |
| `crates/core/src/linalg.rs` | Dense LU with pivoting (for the stiff solver) |
| `crates/core/src/route.rs` | Orthogonal wire routing on a sparse grid (bend and shared-segment penalties, user bend points) |
| `crates/core/src/view.rs` | One diagram as the window draws it: blocks with port positions, labels, parameters, colours; routed wires with signal names (notes do not block routing); `find` across subsystems |
| `crates/core/src/sweep.rs` | Parameter sweeps on threads; values from any expression (`linspace(…)`) |
| `crates/core/src/examples.rs` | The worked examples, built in code |
| `crates/core/src/verify.rs` | Verification tests: blocks and models against closed-form answers |
| `crates/core/src/hardening.rs` | FAMILY §11: failed edits, random models, damaged files, speed gate |
| `crates/core/examples/dump.rs` | Writes `tests_ui/fixture.json` (the engine's real output) for the UI tests |
| `src-tauri/src/study.rs` | Studies page commands (0.8.5): `study_new`, `study_signals`, `study_open` (a bundle is checked and kept open), `study_save`, `study_check`, `study_run` (the open model when the study names its file; then baseline or bundle), `study_show` (a case into the scopes and history), `study_envelope`; `Last` keeps the last run's cases |
| `src-tauri/src/main.rs` | Commands: state, library, diagram, apply, history, copy/paste, examples, check, open/save, run/control, results/series, sweep, CSV, analysis, options, recovery, recent, updates |
| `src-tauri/src/py.rs` | The Python engine: one worker on demand, JSON lines with ids, progress lines, per-request time limits |
| `src-tauri/src/runtime.rs` | Unpacks the Python runtime pack from the installer (Plot's) |
| `src-tauri/src/update.rs` | The updater (Plan's, `REPO` = Datum-Sim) |
| `ui/src/main.tsx` | Window layout, sidebar, status bar, keys, start-up and recovery |
| `ui/src/store.ts` | Window state: model, diagram, selection, runs, results, menus, dialogs |
| `ui/src/api.ts` | Shell calls and the shapes they return |
| `ui/src/cmds.ts` | Every command (ribbon, menus, keys, Tell Me); run events |
| `ui/src/canvas.tsx` | The block editor: drawing, select, move, resize, wire, bend, pan/zoom, minimap, quick insert, context menu, keys |
| `ui/src/panels.tsx` | Library panel and Inspector (block parameters; the run settings and variables when the model is chosen). Since 0.6.6 the Inspector shows only while something is selected (or the model's name / SOLVER chip is clicked) |
| `ui/src/frame.tsx` | The frame around the diagram (0.6.6): the browser (Model tree, Library, Results), the bar above the diagram (crumbs, MODEL/RUN/SOLVER chips, view tools), the panel under it with five tabs (Scopes, Console, Scripts, Messages, Results); `kindIcon` gives every block kind its icon |
| `tools/icons.py` | The coloured icon set (family palette, ink in currentColor): writes the `<symbol id="i-…">` sprite into `ui/index.html`; `--sheet` writes a contact sheet. Edit icons there, never in index.html |
| `ui/src/study.tsx` | Simulate › Studies (0.8.5): cases, checks and inputs tables, the results grid (a row opens the case at its first failure), provenance, the study file as text; `openCase` |
| `ui/src/scope.tsx` | uPlot scopes (live, zoom x and y, sweep overlays, cursors A/B, step marks, compare runs, stacked plots, fixed y range, PNG, 3× PNG, SVG, CSV), XY graph, the dock, Scopes and Results pages |
| `ui/src/ribbon.tsx` | Title bar, quick access, Tell Me, the ribbon (Model, Simulate, Analyze, View, Help, contextual Format) |
| `ui/src/backstage.tsx` | File page: examples, recent, export, options, updates |
| `ui/src/print.tsx` | Print: diagrams (with subsystems), scopes and a results report as pages |
| `ui/src/dialogs.tsx` | Variables page, Issues page, sweep, analyses, step specifications, help pages, recovery |
| `ui/src/help.tsx` | The `?` cards; block cards come from the library |
| `ui/src/roadmap.tsx` | File › Roadmap from `docs/site.json` |
| `ui/src/styles.css`, `ui/src/ui.tsx`, `ui/index.html` | Plan's styles (orange accent) and components; the icon sprite |
| `py/worker.py`, `py/datum_sim/linear.py` | The Python worker and the linear analyses (python-control) |
| `py/tests/test_worker.py` | Python tests against closed-form answers and the protocol |
| `tests_ui/run.cjs` | 61 UI checks of the built window with a mocked bridge (the fixture also holds the induction motor start's diagram) |
| `tests_ui/realapp.sh` | Screenshots of the real app under Xvfb (xdotool steps) |
| `docs/verification/2026-10-27.md`, `2026-10-28.md`, `2026-10-29.md` | Verification records: 0.1.0 (solvers, blocks), 0.1.2 (motors and drives), 0.1.4 (discrete control, motor extras, power balance): what was checked, numbers, what was not |
| `docs/PLAN-0.1.md`, `docs/PLAN-0.1.x.md`, `docs/PLAN-0.2.md`, `docs/PLAN-0.3.md`, `docs/COVERAGE.md` (internal: what a simulator is expected to do and what we cover, rewritten at 0.6.10; was the comparison at 0.2.0), `docs/site.json`, `CHANGELOG.md` | The plans, the public summary and roadmap, the change log |

### Release flow

`release.yml` (windows-latest): checks the tag matches the version, builds the newest embeddable CPython 3.13 with `py/requirements.txt`, **runs the Python tests on that runtime**, zips it into `src-tauri/runtime.zip`, builds one NSIS installer with it inside (`tauri.release.conf.json`), writes `SHA256SUMS.txt`, takes the notes from CHANGELOG and publishes the GitHub Release. Run it by pushing a tag `vX.Y.Z` or from the Actions tab. Every update downloads the whole installer (Plot's rule); the runtime is unpacked again only when `py/runtime.txt` changes.

### How we build (from PLAN-0.1 §2; practices taken from morluto/rea)

- Layers point inward: `crates/core` ← `src-tauri` ← `ui`. One owner per meaning: the block library (`blocks.rs`), port geometry (`blocks::port_xy`, drawn by the window), widths (the compiler). Expected failures are typed errors with the block's id, never panics.
- Test depths: module tests in each file; solver conformance in `solve.rs`; closed-form verification in `verify.rs`; boundary tests (file reader, Python protocol); acceptance (UI tests and real-app screenshots).
- Goldens come from closed-form answers or published values (Robertson, Hairer & Wanner).
- Dated verification records in `docs/verification/`, listing what was not verified.
- Report only checks that ran.

### How we work

1. The user reviews a release and sends screenshots.
2. Reproduce first.
3. Big asks get a plan file and questions; build after the answers.
4. Engine first (with a test), then the UI.
5. Check every change in the real app (Xvfb screenshots, `tests_ui/realapp.sh`).
6. Add a UI test for every bug.
7. Run all checks: clippy `-D warnings`, `cargo test` (with the hardening and verification tests), the Python tests, the UI type-check and UI tests, `cargo deny check`.
8. Release.
9. Report in plain language: what changed, what was checked, what is not done.

## 2. Decisions

| Version | Decision | Why |
| --- | --- | --- |
| 0.8.1 | Phase 1 stops at 0.8.7; 0.9.0 comes after the user's check, and fixes ship as 0.8.x first. A study case that continues another carries its continuous states and time, not discrete blocks' memories (they restart, and the notes say so) | The user, 2026-12-13; carrying a block's private state needs a state interface on every discrete block, not worth it before a study needs it |
| plan | Plan's Network Diagram gives only the viewport ideas; the block editor's interaction layer and the wire router are new | Plan's diagram is read-only with fixed wires through boxes (found in session 1) |
| plan | Undo with whole-model snapshots and ops in, as Plan's `doc.rs` does | Simple, and a failed edit leaves the model exactly as it was (FAMILY §11) |
| plan | Own expression parser (`expr.rs`), not evalexpr | evalexpr is AGPL-3.0 from v12; meval/fasteval unmaintained; we need symbolic work later anyway |
| plan | Block interface: outputs, derivatives, update (major steps), next hit, zero-crossings; feedthrough; sorting on feedthrough edges; a cycle without state is an algebraic loop error | How open simulators are built; ideas only, no GPL/AGPL code |
| plan | Own orthogonal wire router in Rust | libavoid is LGPL, elkjs EPL; a router in the engine is testable and fast |
| plan | Take rea's practices (inward layers, test depths, goldens, verification records); never use rea against another simulator | The user asked for a strong way of building; reverse-engineering other simulators would break their licences and FAMILY §13 |
| 0.1.0 | **Orange accent `#C2410C`** (a new family accent) | The user's answer 1 (session 2); distinct from blue, teal and violet; 5.2:1 on white |
| 0.1.0 | **Python from the start** (numpy, SciPy, python-control only), started on the first analysis | The user's answer 2: "add Python in the beginning, not too big"; lazy start keeps launch fast |
| 0.1.0 | **uPlot** for scopes in the family chart style (Chart.js stays for small charts) | The user's answer 7; Chart.js is too slow for long live signals |
| 0.1.0 | **Own Rosenbrock 2(3) stiff solver** instead of diffsol's BDF for now | The block system is a black box stepped by our loop (hits, zero-crossings, streaming, stop/pause); a one-step method with a finite-difference Jacobian and dense output fits that loop with no dependency. Robertson and Van der Pol (μ = 1000) pass. diffsol stays the candidate for DAEs in 0.4 |
| 0.1.0 | Signals are vectors with inferred widths; most blocks work element by element | Mux/Demux and vector constants from the start, without a second signal type later |
| 0.1.0 | Piecewise-constant sources use the step's start time inside a step (`Ctx::tseg`) and the solver lands on every jump (`next_hit`) | A step input never smears across a solver step: the step time is hit exactly with every solver |
| 0.1.0 | Subsystems from 0.1 (create, open, ungroup, nest); masks in 0.2 | The user asked for subsystems in the first build |
| 0.1.0 | **Motor blocks**: DC motor and PMSM (d–q) as library blocks, plus a DC motor built from blocks in a subsystem as an example; induction motor in 0.2 | The user asked for motor simulation; a library block is fast and exact, the subsystem shows how it is built |
| 0.1.0 | Ribbon Model · Simulate · Analyze · View · Help with a contextual Format tab; planned tools dimmed with their release | The user agreed (answer 6); Plot's "whole UI laid out" rule |
| 0.1.0 | One installer with Python inside; every update downloads it whole | Datum Plot's rule (the user did not ask otherwise; question 8 left open) |
| 0.1.0 | The branch `claude/dreamy-babbage-dyf9nr` is the default branch, as in the other apps; signing waits for 1.0 | Question 9 left open; the family's way |
| 0.1.0 | Send to Datum Plot = a CSV Plot can open (time first, named columns) | Plot opens only `.dplot` files from the command line; a direct hand-over needs a change in Plot |
| 0.1.0 | `zip` 9 (not 2 as in Plot) in the shell | cargo deny: three advisories in zip 2.x (RUSTSEC-2026-0367/0368/0369) |
| 0.1.1 | Library drag uses plain mouse events with a ghost, and the window's `dragDropEnabled` is off | On Windows Tauri catches drags for file drops, so HTML drag-and-drop never reached the diagram (the user's Windows test); mouse events behave the same everywhere and can be tested |
| 0.1.1 | User libraries (0.2) will be **copied** into models, not linked | The user: "whichever is simpler, safer and faster" |
| 0.1.1 | Order: motors (0.1.2), discrete control (0.1.3), then wires and scopes; live tuning moves to 0.3 | The user's answers in PLAN-0.1.x §5 |
| 0.1.2 | Machines in their natural frames: induction in the stationary αβ frame with flux linkages as states (no speed-dependent frame, wound-rotor voltages turned by p·θ); synchronous machines in the rotor dq frame with Park inside; three-phase signals are width-3 vectors; transforms amplitude-invariant | Exact steady states against the equivalent circuit; one signal type; inductance matrices inverted once at build |
| 0.1.2 | **Typical ratings** live in the engine (`motors::presets`, served with the library) and the Inspector applies one as a single `Batch` of `SetParam` | One owner for the numbers, testable, one undo step; values come from per-unit typical data (Zb = V²/S, J = 2H·S/ω²), stated as typical, never as a real machine |
| 0.1.2 | A new library group **Drives** (source, inverter, PWM, transforms, encoder); motors stay in **Motors** | The user's "all motor types" brings drive pieces that are not motors |
| 0.2.1 | **Automation first** (the user, after the comparison): one JSON session API in the core; a separate `datum-sim-cli` binary (not the GUI exe, whose Windows subsystem cannot print), installed next to the app as a resource; Python talks to `serve` over JSON lines, so no compiled extension and any Python ≥ 3.9 works | Thin, testable, same engine as the window; the release tests the Python API on the bundled runtime against the release CLI |
| 0.2.0 | **Masks** are on the subsystem block (`Block.mask`: params, icon text, help, presets); values live in the block's `params` like any block's. Flattening opens a scope per masked subsystem; `scope_vars` evaluates each mask's values in the scope around it, so inner names hide outer ones and the model's variables | One evaluation path for every block; errors point at the subsystem |
| 0.2.0 | **My blocks** are `.dsimblock` files (name, help, a library clip of the subsystem moved to 0, 0) in a folder (Options; default the app's data folder); adding one pastes a copy | The user's choice: copied, not linked (PLAN-0.1.x §5); a shared folder works for teams |
| 0.2.0 | File **format 2** (masks); format 1 files need no change | Older apps refuse a format 2 file with a clear message instead of losing the masks |
| 0.1.6 | **Signal names** live on wires (`Wire.name`); NameWire names every wire from the same output; flattening uses the name for the source's output name, so legends, results and the probe show it | One signal, one name, wherever it is read |
| 0.1.6 | Moving a wire segment writes the whole moved path's corners as the wire's bend points; the router keeps a wire through its bend points | No new routing mode; undo, files and printing work unchanged |
| 0.1.6 | Notes are a block kind (`Note`) that flattening skips; colours are `Block.color` from `blocks::COLOURS` | Notes move, copy, undo and print like blocks; one owner for the colours |
| 0.1.6 | A double-click on a wire is two presses on the same wire within 450 ms (the browser did not report dblclick on a wire after the first press selected it) | Works the same in every WebView; tested |
| 0.1.5 | Scope layout and y range are **Scope block parameters** (layout, ymin, ymax), set from the scope's More menu as undoable edits | Saved with the model, one owner, no window-only state |
| 0.1.5 | Cursor values, step marks and the probe's values come from the engine (`value_at`, `step_marks` in `measure.rs`); the window only draws | "The window never calculates" |
| 0.1.5 | **Log all signals** is a run setting (`SimSettings.log_all`); probe channels carry `probe: true` and the block (or subsystem) and port the wire leaves from | One logging path; sinks and the probe never mix |
| 0.1.5 | The shell keeps the **last five runs** (plus the current) for Compare; channels are matched by name | Small, enough to compare a few tunings |
| 0.1.4 | Discrete blocks keep their own state inside the block (not the solver's state vector) and change only at sample hits; at a hit the output is computed from state and input, then `update` moves the state on | Same pattern as ZOH and unit delay; no solver changes; exact difference equations |
| 0.1.4 | **Rates** worked out in the compiler (`Rt::rate`, fixed point over inputs: constant < continuous/discrete < mixed); `rates` command; View › Sample-time colours | One owner (the engine); the window only colours |
| 0.1.4 | **Goto/From** resolved in flattening: a From becomes a pass-through fed by its Goto's source; local = same diagram, global = anywhere | No runtime cost, errors point at the block |
| 0.1.4 | Zero-crossings count only strict sign changes (with the last non-zero sign kept) | A signal resting at zero made endless tiny steps |
| 0.1.4 | Release order for the bigger build: 0.1.4 discrete + motor extras, 0.1.5 scopes + probe, 0.1.6 wires, 0.2.0 masks + My blocks; buses and algebraic loops move to 0.3 | The user: "as you please" (PLAN-0.2 §7) |
| 0.1.3 | **Publisher "Datum"** in `tauri.conf.json` (`bundle.publisher`); copyright stays "© 2026 Edgar Mendonca". Discrete control, wires and scopes move to 0.1.4, 0.1.5 and 0.1.6 | The user's family-wide change (hub FAMILY §9); a patch release takes the next number |
| 0.6.5 | The Python block runs out of process (one Python per block, JSON lines), not embedded (no PyO3): the engine stays pure Rust, the host chooses the Python, and a crash cannot take the app down; about 0.5 ms per call, so it is documented as slower than built-in blocks | Same reasons as the console; the engine's other users (CLI, tests) keep working without Python |
| 0.6.4 | Building is in the one session API (requests add/connect/link/delete/rename/kinds), so the console, `serve` and the Python API share it; an add is one Batch edit (one undo) with the new id taken from `m.next`; blocks without a place go in the first free slot of a six-wide grid; ports by 1-based number or label; lists become vectors, lists of lists matrices | One API for every caller; one undo per block; scripts can place nothing and still get a tidy diagram |
| 0.6.3 | The setup script runs in a fresh namespace seeded with the variables' values; the variables it gives new numeric values become overrides for that run only (the model is unchanged, no undo entry per run); it runs before Run in the app only (not sweeps, analyses, the CLI or the Python API, whose check warns) | A run must not edit the model; dependent variables follow the overrides because they are evaluated in order |
| 0.6.2 | The console runs in its own Python process; `model` is the Python API's Model answered by the app on the open model (same JSON requests as `serve`); open/new/save are refused there (File page); figures are drawn by the console (uPlot), not matplotlib | One protocol for scripts inside and outside the app; a stuck script cannot freeze the window; the installer stays small (PLAN-script §3) |
| 0.6.1 | Two tabs for two questions: Analyze ("why does it behave so, and how to improve it": analysis points, loop and single-block linear analysis, trim, tuning, step specs, spectrum) and Results ("what came out, and where it goes": scopes, results, export, print); the Control tab's tools joined Analyze, Live Tuning went to Simulate | The user's idea (keep both Analyze and Results), with my recommendation to merge Control into Analyze so every Bode lives on one tab |
| 0.5.3 | Diode modes are settled inside every evaluation (flip disagreeing diodes and re-solve, a few rounds), with continuous zero-crossing functions for the exact instants | Stepping with a stale mode dumped inductor energy through the off leakage (the buck converter read 5 % low) |
| 0.5.6 | Network Newton: converged when every unknown's step is tiny against its own size | One tolerance from the largest unknown let 1e-4 m³/s flows stay wrong beside 1e7 Pa |
| 0.5.6 | Cylinder chambers are internal nodes behind a port restriction (g_port) | A capacitance on a port node fights a tank's fixed pressure (singular) |
| 0.5.1+ | Motto: "Draw a dynamic system, run it and trust the result: free, open, and no coding needed." Order C → S (scripting) → U (ease of use) → D → E → F | The user, 2026-11-15 (ROADMAP §2.6, §6) |
| 0.5.1+ | Scripting uses the bundled Python unchanged (no matplotlib; plots go to Datum scopes), in its own process; `.m` files are read for assignments only, never run, and never named by product in public words | Keeps the installer small and the window safe; FAMILY §13 |
| 0.5.1 | Physical parts form networks solved inside one signal block (not a general equation compiler); rigid links merged; feedthrough found by probing | Keeps every solver, linearisation, trim and live tuning working unchanged (PLAN-0.6 §3) |
| 0.1.2 | Zero-crossing functions keep their last non-zero sign in the solver | A crossing landing exactly on 0 was lost (switched inverter test) |
| 0.1.1 | `site.json` has `about` and `steps` for the family site's app page (`/apps/sim`), kept true with every release (CLAUDE.md release step 6); README links to that page | The user's request; FAMILY §10. Checking found three overclaims, corrected: sweeps run in Rust (not Python), only the variable-step solvers locate switching exactly, and not every block has its own test yet |

## 3. Roadmap

✅ done · 🔜 next · ⬜ later

| Version | Item | Status |
| --- | --- | --- |
| plan | Read the hub, Plan, Plot and rea; web survey; PLAN-0.1, MEMORY, CLAUDE, icon | ✅ |
| plan | The user answers PLAN-0.1 §9 | ✅ (session 2: 1, 2, 3, 6, 7, 10; 4, 5 agreed in principle; 8, 9 left as the family default) |
| 0.1.0 | Engine: model, edits, 45 blocks, compiler, five solvers, events, routing, sweeps, examples, verification and hardening tests | ✅ |
| 0.1.0 | Shell and window: family ribbon, File page, Options, Help, Roadmap, editor, inspector, scopes, subsystems, Python analyses, print, updater | ✅ |
| 0.1.0 | CI, release workflow with the Python runtime, cargo deny, UI tests | ✅ (CI green on Linux, Windows and macOS, run 1) |
| 0.1.0 | First release through the updater | ✅ (2026-10-28; Release run from the Actions tab: tag pushes are blocked from Claude sessions) |
| 0.1.x | Check on a Windows PC: installer, Python first start, printing to PDF, updater | ✅ (the user: "it works"; library drag-and-drop did not) |
| 0.1.1 | Library drag-and-drop fixed on Windows; live parameter checks; dock re-fit; branch dots | ✅ |
| 0.1.2 | Motor library: all DC, induction and synchronous types, BLDC, stepper, drive pieces, LV/MV/HV presets (PLAN-0.1.x §6) | ✅ (switched reluctance, DC link and current sensor blocks, power-balance checks: later) |
| 0.1.3 | Windows publisher name "Datum" (family-wide change) | ✅ |
| 0.1.4 | Discrete control: discrete TF/SS, integrator, PID, rate transition, sample-time colours; integrator reset; Goto/From; sources; SRM, DC link, inverter DC current, sensor; power-balance checks (PLAN-0.2 A) | ✅ |
| 0.1.5 | Scopes: cursors, y-zoom, stacked plots, compare runs, signal probe, step marks, SVG (PLAN-0.2 C) | ✅ |
| 0.1.6 | Wires and diagram: branch from a wire, segments, signal names, notes, find, colours (PLAN-0.2 B) | ✅ |
| 0.2 | Masks and My blocks (copied), file version 2 (PLAN-0.2 D) | ✅ |
| 0.2.1 | Automation: command line and Python API, Help › Automation | ✅ |
| 0.2.2 | Planned features in the window (the Datum Mesh pattern): `ui/src/features.ts` register, dimmed ribbon groups with versions, greyed dialogs, Roadmap by release; Control and Modules tabs | ✅ |
| 0.2.3 | Analysis points (wire `point`), whole-model linearisation (`linearise.rs`), LTI engine (`lti.rs`), Loop analysis: Bode, margins, step, poles | ✅ |
| 0.2.4 | Nyquist, root locus, sensitivity | ✅ |
| 0.2.5 | Trim (Levenberg–Marquardt) and saved operating points (`Model.ops`) | ✅ |
| 0.2.6 | PID Tuner: loop shaping (speed, robustness), Ziegler–Nichols, SIMC | ✅ |
| 0.2.7 | Drive tuning (current PIs by pole–zero cancellation, speed PI) | ✅ |
| 0.2.8 | Live tuning (blocks rebuilt and swapped at the next step) and pacing | ✅ |
| 0.2.9 | Buses (Bus Creator, Bus Selector by name) | ✅ |
| 0.2.10 | Algebraic loops solved (tearing + Newton) | ✅ |
| 0.3.0 | Stage A milestone: examples ready for Control, verification record 2026-11-10, real-app check | ✅ |
| 0.3.1 | Spectrum and THD (`measure::spectrum`, radix-2 FFT over whole cycles) | ✅ |
| 0.3.2 | Space-vector modulation and dead time in the inverter and PWM | ✅ |
| 0.3.3 | Inverter losses and a Foster thermal network (one release; later items moved up one number) | ✅ |
| 0.3.4 | Induction machine saturation (ψ_sat, k) and an iron-loss output (R_fe) | ✅ |
| 0.3.5 | Induction parameters from the nameplate (`nameplate.rs`; needs I_A/I_N) | ✅ |
| 0.3.6 | Modules tab and the robot arm module (`robot.rs`, `ui/src/robot.tsx`) | ✅ |
| 0.3.7 | Drive examples: losses and junction temperature, harmonics, saturated start | ✅ |
| 0.4.0 | Stage B milestone: record 2026-11-10-drives, real-app check of the robot arm | ✅ |
| 0.4.1 | Any serial arm (`multibody.rs`: RNEA, mass matrix, forward dynamics; DH tables) | ✅ |
| 0.4.2 | URDF import (`urdf.rs`, roxmltree) and the 6-joint and 7-joint arms (`assets/robots`, meshes in `ui/public/robots`) | ✅ |
| 0.4.3 | 3D view (three.js, `ui/src/robot3d.tsx`, loaded lazily) | ✅ |
| 0.4.4 | Jacobian, inverse kinematics (damped least squares), tool paths | ✅ |
| 0.4.5 | Controllers for any arm, gravity and inverse-dynamics blocks, joint motors, armature | ✅ |
| 0.4.6 | Payload with table contact and gripper; tool force input; tool velocity output; box in the 3D view | ✅ |
| 0.4.7 | Task scheduler (step sequencer) | ✅ |
| 0.4.8 | Pick-and-place examples with both arms; compiler width hints | ✅ |
| 0.5.0 | Stage R milestone: record 2026-11-11-robotics | ✅ |
| 0.5.1 | Physical networks (`physical.rs`: across/through nodes, rigid links merged, Newton for the rest; one block per network) and the editor's physical ports and connections; rotational parts; gearbox example | ✅ |
| 0.5.2 | Translational parts; rack and pinion, lead screw | ✅ |
| 0.5.3 | Electrical parts (ideal switch, ideal and smooth diode, transformer, op-amp); diode modes settled at each evaluation; Pulse/Square edge fix | ✅ |
| 0.5.4 | Thermal parts; heat ports on resistor, switch and diode (`Prim::Res.heat`) | ✅ |
| 0.5.5 | Physical DC motor and PMSM (`Prim::Dq`), joint flange; signal Connect no longer drops a physical wire on the same port number | ✅ |
| 0.5.6 | Hydraulics (cylinder chambers behind a port restriction); Newton converges per unknown | ✅ |
| 0.5.7 | Examples: hbridge, buck, motorheat, press, robotjoint | ✅ |
| 0.6.0 | Stage C milestone: record 2026-11-15-physical | ✅ |
| 0.6.1 | Easy to find your way, first step: tabs Model · Simulate · Analyze · Results · Modules · View · Help (Control merged into Analyze), one home per tool, Modules by area, library families, examples by topic, Help › Where Is…? (`ui/src/where.ts`), Tell Me finds tasks | ✅ |
| 0.6.2 | Python console: `py/console.py` (own process), `src-tauri/src/console.rs`, `ui/src/console.tsx`; `api::app_request` answers its `model` on the open model | ✅ |
| 0.6.3 | Scripts kept with the model (`Model.scripts`, `Op::SetScripts`), the console panel's Scripts tab, the setup script (`run_setup` before `run`, values as overrides for that run); url/cookie updated for two advisories | ✅ |
| 0.6.4 | Build from code: session requests add, connect, link, delete, rename, kinds (also in `serve` and the Python API: `ds.new()`, `Model.add/connect/link/delete/rename/kinds`); example `scripting`; Tell Me matches every word | ✅ |
| 0.6.5 | Python block (`pyblock.rs`, `py/pyblock.py`): f(t, u), continuous or sampled (state allowed); `Rt::fault` stops a run with a block's own error; code box in the Inspector | ✅ |
| 0.6.6 | A professional look, step 1 (`docs/PLAN-look.md`): coloured icons (`tools/icons.py`), the plain left rail, the browser (Model tree, Library, Results), the bar above the diagram with MODEL/RUN/SOLVER chips, one panel under the diagram with five tabs, the Inspector on selection, the model's facts in the title bar (`ui/src/frame.tsx`) | ✅ |
| 0.6.7 | A professional look, step 2: the home page in Datum Plot's style. New tiles with drawn pictures and five starter models (`examples::STARTERS`: new-loop, new-drive, new-circuit, new-mech, new-robot; not listed as examples; `verify::starters_run` checks their known answers); Recent with a picture of each saved model's last run (window storage, `keepRecentThumb` in `cmds.ts` finish); Examples with a count, chips, search, sub-headings (`GROUPS` in `backstage.tsx`) and a picture of each example's real result (`ui/src/thumbs.json` from `cargo run --release -p datum-core --example thumbs`; `verify::every_example_has_a_thumbnail`) | ✅ |
| 0.6.8 | Fix: the File sidebar uses the family's line icons (`SIDEBAR` in `tools/icons.py`, symbols `i-bs-*`, copied from Datum Plot); the coloured set forced to white made filled shapes into blobs | ✅ |
| 0.6.9 | Import parameter files (.m) (`mfile.rs`): plain assignments become model variables, read and never run; a `[unit]` at the start of the comment becomes the unit, the rest the note; `s.f` becomes `s_f`; values may use earlier names and the model's; control flow, calls, strings and cells are skipped and listed by line; one edit (undo); session request `import_params` (text or path), shell command `import_params`, Model › Import Parameters and the Variables page, `Model.import_params(path)` in Python | ✅ |
| 0.6.10 | The import made exact (the technical study's P0): values not formulas (`mfile::literal`, shortest round-trip text), `.*` element-wise in `expr` (`Node::Bin('.')`), nothing read inside if/for/while/switch/try/function blocks however deep, a unit or note change alone counts (`mfile::Change`), a preview first (`import_params` with `preview`, the window's preview dialog with Import) | ✅ |
| 0.6.11 | Setup parity: the setup script runs inside `compile::compile` (`compile::prepare`; `setup.rs` with one long-lived `py/setup_runner.py` process, 60 s limit, answers cached per script and inputs), so Run, sweeps (per case), the check, analyses, live tuning, the CLI and Python agree; order model → setup → the run's overrides; the CLI uses DATUM_PYTHON or the installed app's Python (`%LOCALAPPDATA%/com.edgarmendonca.datumsim/runtime/N`), else stops with a clear message; every run keeps its `Inputs` (engine version, each variable's value and source, the setup outcome, the settings), in the run JSON, Python `Results.inputs` and the Results page | ✅ |
| 0.6.12 | README and support matrix generated from the source (`support.rs`, `examples/support.rs` → `docs/SUPPORT.md` and the README's facts block; `support_is_current` fails when stale, and checks site.json's counts); the signal Backlash fixed (the rotational one is now `RotBacklash`, old files upgraded); `model::SOLVERS` owns the solver list | ✅ |
| 0.7.0 | Milestone: the scripting verification record (`docs/verification/2026-12-11-scripting.md`); the smoke test of the real bridge (`src-tauri/src/smoke.rs`, `ui/src/smoke.ts`; `datum-sim --smoke FILE`), run on the installed app by `release.yml` before publishing; the sweep dialog's plain lists fixed | ✅ |
| 0.7.1 | Cross product (`Cross`), matrix product (`MatMul`, matrices row by row), band-limited white noise (`BandNoise`, variance PSD/ts, one seeded sequence per element); known-answer tests for them and for the 2-D lookup table | ✅ |
| 0.7.2 | Flight module begins (`flight.rs`): Rigid body 6DOF, Standard atmosphere, Gravity; the Flight family in the library and group in Modules | ✅ |
| 0.7.3 | Air data, Aerodynamics, Propeller and engine, Actuator; the Datum Trainer (`flight::TRAINER`); the Glide example (Flight topic) | ✅ |
| 0.7.4 | Aircraft trim (`flight::trim`: level, climb, coordinated turn), flight modes (`flight::modes`), Modules › Flight › Aircraft Trim (`ui/src/flight.tsx`), the Trimmed cruise and modes example | ✅ |
| 0.7.5 | Wind (steady, (1 − cos) gust, Dryden turbulence), IMU, GPS, Air data sensor; the Aircraft and Autopilot masked subsystems (`examples::aircraft_sub`, `autopilot_sub`); the Autopilot example; Modules › Flight › Wind and Sensors | ✅ |
| 0.7.6 | Waypoint guidance block; the Mission example (route from its setup script, Mass and CG study script, Track XY graph); the shared `fly`/`start_trimmed` helpers; the File page's Showcase tile; Modules › Flight › Mission Example | ✅ |
| 0.7.7 | Aircraft 3D view (`AircraftView`, `flight::frames`, `aircraft_frames`, `ui/src/aircraft3d.tsx`), in the Autopilot and Mission examples | ✅ |
| 0.7.2–0.8.0 | Stage FL, flight (`docs/PLAN-flight.md`): lookup tables, 6DOF body, atmosphere, aerodynamics, propeller, the invented Datum Trainer, trim and flight modes, autopilot, mission, 3D view | ⬜ |
| 0.8.1 | Study files (`study.rs`, `.dstudy`): cases with stop time, run settings, overrides, block parameters, input files, a start from another case's end or an operating point; `datum-sim-cli study`, the `study` request, `ds.Study` | ✅ |
| 0.8.2 | Checks (`checks.rs`): peak, min, final, mean, RMS, settling, overshoot, rise, cross, order; each result with signal, time, interval, limit, value, unit, pass and a line of text; `study::Verdict` and the exit code (0 pass, 1 a failure, 2 an error); `summary.json` | ✅ |
| 0.8.3 | Baselines (`baseline.rs`): `--save-baseline`, `baseline.json` with the policy and one full-precision CSV per case; comparison on the baseline's points (linear), envelope = the baseline's min and max over ± shift widened by abs + rel·|y| + range·span, per-signal tolerances; the first point out with run, baseline and allowed values | ✅ |
| 0.8.4 | Provenance (`study::Prov` per value: source, ref, unit, set by; `UsedFile` with SHA-256; `FileRef::Hashed` checked) and bundles (`bundle.rs`, `.dbundle` zip: manifest with hashes, study, model with its files under inputs/, baseline, results, summary); `--bundle`, rerun `study X.dbundle` with the verdict compared; `summary_json` in core | ✅ |
| 0.8.5 | The Studies page (`ui/src/study.tsx`, `src-tauri/src/study.rs`): cases, checks, inputs with sources, Run all, the results grid; a row opens that case in the scopes with cursor A at the first failure and the baseline's band (`baseline::envelope`); Save Baseline, Make Bundle; a bundle opens read-only | ✅ |
| 0.8.6 | The report (`report.rs`: `--report`, `run(report=)`, the request's `report`, Studies › Results › Report… with Print and Save as Web Page) and example studies (`studies/`, `example:ID` for the CLI, Python and Open; listed on the empty Studies page); new example `pmsmshaft` (PMSM drive, flexible shaft and load) | ✅ |
| 0.8.7 | Phase 1 close: `docs/verification/2026-12-13-studies.md`; the smoke test's study step (the PMSM example study bundled with `study_run`'s `out` and rerun from the bundle to the recorded verdict, its report checked). 0.9.0 waits for the user's check | ✅ |
| 0.8.8 | Audit fixes I: `Sim.bad` (a logged signal not finite stops the run, named with its time), `NetRt.fail` (a network with no solution at an accepted step stops the run), the network Newton also needs its residual down 1e6 or near zero, `Results.t_end` and `Sim.max_points` (checks on a truncated log are "not judged"; a study's next case starts from the true end time; progress from `t_end`) | ✅ |
| 0.8.9 | Audit fixes II: trust (`src-tauri/src/trust.rs`, `App.trusted`, `Out.code`/`trusted`, `compile::code_in`, `compile_with(setup)`, `py::ensure_for(app, m, trusted)`; `trusted.json` of SHA-256s; the trust bar and Show Code; studies `[trust:SHA]` and `trust_hash`), Python block deadlines (`pyblock::CALL_MS` 10 s, `LOAD_MS` 60 s, `cancel()` on Stop), To File only inside the model's folder (`to_file_path`) | ✅ |
| 0.8.10 | Audit fixes III: an unknown solver is a compile error (`compile_with`); `Model.repaired` (never saved) lists what reading a file repaired (ids, dropped wires, run times, step and tolerances), shown as warnings by every check and once when the window opens the file; ids above u32::MAX/2 refused | ✅ |
| 0.9.0 | Phase 1 closed (0.8.1–0.8.10); `docs/PLAN-0.9.md` (phase 2 with defaults, built overnight on the user's word) | ✅ |
| 0.9.1 | Run report: `solve::Hooks::event` (which switching functions crossed, and which way), `Results.events` (first `MAX_EVENTS` = 10 000, `events_dropped`), `Results.rates` (each block's rate in words), `compile::RunReport::of` (settings, stats, by-block counts, notes on rejected steps and chattering); CLI `run --run-report FILE.json`, the `run` request's `report`, Python `Results.report`; the window's `run_report` command and `ui/src/runreport.tsx` (Results › Run Report, the RUN chip) | ✅ |
| 0.9.2 | Rates and sizes: `RateView.words` (`time_words`; "const.", "mixed"; empty when continuous) and `RateView.outs` (each output's width, leaf blocks); the diagram writes the words above blocks and a slash with the size on wires carrying more than one value, while Sample times is on; Simulate › Model Check (`C.modelCheck`: check, Sample times on, Issues) and a Rates section in Issues (blocks fed by several rates, a count per rate); the planned "Model Check" entry removed. Issues already selected their block (0.1) | ✅ |
| 0.9.3 | Networks say what failed: `physical::Labels` (node names "Part.port", each element's part, each node's domain) built in `build`; `Network::equation(i)` and `unknown(c)` in words with units (`Dom::units`, `through_word`, `across_word`); a failed solve names its worst equation and by how much; `check` names an unknown nothing sets (zero column) or an equation that depends on nothing (zero row); rigidly joined storage with two different set starts is refused (a start of 0 gives way); algebraic loops converge per signal and count a failure only on accepted steps, without keeping a failed guess (SIM-06) | ✅ |
| 0.9.4 | Events and live tuning: `Stats.max_h` (longest accepted step) and `nzc`; `RunReport.event_search` (how events were looked for and what could be missed); simultaneous events all in the timeline in block order; `Sim::take_rts_checked` refuses a live change that alters a block's kind, states, switching functions, output sizes or rate (the shell compiles the model with the old values to compare); the runner's swap also checks the rate (SIM-08, SIM-09) | ✅ |
| 0.9.5 | Discrete linearisation: `lti::c2d` (zero-order hold through one exponential of [A B; 0 0]), `at_z`, `grid_z` (to just below π/Ts), `bode_by` and `margins_by` (any frequency response), `margins_z` (adds the crossover at the Nyquist frequency itself); `linearise::report(.., ts)` adds `discrete` (poles in z counted inside, on and outside the unit circle; Bode; margins and closed-loop poles for a loop); `fastest_rate`; Loop analysis › Discrete tab with a Discrete Ts box | ✅ |
| 0.9.6 | Python reliability: `runtime::install(root, n, zip, works, progress)` unpacks into `N.part-PID`, checks python.exe is there and runs `import numpy, scipy, control`, renames into place, then deletes the zip and older runtimes except the newest older one; a failure keeps the zip and every runtime; `.unpacking` lock (stale after 10 min); the sampled Python block's cache is keyed by (t, u) (SIM-13, SIM-14) | ✅ |
| 0.9.7 | Reference cases: `docs/reference/` (first-order, discrete-integrator, rc-circuit, thermal-rc, spin-up, mass-spring), each `model.dsim` (built by `make.py` with the Python API) and `case.dstudy` (closed-form answers as checks with tolerances); `run.py` runs them all; `study::tests::reference_cases_pass` runs them on every change; a narrow check band reads "value ± tol" with the value at full precision (`checks::num_full`) | ✅ |
| 0.9.8 | Whole-state snapshots: `Rt::save`/`load` (with `rt::Pack`, `Unpack`, `unpack`) on every block with its own state (noise, integrator reset, derivative, transport delay, rate limiter, relay, backlash, ZOH, unit delay, discrete state space, integrator and PID, PWM, encoder, sensors, waypoints, tasks, payload, IK, physical networks' modes and warm start, Python block's held output); `Sim::shape`, `snapshot`, `restore` (all or nothing), `resumed` (the start instant's updates not done twice); `compile::run_xs`; study cases started from another restore the snapshot, or say why not (SIM-10) | ✅ |
| 0.9.9 | Run manifests: `manifest::of(model, path, results)` (model SHA-256 as run, the file's, `unsaved`, files read by blocks with SHA-256, settings, variable values and where they came from, the setup script's SHA-256, `python_info()` once per process for models with Python, live changes, steps and events); `Results.live` from `Control.swap_notes`; the shell keeps the model as it ran (`RunState.ran`); Run Report › What the run used + Save Manifest; CLI `run --manifest`; the `run` request's `manifest`; Python `Results.manifest`; each study case's `manifest` in summary.json (SIM-16) | ✅ |
| 0.9.10 | Licences beyond Rust: `scripts/licences.py` (npm from package-lock.json, non-dev; Python from each `*.dist-info` METADATA; the compiled libraries in `*.libs` with a GCC-runtime note); ALLOWED = the family's list plus MIT-CMU; EXCEPTIONS = the IBM Plex fonts (OFL), CPython, NumPy, SciPy, matplotlib; CI's check job and the release job (on the real Windows runtime) run it; `docs/THIRD-PARTY.md` written by it; NOTICE lists what the runtime carries | ✅ |
| 0.9.11 | Loose ends: **Live tuning sent nothing while running** (the panel read `out().running`, never refreshed by a run; now `running()`), found by the real-app check and covered by UI check 13k; `Rt::hint` and `NetRt.trial`, so a network failing on trial steps says why when the solver gives up (`no_solution`: the equation and by how much, or that a value feeding it is not a number); `units.rs` (unit strings to SI dimensions, each variable's formula checked against its unit, sums of unlike quantities) as warnings in Check and Model Check; clearer live-change refusal ("would change the rate of 'X' (a → b)") | ✅ |
| 0.9.12 | The verification record `docs/verification/2026-12-29-diagnostics.md` (0.8.8–0.9.11: every check with its test and result, the bugs found while checking, what was not verified) | ✅ |
| 0.9.13 | Plant snapshot contract: `docs/exchange/dplant.md` (owned here), `fixtures/` (7 files from `make.py`: 3 good, 4 refused), `plant.rs` (strict serde with `deny_unknown_fields`, own canonical form with sorted keys because the shell's serde_json keeps key order, hash, ids, ranges, units through `units::dim`, `Loop::unknown`), CLI `plant FILE`; `HANDOFF-SCHEMA.md` for Schema's chat | ✅ |
| 0.9.14 | Draft models from snapshots: `plant::draft` (SP step, Error, Action gain `Act`, PID named by the controller's tag, valve lag, process (TF, or for level In − out → Kproc → integrator with the valve on the inlet or outlet side), transmitter lag, Trend); `plant::Link` kept as `Model.plant` (project, revision, hash, loop uid, assumed values); `still_assumed` → "Not from the plant" warnings; an empty variable with a note says "has no value yet: note"; API `new` with `plant` + `loop`; shell `plant_open(path, key)`; Model › Plant Loop with the preview dialog (`.plantprev`) and a refusal dialog | ✅ |
| 0.9.15 | Changes between snapshots: `Link.seen` (the loop as drafted) and `Link.blocks` (role → block id); `plant::compare` (`Diff`: from/to revision, same, older, gone, changes in words) and `plant::update` (Act, the tank balance's signs and the other flow's name, blocks renamed to the new tags; tuned values kept; older, other-plant and removed loops refused); `Doc::replace` (a whole-model edit with undo); shell `plant_open(.., update)`; the preview's `.plantdiff` with Update Draft; fixture `level-prefixed-r4.dplant` | ✅ |
| 0.9.16 | Proposals: `proposal.rs` (`of` builds tuning Kp/Ti for the controller's uid, plus the action when the P&ID lacked it and Act is ±1; `basis` names the process values still assumed; `read` strict with the same canonical hash; `stale` against another snapshot; `utc_now`); API `propose`; CLI `propose MODEL --out`; Python `Model(plant=, loop=)` and `Model.propose(path)`; shell `plant_propose` (save dialog); ribbon group Model › Plant (Plant Loop, Propose to Schema); `docs/exchange/dproposal.md`, fixture `tuning.dproposal`; handover item 7 (Schema's review screen) | ✅ |
| 0.9.1–0.10.0 | Stage U, easy to find your way (`docs/PLAN-ease.md`, to be written) | ⬜ |
| 0.7.8 | The road to 1.0 (`docs/PLAN-roadmap.md`): a study of what block-diagram tools and their modules offer (named version in the chat only), the gaps, fifteen more stages; ROADMAP, COVERAGE, site.json and the planned-features register (35 entries) grown | ✅ |
| 0.10.1–0.11.0 | Stage K: core blocks complete (logic, conditional and iterated subsystems, matrices, n-D tables, signal editor, dashboard controls) | ⬜ |
| 0.11.1–0.12.0 | Stage L: logic (state machines, truth tables, flow charts) | ⬜ |
| 0.12.1–0.13.0 | Stage V: diagnostics and reference cases | ⬜ |
| 0.13.1–0.14.0 | Stage SP: signal processing module | ⬜ |
| 0.14.1–0.15.0 | Stage CE: control and estimation module | ⬜ |
| 0.15.1–0.16.0 | Stage D: exchange (FMI, SSP, MAT/HDF5, Modelica) | ⬜ |
| 0.16.1–0.17.0 | Stage P: power and energy module | ⬜ |
| 0.17.1–0.18.0 | Stage VE: vehicle module | ⬜ |
| 0.18.1–0.19.0 | Stage M: multibody, mobile robots, drones | ⬜ |
| 0.19.1–0.20.0 | Stage FT: fluids and thermal module | ⬜ |
| 0.20.1–0.21.0 | Stage E: studies (Monte Carlo, sensitivity, optimisation, fitting, reports) | ⬜ |
| 0.21.1–0.22.0 | Stage F: speed and scale (fast mode, model references, variants) | ⬜ |
| 0.22.1–0.23.0 | Stage X: open up (custom parts as equations, shared libraries, Linux and macOS) | ⬜ |
| 1.0 | Verification across the app, a public benchmark suite, a complete user guide, a signed installer (moved here by the user, 2026-12-11) | ⬜ |

## 4. Session log

### 2026-10-27: Session 1 (planning)
- The user pasted the brief and asked for a complete brainstorm and plan before deciding how to deploy and build 0.1, and pointed at `morluto/rea` for how hard apps are built.
- Read: the hub (CLAUDE, MEMORY, FAMILY, BRAND, the brain), Datum Plan, Datum Plot and rea. Web survey of solver crates, simulator engines, diagram editors, FMI tools and validation problems.
- Found: Plan's diagram is read-only; Plan undoes by snapshots; evalexpr is AGPL from v12; OpenModelica and the full ModelingToolkit are AGPL; Plot's worker has no ids, progress, cancel or binary arrays.
- Wrote: `docs/PLAN-0.1.md`, this MEMORY, `CLAUDE.md`, `docs/FAMILY.md`, `README.md`, `LICENSE`, the icon and an accent comparison image. No code.

### 2026-10-27: Session 2 (0.1.0 built)
- The user's answers: orange accent; Python from the start but small; the worked examples plus motor simulation and subsystems ("a little bigger build"); the family look; uPlot; "just start building, push bit by bit"; update the memory and the brain.
- Built the engine (expression parser, model and file, edits with undo, 45 blocks with a DC motor and a PMSM, compiler, five solvers with exact hits and zero-crossings, router, sweeps, seven examples), the shell (Plan's, with a run thread streaming to the scopes and Plot's Python engine with ids), the window (Plan's family window in orange; block editor; inspector; uPlot scopes; subsystems; analyses; print), CI and the release workflow with the Python runtime.
- Checked: 37 Rust tests (closed-form verification, solver conformance with Robertson, Van der Pol and the bouncing ball, hardening; 2 000 random models once), 7 Python tests, 22 UI checks, clippy, cargo deny, and the real app under Xvfb (every example, live scopes, subsystems, Bode, drag-and-drop building and wiring, dark theme).
- Bugs found and fixed: widths growing forever through a Mux in a loop and a Sum with `*` signs (random-model tests); a run that ended before its start call returned stayed "Running"; the ribbon jumped when the contextual tab appeared; scopes kept light colours in dark theme; the unit delay updated too early; Constant blocks were reset by flattening; three zip advisories (moved to zip 9).
- Not done: no release yet; not run on Windows; brain not regenerated in the hub (this session cannot push there: the user adds Datum Sim to `apps.json` in the hub chat after the first release).

### 2026-10-28: Session 3 (0.1.0 released)
- Brainstormed the next steps with the user (wire branches and probes, masks and user libraries, discrete control, motor drives, control design, live tuning). The user asked to release 0.1.0 first.
- Released 0.1.0: `release.yml` started from the Actions tab (pushing the tag from the session was refused). The embedded Python's tests passed on Windows; installer 85.6 MB.
- Next: the user tests on a Windows PC; then 0.1.1 from that feedback and `docs/PLAN-0.2.md`.

### 2026-10-28: Session 4 (plan for 0.1.x)
- Gave the user the zip 9 and deny.toml fix for Datum Plot (tested on a copy of Plot 0.2.12: all checks pass; BSL-1.0 added to the allow-list for Plot's clipboard crates).
- Wrote `docs/PLAN-0.1.x.md`: brainstorm and small releases 0.1.1 (first-use fixes) → 0.1.2 (wires) → 0.1.3 (scopes) → 0.1.4 (blocks) → 0.1.5 (motors and drives) → 0.1.6 (live tuning, command line) → 0.2.0 (masks, user libraries, buses). Waiting for the user's answers.

### 2026-10-28: Session 4 (0.1.1)
- The user tested 0.1.0 on Windows: it works; drag-and-drop from the library did not. Answers: order as I choose; all motor types (LV, MV, HV, synchronous, asynchronous, AC, DC); live tuning later; copied libraries; discrete blocks needed.
- Fixed the drag (mouse-event drag with a ghost; `dragDropEnabled` off), added live parameter checks, re-fit when the dock opens, and branch dots. 27 UI checks (5 new), checked in the real app under Xvfb. `tests_ui/realapp.sh` now waits 12 s (a fresh WebView profile is slow to start).
- Planned the motor library (PLAN-0.1.x §6) and reordered the 0.1.x steps.

### 2026-10-28: Session 5 (0.1.2, the motor library)
- The user: "start the motor library 0.1.2".
- Built `motors.rs` (14 motor kinds, 8 drive pieces, presets for LV/MV/HV ratings), a Drives group, the Inspector's Typical ratings, motor glyphs and port names, seven motor examples with tile pictures.
- Checked: 49 Rust tests (12 new: induction torque against the equivalent circuit for cage, double cage and wound rotor at three slips; DC, synchronous, PMSM3, BLDC, stepper, inverter, encoder, presets), 30 UI checks (3 new), clippy, cargo deny, Python tests; the real app under Xvfb (DOL start, FOC, Inspector ratings). Record: `docs/verification/2026-10-28.md`.
- Bugs found by the checks and fixed: the preset formatter cut zeros off whole numbers (Nr 50 → 5); a zero-crossing landing exactly on zero was lost by the solver.
- Released 0.1.2 (see the release flow); `site.json` about, steps, highlights and roadmap updated.

### 2026-10-29: Session 5 (0.1.3)
- The user: the Windows publisher becomes "Datum" for the whole family. Only `src-tauri/tauri.conf.json` wrote it (the installer takes it from there; the About page and `docs/FAMILY.md`, a link to the hub, do not). Copyright unchanged. Released 0.1.3; the planned 0.1.3–0.1.5 moved to 0.1.4–0.1.6 (site.json, this roadmap).

### 2026-10-29: Session 6 (plan for a bigger build)
- The user: "can we plan a little bigger build?" Wrote `docs/PLAN-0.2.md`: one release 0.2.0 that merges discrete control, wires and scopes (the planned 0.1.4–0.1.6) with masks and copied My blocks; the engine changes behind it (sample times, scoped mask parameters, signal logging, file version 2); order, size and risks. Six questions are waiting for the user's answers. Nothing built.

### 2026-10-29: Session 6 (0.1.4)
- The user answered PLAN-0.2: all four parts, releases and order as I choose, motor extras yes.
- Built part A: `discrete.rs`, rate transition, integrator reset, Goto/From, Terminator, new sources, rates and sample-time colours; SRM, DC link, inverter DC current, sensor; three examples (digital PMSM drive with DC link, digital vs continuous PID, SRM).
- Checked: 63 Rust tests (14 new, with power balance for the AC, DC and BLDC machines), 33 UI checks, clippy, the real app (digital PMSM drive, sample-time colours). Record `docs/verification/2026-10-29.md`. Bug found: a zero-crossing resting at zero made endless tiny steps (fixed).
- Released 0.1.4.

### 2026-10-29: Session 6 (0.1.5)
- Built part C: `measure.rs`, Log all signals with probe channels, the shell's run history, value_at and step_marks; the new scopes (cursors, marks, compare, stacked, y range, 3× PNG, SVG) and the wire probe; help card updated.
- Checked: 66 Rust tests (3 new), 46 UI checks (13 new), clippy; the real app (DC motor: cursors, marks, compare menu, stacked layout, probe tooltip).
- Bugs found in the real app and fixed: uPlot crashed when a plot was redrawn in the tick it was made (redraws now wait a frame); the high-resolution PNG copied a canvas before uPlot drew it; probe channels opened an empty scope; the marks' text was right-aligned by uPlot's canvas state; the scope header wrapped at dock width (Axes, Picture and CSV moved into More).
- Released 0.1.5.

### 2026-10-29: Session 6 (0.1.6)
- Built part B: wire names (engine and window), segment moving, branching from a wire, removing bends, notes, Find, Distribute, block colours, wire context menu.
- Checked: 67 Rust tests, 53 UI checks (7 new), clippy; the real app (notes; naming a signal; the name in the Inspector). Fixed on the way: notes no longer push wires aside; wire double-clicks are detected by two presses.
- Released 0.1.6. Next: 0.2.0 masks and My blocks.

### 2026-10-29: Session 6 (0.2.0)
- Built part D: masks (engine scopes, SetMask with checks, Inspector, mask editor with ratings, look under the mask, ? card, Model › Mask) and My blocks (save, list in the Library, drag or double-click to add a copy, remove, folder in Options); file format 2; the masked motor example.
- Checked: 69 Rust tests (3 new: mask scopes and errors, nested masks, file format; My blocks copies; the example), 60 UI checks (7 new), clippy; the real app (the masked example: two copies with their own values, Inspector, mask editor).
- The bigger build (PLAN-0.2) is complete: 0.1.4, 0.1.5, 0.1.6 and 0.2.0 released. Next on the roadmap: 0.3 control design.

### 2026-10-30: Session 7 (plan for 0.3)
- The user: "plan 0.3 control design". Wrote `docs/PLAN-0.3.md`: analysis points and linearising whole models (central differences on the compiled model; z for single-rate discrete loops); trim (Levenberg–Marquardt); loop Bode and margins, Nyquist, root locus, sensitivity; a PID tuner (bandwidth and phase margin sliders, Ziegler–Nichols, SIMC) with the maths in Rust; live tuning of variables marked tunable, with real-time pacing; buses and algebraic loops as an option. Proposed releases 0.2.1–0.2.5 then 0.3.0. Six questions wait for the user. Nothing built.

### 2026-11-02: Session 7 (comparisons)
- Quick comparison in chat with the open-source block-diagram and modelling tools.
- Cleanup: style comments no longer name commercial products; trademark line in README and NOTICE.
- Wrote `docs/COMPARISON.md` (now `docs/COVERAGE.md`, without product names since 2026-12-10) in the family pattern: how the tools think; feature tables (✓ ◐ — with our release); coverage by area (control design ≈ 25 % today, ≈ 75 % after 0.3); suggestions: keep 0.3 next, add an automation release (command line + Python API), drive extras (FFT/THD, SVPWM, dead time and losses), keep code generation out of scope. Internal document: product names never go into public words.

### 2026-11-02: Session 7 (0.2.1 automation)
- The user: "automation first". Built `api.rs` (session), `crates/cli` (datum-sim-cli), `py/datum_sim/api.py` and `py/pyproject.toml`, Help › Automation; CI runs the Python tests after cargo test; the release builds the CLI, tests the Python API on the bundled Python and installs the CLI next to the app.
- Checked: 2 session tests, 4 command-line tests on the real binary (CSV against the closed form, JSON, sweep files, exit codes, serve), 3 Python API tests (closed form, parameters, sweep, save, errors), 61 UI checks (1 new), the real app (Help › Automation).
- Released 0.2.1.

### 2026-11-07: Session 9 (comparison and roadmap)
- The user asked where the app stands, whether an open-source tool stands a chance against the industry standard, and for a plan in small steps without jumping versions (no rush to 1.0).
- Brought `docs/COMPARISON.md (now COVERAGE.md)` up to 0.2.1: automation rows, an open-source field table (§4), coverage by stage (§5) and an honest answer (§6): not a replacement for the industry standard (code generation, certification, hardware in the loop, ecosystem); yes as the first free tool to learn, sketch and check dynamic systems and drives, beside the paid tools.
- Wrote `docs/ROADMAP.md`: stages A control design (0.2.2–0.3.0, PLAN-0.3 renumbered, drive tuning added as 0.2.6), B drives (0.3.x: FFT/THD, SVPWM, losses, thermal, saturation, nameplate), C physical (0.4.x), D exchange (0.5.x), E studies and logic (0.6.x), F reach and speed (0.7.x). Rules: small patches, fixes take the next number, a minor number closes a stage. Five questions for the user (§6). Nothing built; waiting.
- Pulled the user's README commit (Datum family section).

### 2026-11-10: Session 9 (overnight build, stage A: 0.2.2 → 0.3.0)
- The user agreed to the roadmap ("go ahead, A and B only"), asked for the Datum Mesh "UI first" pattern (every planned feature visible with its version), a robot arm module, examples and small releases without jumps (0.2.2 … 0.2.10, 0.3.0).
- Built and released 0.2.2 to 0.2.10 one by one through `release.yml` (workflow_dispatch). New engine files: `lti.rs` (eig, Bode, margins, Nyquist count, root locus, responses by exact discretisation, PID design, drive tuning) and `linearise.rs` (analysis points made real as hidden blocks, central differences, trim, PID plant). `src-tauri/src/control.rs`, `ui/src/control.tsx`, `features.ts`, `planned.tsx`.
- Bugs found and fixed on the way: trim cut the loop at a loop opening (points only measure while trimming); the DC motor example's PID started at its limit, so its loop gain was zero (the reference now steps at 0.2 s, and Loop analysis says when the gain is zero); a pole of the rotor angle made a stable loop read "unstable" (stable = no right-half-plane poles, marginal shown apart); one 0.2.5 commit was pushed with a failing test (fixed before its release was built; the check script now stops at the first failure); the session disk filled with incremental builds (CARGO_INCREMENTAL=0).
- Record: `docs/verification/2026-11-10.md`.

### 2026-11-10: Session 9 continued (stage B: 0.3.1 → 0.4.0)
- Built and released 0.3.1 to 0.3.7 and 0.4.0. Losses and thermal shipped together as 0.3.3, so saturation, nameplate, the robot arm and the drive examples are 0.3.4 to 0.3.7 (ROADMAP, site.json and the planned-feature register say so).
- New engine files: `nameplate.rs` and `robot.rs`. Spectrum is in `measure.rs`; losses, thermal, SVPWM, dead time and saturation are in `motors.rs`.
- Findings:
  - The nameplate's air-gap power equation follows from the real part of the impedance, so a third equation was needed: the locked-rotor current ratio I_A/I_N, default 7.
  - The arm–controller loop could not settle its widths; the arm now also accepts a scalar torque.
  - XY graphs and the Arm view in the dock raised a ResizeObserver error. Found in the real app; there is now a UI check that fails without the fix.
  - One 0.3.3 commit was pushed with a stale UI check, because a pipe hid the exit code. It was fixed before release. `scratchpad/release.sh` now refuses to commit unless every check passed.
- Record: `docs/verification/2026-11-10-drives.md`.
- Next: the user tests stages A and B on Windows; then stage C (physical components, 0.4.1 → 0.5.0) gets its own plan with questions.

### 2026-11-11: Session 9 continued (robotics plan)
- The user asked how a reference manipulator workflow (task scheduler, computed torque, 3D multibody verification with contact) compares with ours. The page could not be fetched (network); answered from search results and knowledge, and said so.
- Recommendation agreed: robot dynamics in Rust (general rigid-body algorithms), URDF import, a 3D view with three.js, and Python for scripting only, not inside the loop. The user chose robotics **before** stage C and wants **both** a 6-joint and a 7-joint arm.
- Wrote `docs/PLAN-robotics.md` (0.4.1 → 0.5.0, four questions). Renumbered: C 0.5.x, D 0.6.x, E 0.7.x, F 0.8.x, in ROADMAP, site.json and the planned features in the window.

### 2026-11-11: Session 9 continued (stage R: 0.4.1 → 0.5.0)
- The user said "go ahead" to `docs/PLAN-robotics.md` with the defaults: a few MB for meshes (in the end 0.4 MB of collision meshes), simple contact, a small task scheduler, and a release per step.
- Built and released 0.4.1 to 0.4.8 and 0.5.0.
  - New engine files: `multibody.rs`, `urdf.rs`; `robot.rs` grew the N-joint blocks.
  - The window: `robot3d.tsx` (three.js 0.170.0, MIT, loaded only when a 3D view opens).
  - The robots come from example-robot-data (BSD-2-Clause); the 6-joint arm's description is BSD and the 7-joint arm's Apache-2.0. Recorded in NOTICE.
- Blocks that need an arm take it from the Robot arm block named in their "arm" parameter. The compiler merges that block's parameters into theirs (`robot::USES_ARM`). `robot::width_hint` lets loops of robot blocks settle their widths.
- Bugs found and fixed:
  - the 3D canvas was removed by Solid's re-render;
  - the app's security policy blocked the mesh files (found in the real app; a UI check reads the policy now);
  - a width deadlock between arm, controller and payload;
  - the payload's resting height in the first pick-and-place draft.
- The session disk filled once with build output (25 GB); `cargo clean` freed it.
- Record: `docs/verification/2026-11-11-robotics.md`.

### 2026-11-11: Session 9 continued (plan for stage C)
- The user: "plan stage C physical components". Wrote `docs/PLAN-0.6.md`.
- Recommendation:
  - Network equations per connected group (across and through variables, the circuit-simulator method in every domain).
  - Each network becomes one block in the signal engine: energy-storage states, other unknowns by Newton at each evaluation. So the solvers, linearisation, trim and live tuning work unchanged.
  - Ideal switches with exact switching instants.
  - Rigid inertias merged; other higher-index networks reported with a fix.
  - No AGPL or GPL Modelica tools.
- Releases 0.5.1 (engine, editor, rotational) to 0.5.7 (examples), then 0.6.0. Six questions are open.

### 2026-11-11: Session 9 continued (stage C, 0.5.1)
- The user: "go ahead, your defaults" (PLAN-0.6 §8: the order as written; incompressible oil with a bulk modulus; ideal switches and diodes with exact switching, smooth diode optional; DC motor and PMSM first, robot joints with rotational ports; coloured squares and lines without arrows; one release per step).
- 0.5.1 built:
  - `crates/core/src/physical.rs`: the network engine and the rotational parts.
    - Prims: capacitive, inductive, resistive, sources, transducers, measurements.
    - Rigid links merged by weighted union-find.
    - Capacitive groups are states; the rest is solved by Newton.
    - Feedthrough is found by probing the inputs: a speed sensor on an inertia makes no algebraic loop.
  - `compile.rs` `lift_physical`: each network becomes one `PhysNet` flat; its parts become `PhysTap`s passing its outputs.
  - Physical wires: `Wire.phys`, `Op::Connect{phys}`. Files are saved as format 3 only when they contain one.
  - The canvas: `.pport` squares by domain and `.pline` connections; drag to connect.
  - Example `gearbox`; help topic `physical`.
- Checks:
  - `verify::rotational_parts` (two-inertia spring closed form, momentum, gear with efficiency, friction break-away);
  - `physical_errors`;
  - UI 13b9 (ports, no arrows, drag sends `phys:true`);
  - the real app ran the gearbox example (motor 50 rad/s, load 10 rad/s).
- Limit: physical connections stay inside one diagram (no physical port across a subsystem edge yet).

### 2026-11-15: Session 9 continued (position and roadmap)
- The user asked:
  - where we stand against the commercial and the free tools;
  - what the motto is;
  - whether we have a coding panel (no: Python only from outside);
  - about `.m` files and Scilab.
- Researched the field (Xcos GPL, OpenModelica AGPL/OSMC-PL, PathSim/PathView MIT, bdsim MIT, Hopsan Apache, ModelingToolkit core MIT with AGPL parts since v11) and answered in chat with tables.
- Checked Datum Plot's Python bundling (the same `runtime.zip` method; Plot also carries matplotlib, statsmodels, openpyxl and lmfit). Sim 0.5.1's installer is 86 MB.
- The user agreed:
  - the motto (ROADMAP §2.6);
  - stage S, scripting the Datum way;
  - `.m` parameter import as its last, optional item;
  - the order C → S → U (ease of use, added because "navigating between the tools … is very difficult");
  - Linux and macOS later.
- Rewrote `docs/ROADMAP.md`; wrote `docs/PLAN-script.md`; renumbered the planned features (D 0.8.x, E 0.9.x, F 0.10.x; the Python block moved into S as 0.6.4).

### 2026-11-15: Session 9 continued (stage C finished, 0.5.2 → 0.6.0)
- The user chose "option A": finish stage C overnight.
- Released, one per step:
  - 0.5.2 translational;
  - 0.5.3 electrical;
  - 0.5.4 thermal and heat ports;
  - 0.5.5 motors on ports (`DCMachine`, `PMSMdq`, `JointFlange`);
  - 0.5.6 hydraulics;
  - 0.5.7 five examples;
  - 0.6.0 the milestone.
- The engine needed only small additions for the new domains: `Law::SoftDiode`, `Prim::OpAmp`, `Prim::Dq`, `Res.heat`, `settle()` for diodes, and per-unknown Newton convergence.
- Bugs found and fixed (all with tests that fail on the old code):
  - Pulse and Square lost pulses at fast edges;
  - diodes were stepped in a stale mode;
  - a signal Connect deleted a physical wire with the same port number (and the window showed the input as connected);
  - Newton stopped early across scales;
  - a spurious algebraic-loop warning, now avoided by probing feedthrough.
- Checks:
  - every engine test (112);
  - 4 CLI tests and 10 Python tests;
  - 100 UI checks;
  - clippy and `cargo deny`;
  - the real app ran gearbox, hbridge and press.
- Record: `docs/verification/2026-11-15-physical.md`.
- Release runs: 0.5.2–0.5.5 succeeded on GitHub; 0.5.6 and 0.6.0 dispatched. 0.5.7 got no installer of its own (0.6.0 was pushed before its run started; its changes are in 0.6.0).

### 2026-11-15: Session 9 continued (0.6.1, easier to find your way)
- The user: "the app is very difficult to use … navigating between the tools … grouped properly". Asked for one small update first, with a proposal before building.
- Walked every tab in the real app and found:
  - two Bodes on two tabs;
  - Scopes, Results and Variables in two places;
  - engine buttons among the tools;
  - a flat Modules tab;
  - an 18-group library;
  - 32 unsorted examples;
  - loud planned groups.
- The user's idea: keep Analyze for analysis, and Results for plots and reports. My recommendation, used: merge Control into Analyze.
- Built:
  - the new ribbon;
  - Modules by area;
  - the library in families, with the fold remembered in localStorage;
  - example topics (`examples::topic`) in the menu (submenus) and on the File page (chips, headings);
  - `ui/src/where.ts` (tasks, `goTo` with a flash) for Help › Where Is…? and Tell Me.
- Checks: 13 new UI checks (one home per tool, Where Is, Tell Me, Modules → library group, grouped examples, families and folding), all passing. The real app showed every tab, the File page and Modules.
- Scripting moved to 0.6.2–0.6.6.

### 2026-12-03: Session 9 continued (0.6.2, the Python console)
- The user: "go ahead with scripting 0.6.2".
- A new cloud container: the code was intact at 0.6.1, but the scratch scripts and system packages were not.
  - Reinstalled: npm ci, `py/requirements.txt`, libwebkit2gtk-4.1-dev and libgtk-3-dev, xdotool, ImageMagick.
  - Recreated `check.sh`, `release.sh` and `bump.py` in the scratchpad.
  - cargo-deny is not installed here; CI runs it.
- Built:
  - `api::changes` and `api::app_request` (core, tested);
  - `py/console.py` (namespace with model, np, python-control commands, step/impulse/bode/plot drawn in the console, REPL-style last-expression results, tracebacks trimmed to the user's code);
  - `console.rs` (process with pipes and child kept apart, so Stop can kill during a run);
  - the `console_run` and `console_stop` commands;
  - the panel under the diagram (Model › Scripting › Python Console), with Where Is…? and help.
- Bug found in the real app and fixed: opening the console left focus on the ribbon button, so Enter closed it again. A UI check now fails without the fix.
- Checks:
  - Rust `app_requests_work_on_the_open_model`;
  - `py/tests/test_console.py` (3 tests, driving console.py as the app does, with model requests answered by the real `datum-sim-cli serve`);
  - 10 new UI checks;
  - the real app: set zeta from the console (the Variables panel followed), ran and plotted, step of a second-order system (peak 1.163, exact for ζ = 0.5), an error shown.


### 2026-12-03: Session 9 continued (CI advisories, 0.6.3 scripts)
- The user: "check the CI failed and there is no update".
  - The 0.6.2 release had been published at 12:04 UTC; the update was simply not there yet when they looked.
  - CI's `deny` failed on two advisories published after 0.6.1 in Tauri's dependencies: url 2.5.8 (RUSTSEC-2026-0592) and cookie 0.18.2. Updated to url 2.5.9 and cookie 0.18.3; CI green (deaa342). They ship in 0.6.3.
  - cargo-deny is now installed in this container.
- The user: "go ahead with 0.6.3 scripts". Built:
  - `Model.scripts` and `Script{name, code, setup}` (saved only when there are scripts), `Op::SetScripts` (unique names, at most one setup);
  - the session check warns that setup runs in the app only;
  - console.py `_setup` (fresh namespace with the tools and the variables' values; numeric changes to model variables become overrides; a type error for non-numbers; the traceback names `<setup script>`);
  - `console_call` shared by `console_run` and the new `run_setup`; `run` takes `over`;
  - the console panel's tabs, and a Scripts tab (list, rename by double-click, + New script, + Setup script, ▶ Run in the console, the Setup tick, Delete, edits saved after a second's pause and on blur, Tab inserts 4 spaces);
  - `C.run` calls `run_setup` first, notes the values in the console, and stops with the error in the console and Issues.
- Checks:
  - Rust `scripts_are_kept_with_the_model`;
  - Python `test_setup_script` (an LQR gain K = [1, √3] comes back as Kp and Kd);
  - 7 new UI checks;
  - the real app: a setup script set ζ = 0.05 for the run (lightly damped on the scope) while the model kept 0.2.

### 2026-12-04: Session 9 continued (0.6.4, build from code)
- The user: "go ahead with 0.6.4 build from code". The same container: tools and scratch scripts were still there.
- Built:
  - `api.rs` `add`, `connect`, `link`, `delete`, `rename`, `kinds`, with `port_ref`, `port_index`, `free_slot` and `diagram_at`; `num_or_text` takes lists;
  - in Python, `ds.new()` and `Model.add/connect/link/delete/rename/kinds`, documented in `py/README-python.md`;
  - the console help;
  - Where Is…? "Build a model from code";
  - the "scripting" example (msd plus three scripts).
- Tell Me now matches every typed word in any order (it needed the exact phrase); found by the new UI check.
- Checks:
  - Rust `build_a_model_from_requests` (a loop built from nothing runs to 1 − e^(−t) within 1e-6; no overlaps; one undo per add; labels and physical links; eight mistakes with plain errors; inside a subsystem);
  - Python `test_build_save_and_open` (an msd built, saved, opened and run: x → F/k);
  - `test_the_examples_scripts` (the example's three scripts run for real through the console and the engine);
  - 2 new UI checks;
  - the real app ran the example's "Build from code" (blocks appeared, wired), then Run with the setup's zeta.

### 2026-12-04: Session 9 continued (0.6.5, the Python block)
- The user: "go ahead with 0.6.5 python block".
- Built:
  - `pyblock.rs` and `py/pyblock.py`;
  - `Rt::fault`, checked in `Runner::major` and after `solve::drive` in `run`, so a block's own message wins over the solver's;
  - the PyBlock definition (code, width, ts; `Pk::Code`);
  - the label `f(t, u)` / `f(t, u) · ts s`;
  - the app and CLI set the Python; `run` and `run_sweep` unpack the runtime first if needed;
  - the Inspector code box (Tab indents; saves 0.8 s after typing and on blur).
- Bugs found by the new UI check and fixed:
  - Clicking the diagram does not blur an Inspector field (the canvas prevents the default), so a code box that saved only on change lost the edit.
  - A delayed save after deselection read the gone block (`reading 'params'`). The save now captures its block and key when typed, and blur saves only while the block is still there.
- Checks:
  - Rust `python_block` (continuous 2·u + t exact to 1e-9; sampled counter 11 calls in 1 s; exception, wrong width and a missing f stop with messages; skipped without numpy, as on CI's Windows and macOS jobs);
  - Python `test_python_block` (through the CLI);
  - 3 new UI checks;
  - the real app ran a Python limiter and a 10 Hz Python counter.
- The first 0.6.5 release build failed (no tag or release was made).
  - Cause: the release workflow's Python tests ran on the embedded runtime, and the CLI started Python blocks with the `python` on the PATH, which had no numpy ("Python stopped").
  - Fixed: the Python API passes `DATUM_PYTHON=sys.executable` to the CLI, and pyblock.py reports a missing numpy.
  - `py/tests/test_pyblock.py` reproduces the failure with a fake `python` on the PATH (it fails without the fix).
  - The second build failed in the new no-numpy test: the embedded runtime ignores PYTHONPATH (its `._pth` file), so hiding numpy that way did nothing. The test now blocks numpy inside Python (`sys.modules['numpy'] = None`), and the Python tests also pass under `python -I` (isolated, as the embedded runtime is).
  - 0.6.5 was then built again from the fixed commit.
### 2026-12-10: Session 9 continued (a professional look: mock-ups, 0.6.6)
- The user, before the rest of scripting: make the UI more professional, like Datum Mesh, Pipe and Flow; every icon coloured; a big improvement of the home page like Datum Plot (two screenshots).
- Brainstorm answers: keep Sim's orange; a plain left rail (not numbered steps); yes to a model browser; start with A (window frame and icons) and B (home page); mock-ups first.
- Mock-ups (window, home, icon sheet) were made from real data (every example run by the engine; the real DC motor diagram) and approved. Answers: layout good; all the New tiles (five new starter models); the Inspector only on selection. Recorded in `docs/PLAN-look.md`.
- Built 0.6.6 (step 1, the frame) against the window mock-up:
  - 96 coloured icons from `tools/icons.py` (it writes the sprite into `ui/index.html`);
  - the rail: Diagram, Library, Variables, Scripts · Scopes, Results, Issues · Python, and Options at the foot;
  - the browser (`frame.tsx`): Model tab (the model's name opens its run settings; blocks, subsystems, variables, scopes, analysis points, operating points, scripts, runs, with counts; filter; click selects, double-click enters a subsystem), Library tab (the old panel), Results tab (signals with final values);
  - the bar above the diagram: crumbs (Top level › …, ↑ Up), MODEL/RUN/SOLVER chips (click: messages, results, run settings), grid, snap, sample-time colours, find, zoom, fit (the canvas's own zoom box and crumbs went);
  - one panel under the diagram with tabs Scopes, Console, Scripts, Messages, Results (`store.bottom`); the first scope opens it on Scopes; the console tools sit on its tab bar;
  - the Inspector only while something is selected (× or Esc closes it);
  - the title bar shows the model's facts (blocks, subsystems, solver, time span).
- Checks: 9 new UI checks (frame); the whole UI suite passes; the real app opened the DC motor, selected PID from the browser, ran, and printed from the console tab.
- The `.m` import moved to 0.6.8.
- serde_json updated to 1.0.157 (RUSTSEC-2026-0649, -0650, -0659); the first 0.6.6 release build was cancelled so the release carries it. 0.6.6 published.
- Built 0.6.7 (step 2, the home page) against the home mock-up:
  - New: eight drawn tiles; five starter models built in the engine (control loop with Kp/Ki/Kd variables, DC motor drive with a limited PI, RC circuit, mass–spring–damper of physical parts, the two-link arm), each with a known answer in `starters_run` (loop error 0; drive at 100 rad/s; RC v = 10·(1 − e⁻⁵) and i = (10 − v)/R; mass at F/k = 0.1 m);
  - From a script opens a blank model with the console tab;
  - Recent rows with a picture of the last run (saved per path in the window's storage after each run of a saved model);
  - Examples: "N ready-made models", topic chips with counts, a search box, sub-headings within topics, and tiles showing each example's real result (thumbs.json, 120 points of the first two logged signals);
  - the sidebar icons white on the orange, and the dark theme's sidebar orange (it was a leftover blue).
- Not built: the engine-status line on the version card (it would start Python just to show it).
- Checks: Rust `starters_run` and `every_example_has_a_thumbnail`; the UI suite; the real app opened the control loop, circuit and mechanism starters from the New tiles and ran them.

### 2026-12-10: Session 9 continued (0.6.8, the File sidebar's icons)
- The user, with screenshots of Sim's and Plot's File sidebars: "these icons are messed up and not as per datum family apps; refer the second from datum plot".
- Cause: 0.6.7 forced the coloured icons to white with a CSS filter, so filled shapes (save, new, open, print) became solid blobs.
- Fix: the sidebar uses the family's plain line icons copied from Datum Plot (`SIDEBAR` in `tools/icons.py` → `i-bs-*`), in the sidebar's text colour; no filter. A UI check asserts every sidebar icon is an `i-bs-` symbol without palette colours and no filter is applied.
- The `.m` import moved to 0.6.9.

### 2026-12-10: Session 9 continued (0.6.9, importing parameter files)
- The user: "go ahead with 0.6.9 .m import".
- Engine: `mfile.rs` reads a parameter file without running it. Each `name = value` statement is translated (`.*` `./` `.^` `**`, `s.f` → `s_f`) and evaluated with `expr::eval` against the model's variables and the names read so far; the last assignment wins. Anything else (control flow, function calls, strings, transposes, cells, handles, errors) is skipped with its line number and reason.
- Decision: a value is kept as its text (`sqrt(k/m)` stays an expression), so the variable follows later edits like any other; it is evaluated only to check it.
- Decision: the import is one edit (`Op::SetVars`), so Undo restores the model's variables in one step; a name already in the model takes the new value, unit and note.
- Window: Model › Variables › Import Parameters and a button on the Variables page; the report dialog lists the counts, the names read and each skipped line. Tell Me entry, help card `mimport`; the planned `mimport` entry left `features.ts`.
- Checks: `mfile` unit tests, `api::import_a_parameter_file` (msd: k = 40 settles at 0.25; undo), Python `test_import_params`, a UI check of the report, and the real app (msd: picker, report with four skipped lines, run, undo).

### 2026-12-10: Session 9 continued (the technical study, 0.6.10)
- The user asked for a brainstorm of where we stand against what a full simulator offers, then shared their own technical study of 0.6.9 (kept out of the repository by their choice).
- Checked the study's findings against the code. All four importer cases reproduced: `C=A.*B` became the matrix product with no error; `x=37` inside `if false … end` was imported; `a=2; b=a; a=3;` stored `b = a`, which then failed the check; a unit-only change counted as no change. The setup script runs only for Run in the window (not sweeps, analyses, the CLI or Python), and the README still said 84 blocks.
- The user's answers: fix the import at once (0.6.10); the CLI uses the installed app's Python for setup scripts or stops clearly; drive studies before stage U; no measured data yet; **no commercial product named anywhere in the repository, internal files included**.
- Decisions: correctness before breadth; the roadmap gains Drive studies (0.7.x) and stage V (diagnostics and reference cases, after U); D, E and F move down; FMU import comes before export. `docs/COMPARISON.md` became `docs/COVERAGE.md` with no product names; two MEMORY lines lost theirs. Open standards and open-source tools named for their licences stay.
- 0.6.10 built: values kept (the formula is shown in the preview), `.*` element-wise in the engine, whole control-flow blocks skipped, metadata changes counted, preview before Import (window, session request, `Model.import_params(path, preview=True)`).
- Checks: `mfile` tests (the study's four cases as `study_cases`), `api::import_a_parameter_file` with a preview, the Python test, UI checks of the preview and the apply call, and the real app (msd: preview of k, wn, A, B, C, m and three skipped lines; Import; C = [5 12; 21 32]).

### 2026-12-10: Session 9 continued (0.6.11, setup parity)
- The user: "go ahead with 0.6.11 setup parity".
- Before: the window ran the setup script in the console's Python before Run only. Sweeps, analyses, the check, the command line and Python used the model's own values, so one model gave different inputs by entry point (the study's P0).
- Decision: the setup script runs inside `compile::compile`, the one door every entry point goes through. `compile::prepare` gives the overrides: model values, then the setup script's, then the run's own (a sweep value, a slider, `--set`), which win. A sweep runs it per case with that case's value. Live tuning compares prepared values, so blocks that depend on a setup-derived value are swapped too.
- Decision: one runner, `py/setup_runner.py`, started once per engine by `setup.rs` (60 s limit; answers cached per script and inputs, so view refreshes and checks do not rerun it). The namespace has math, np and the control commands when installed. The console no longer runs setup scripts, so its plot helpers and `model` are not available there (setup scripts compute numbers).
- Decision (the user's answer 2): the CLI uses DATUM_PYTHON, else the installed app's Python; without either, a model with a setup script stops with a message saying what to do. The Python API passes its own Python. The Python block keeps the PATH python as a last fallback.
- Each run keeps its `Inputs` (engine version, each variable's value and source, what the setup script set and printed, the settings): in the run JSON, Python `Results.inputs`, the CLI summary line and a new "Inputs of this run" table on the Results page. The example thumbnails were regenerated, because the scripting example's result now includes its setup script.
- Checks: `api::setup_runs_on_every_path` (run, override wins, sweep per case, check clean, JSON inputs, error with traceback), `examples_run` with the setup script, Python `test_setup` (the runner itself; the reference case through the Python API and the CLI with a Python; the CLI without one stops with the message), the console's scripting example through the engine, UI checks (Run leaves setup to the engine, the console notes what it set and printed, an error stops the run, the Results page lists the inputs), and the real app (scripting example: Run, the console note, the inputs table). The real app caught one bug: the row class `setup` picked up the setup panel's style and broke the table; rows now use `src-*` classes, with a UI check.

### 2026-12-11: Session 9 continued (the flight plan)
- The user asked for "a very complicated airplane simulation example module to show the capability of our app". Proposed a flight stage and asked six questions.
- The user's answers: before drive studies; a light plane; invented data; reusable blocks; the 3D view last; extras as needed.
- Wrote `docs/PLAN-flight.md` (stage FL, 0.7.1 → 0.8.0, seven patches and a milestone; the invented Datum Trainer; blocks, examples and the known answers each is checked against).
- Renumbered: drive studies 0.8.1 → 0.9.0, U 0.9.1, V 0.10.1, D 0.11.x, E 0.12.x, F 0.13.x, in ROADMAP, site.json, features.ts (planned versions) and here. 0.6.12 and 0.7.0 still close stage S first.

### 2026-12-11: Session 9 continued (0.6.12, README and support matrix)
- The user: "go ahead with 0.6.12".
- `support.rs` reads the engine's source: each test's string literals name the block kinds and examples it builds. A block is **verified** when a test in `verify.rs` or `solve.rs` names it, **in a verified example** when such a test runs an example that uses it, **unit-tested** when another module's test names it (not the robustness tests, which check no numbers), else **shipped**. **Validated** (measured data, independent tools): none yet, stage V. Planned items come from `ui/src/features.ts` and the library's dimmed blocks. Notes are not counted.
- Decision: the generated files are checked by a test (`support::support_is_current`) instead of being written by CI, so a stale page fails `cargo test` locally. The test also checks that site.json quotes the same block and example counts.
- The README was out of date (84 blocks, no robotics, physical parts or Python). Its "What it does" was rewritten from what ships, without numbers; the numbers live in the generated facts block.
- Bug found by the matrix: two library blocks had the kind "Backlash". Since 0.5.1 the signal Backlash took the rotational one's ports and could not be wired. The rotational one is now `RotBacklash`; files saved before are upgraded on opening (by their physical wires or their own parameters). Tests: `signal_backlash` (known answer), `block_kinds_unique`, `old_rotational_backlash_opens`.
- The library's FMU block said 0.8; now 0.11.1, as in the roadmap.
- First release run failed on Windows: (1) `support_is_current` compared CRLF checkouts with LF text, now line ends are normalised (checked locally by converting the files to CRLF); (2) the Windows runner image no longer has `unzip`, so the Python runtime pack step now extracts with Python's zipfile.
- The matrix also showed that lookup tables and a Noise block already ship, which the flight plan had missed: its 0.7.1 is now vector maths, band-limited noise and a known-answer test for the 2-D table.

### 2026-12-11: Session 9 continued (0.7.0, the scripting milestone)
- The user: "go ahead with 0.7.0". 0.6.12 was published first (its first build failed on Windows: CRLF in the new test, and the runner image no longer has `unzip`; both fixed, see above).
- **Smoke test of the real bridge.** The UI tests mock every command, so they cannot catch a broken command, a missing resource or the bundled Python failing. `datum-sim --smoke report.json` starts the window as usual; `smoke.ts` then calls the real commands in order (version, examples, open the scripting example, check, run with its setup script, sweep, console with numpy, the analysis engine's versions), and `smoke_done` writes the report and quits with 0 (all passed), 1 (a step failed) or 2 (the 15-minute watchdog). Decision: the release workflow installs the built installer silently into a temporary folder, runs the smoke test on the installed app, uploads the report as an artifact and publishes only if it passed; then uninstalls.
- Ran it locally (debug build under Xvfb, system Python): 8 of 8 steps, exit 0; the first try exit 1 on the sweep step, which is the bug below.
- **Bug: the sweep dialog refused its own example** ("0.1 0.5 1"): `sweep::values` evaluated the text as one expression. Now a plain list is read as a vector; the command line's `--values` uses the same parser (so it also takes `linspace`). Test `sweep::value_lists`.
- Wrote `docs/verification/2026-12-11-scripting.md` (the console, setup scripts on every path, the Python block, building from code, the .m import, sweep values, the support matrix, the real bridge). Counts in this session: 135 Rust tests, 24 Python tests, 148 UI checks, clippy and cargo deny clean.
- **The installed Windows app passed the smoke test** in the 0.7.0 release job (windows-latest, silent install to a temporary folder): 8 of 8 steps, the bundled Python 3.13.17 unpacked on first use (the check step took 10 s), the setup script gave ζ = 0.42164, numpy, scipy and control loaded; then the release was published. Not verified: macOS and Linux installers.

### 2026-12-11: Session 9 continued (0.7.1, vector maths and band-limited noise)
- The user: "go ahead with 0.7.1", the first step of stage FL (`docs/PLAN-flight.md`).
- New blocks, general purpose, for the 6-DOF body and turbulence to come:
  - **Cross product** (`Cross`, Math): two 3-vectors.
  - **Matrix product** (`MatMul`, Math): a signal holds a matrix row by row. Parameters are the rows of A and the columns of B; A's columns follow from its width. Wrong widths are refused with the sizes expected.
  - **Band-limited white noise** (`BandNoise`, Sources): each element is the existing Noise generator with σ = √(PSD/ts). Each element gets its own seed (seed + 7919·k).
- Decision: matrices travel as flat signals, row by row, as the Gain block's matrix form already assumes. There is no new matrix signal type.
- Tests (`verify.rs`):
  - `cross_product` (x × y = z, (1,2,3) × (4,5,6) = (−3, 6, −3), wrong widths refused);
  - `matrix_product` (2×3 · 3×2 by hand, a 90° rotation turns x into y, wrong sizes refused);
  - `band_limited_noise` (variance within 4 % and mean within 0.03 σ over 20 000 samples, lag-1 and cross-element correlation below 0.03, same seed same signal);
  - `lookup_2d` (exact at breakpoints, bilinear between, ends held; it had no known-answer test).
- UI check: the library has the three blocks and both backlash blocks.
- Real app: a model built through the Python API (a moment = arm × force, rotated 90° about z, and a gust) draws with the new labels and runs: (−9.81, 0, 0), as by hand.

### 2026-12-11: Session 9 continued (0.7.2, the rigid body, atmosphere and gravity)
- The user: "go ahead with 0.7.2 and you can complete till 0.7.7 once each one by one is completed and released".
- New engine file `flight.rs`, a new library group **Flight** (its own family in the library, a Flight group on the Modules tab, help topic `flight`, a Where Is entry):
  - **Rigid body, six degrees of freedom** (`RigidBody6DOF`): inputs F, M in body axes; outputs x_e (NED), v_e, Euler angles, v_b, ω, h. 13 states: position, body velocity, quaternion, body rates. The quaternion derivative carries a pull back to unit length (k·(1−|q|²)·q), so no renormalising jump is needed. No direct feedthrough, so force loops through it are fine.
  - **Standard atmosphere** (`Atmosphere`): T, p, ρ, a at a geometric height (turned into geopotential height), layers to 32 km, with a temperature offset (same pressure).
  - **Gravity** (`Gravity`): the weight in body axes from the Euler angles; constant, or falling off as (R/(R+h))².
- Decision: flight blocks have fixed output widths (`flight::width_hint`), used by the width inference like the robot's, so body → gravity → body settles.
- Decision: earth axes are flat and do not turn (a light plane over a few kilometres); Euler angles are outputs only, the state is a quaternion.
- Tests: `verify.rs` `rigid_body_free_fall` (½gt² in three attitudes, ½v² + gh constant), `rigid_body_constant_force` (R·F/m in three attitudes), `rigid_body_torque_free_spin` (ψ = r·t; least- and most-inertia spins hold, the middle one turns over; energy and |H| to 1e-6; a non-positive-definite J is refused), `standard_atmosphere` (the published table at 0, 1, 5, 11, 20 km to 2e-4, and a +15 K day), `gravity_with_height`; `flight.rs` `quaternion_and_euler_round_trip`, `quaternion_norm_holds` (1000 s of tumbling, |q| − 1 < 1e-9). UI checks: the library has the flight blocks; five families; Modules › Flight › Body and Air adds a block.

### 2026-12-11: Session 9 continued (0.7.3, aerodynamics and the Datum Trainer)
- 0.7.2 released (CI and the release build green).
- New blocks in `flight.rs`:
  - **Air data** (`AirData`): v_b, Euler angles, wind (NED), ρ, a → V, α, β, q̄, Mach.
  - **Aerodynamics** (`Aerodynamics`): V, α, β, q̄, ω, δ = [δe δa δr δf] → F_a, M_a in body axes about the CG. Stability derivatives as vectors (CL, CD, CY, Cl, Cm, Cn). Past the stall, CL blends into a flat plate (σ(α) with an angle and a sharpness). A reference point moves the moments by r × F (for the centre-of-gravity sweep in 0.7.6). Signs: +δe nose down, +δa roll right, +δr yaw left.
  - **Propeller and engine** (`Propeller`): throttle, V, ρ → T, Q, rpm. CT and CP are quadratics in J; the engine gives throttle × full power with a density lapse ((σ − (1 − σ)/7.55)); its state is the shaft speed.
  - **Actuator**: second order per element, with rate and travel limits.
- **The Datum Trainer** lives in one place, `flight::TRAINER` (name, value, unit, note). It supplies the block defaults (test `defaults_are_the_trainer`) and the examples' variables (`examples::trainer_vars`). Its numbers:
  - CL at cruise 0.38, α trim 1.5°;
  - static margin 19 % of chord (Cmα/CLα);
  - best glide 1 in 11.4 at α 5.7°;
  - stall CL about 1.4 at 16°;
  - cruise needs about 70 kW, so throttle 0.7 at 1500 m.
- **Glide example** (`glide`, topic Flight): the Trainer, engine off, elevator −0.038 rad.
  - In the real app it sinks steadily, and the phugoid oscillation is visible and damps out.
  - Modules › Flight gained Glide Example, Forces and Flight Examples.
- Tests in `verify.rs`:
  - `air_data`: three cases with wind and attitude.
  - `aerodynamics_by_hand`: the build-up with rates and surfaces, and the reference-point shift.
  - `trainer_glide`: constant ρ; γ = −atan(CD/CL) at the zero-moment α to 1e-6, and V from lift = weight·cos γ.
  - `propeller_steady`: static closed form, and bisection at 55 m/s; torque × speed = engine power.
  - `actuator_limits`: second-order step to 1e-8, rate-limited slope, travel limit.
  - `glide_example`: within 0.05° with the real atmosphere.
- UI checks:
  - the library has the seven flight blocks;
  - Glide Example opens the model;
  - five example topics on the File page and in the Examples menu.

### 2026-12-11: Session 9 continued (0.7.4, aircraft trim and flight modes)
- 0.7.3 released (CI and the release build green). 0.7.2's macOS CI job had been cancelled after 15 minutes waiting for a runner, with no steps run. Re-running that job once passed it.
- **Aircraft trim** (`flight::trim`):
  - The generic trim drives every derivative to zero, which an aircraft cannot satisfy (its position changes), so flight has its own trim.
  - Unknowns: α, β, φ, θ, every other state, and the free variables. Ψ is 0, and the rates come from the turn's kinematics.
  - Residuals: the body's velocity and rate derivatives, ḣ − V·sin γ, β (coordinated), and every other state's derivative.
  - Solver: Levenberg–Marquardt, now one function, `linalg::lm`. The generic trim keeps its own loop; moving it over is a possible tidy-up. Recompiles are cached by variable values.
  - It returns α, β, φ, θ, the variables, `apply` (the body's x0/v0/e0/w0, the propeller's rpm0 and the actuators' x0) and the modes.
  - It runs in still air.
- **Flight modes** (`flight::modes`):
  - Central differences in flight coordinates [u v w p q r φ θ ψ h], with the other states held.
  - Eigenvalues of the longitudinal (u w q θ) and lateral (v p r φ) blocks.
  - Naming: the longitudinal pairs are the short period (faster) and the phugoid; the lateral pair is the Dutch roll, and of its real roots the faster is the roll and the slower the spiral.
  - The Trainer at cruise:

    | Mode | Period | Damping ζ | Time constant |
    | --- | --- | --- | --- |
    | Short period | 1.47 s | 0.57 | |
    | Phugoid | 29.8 s | 0.12 | |
    | Dutch roll | 2.39 s | 0.20 | |
    | Roll | | | 0.11 s |
    | Spiral | | | stable, slow |

- `Sim::states(i)` gives a node's state offset and count.
- **Example `trainercruise`** ("Trimmed cruise and flight modes"):
  - It trims itself when built (`examples::set_trim`).
  - Engine, actuators, and an elevator doublet at 5 s (three Steps, so the times are hit exactly).
  - A 55 m/s, 2.9° climb is beyond the Trainer's power; trim says so (a residual 9e-2 and the "too steep a climb" text). The test climbs 1.1° instead.
- **UI:**
  - Modules › Flight › Aircraft Trim (`ui/src/flight.tsx`, command `flight_trim`).
  - The fixture has a real trim (`dump.rs`).
  - UI checks: the spec is sent and the five modes are listed; Start runs here is one Batch.
- **Real app** (debug build, Xvfb):
  - The dialog opens with thr/de/da/dr ticked.
  - A 5°/s turn trims to 26.15° of bank (atan(VΩ/g) = 26.08°) with β = 0.
  - Start runs here, then Run, works.
  - Fixed on the way: the fields' layout (the `rfields` class won), "Pmax kW" as the engine label when the power is a variable, and the cruise example's overlapping blocks.
- **Tests (`verify.rs`):**
  - `trainer_trim_level_and_climb`: residuals < 1e-8; Cm = 0; body-z balance q̄S(CL cos α + CD sin α) = mg cos θ; θ = α + γ; more throttle to climb.
  - `trainer_trim_turn`: β = 0, and φ within 1 % of atan(VΩ/g).
  - `trainer_modes`:
    - Lanchester √2πV/g within 20 % (it leaves out the fixed-pitch propeller's thrust falling with speed).
    - The two-state short period and the roll root within 10 %.
    - The nonlinear phugoid period, from the airspeed crossings after the doublet, within 2 % of the linear one.
  - `trim_applied_flies_steady`: after set_trim, a 60 s turn holds V to 1e-3, h to 1e-2 and α to 1e-4.

## 5. Known limits and next steps

- The user ran 0.1.0 on Windows (installer, Python, printing, updater work). The 0.1.2 motor library has not yet been run on a Windows PC; CI builds and tests on Windows and macOS.
- The Python engine's large-array path (binary frames instead of JSON) is not needed yet: analyses send small data; step specifications send at most 20 000 points.
- A branch is a second wire from the same output (drawn along the first where they run together); a wire's first and last segments stay on their ports.
- Algebraic loops are reported, not solved (0.3). Discrete blocks have no sample offset yet, and are not linearised for analysis.
- Motors: no saturation, iron losses or BLDC commutation ripple; presets are typical values, not real machines; power-balance checks and switched reluctance are still to do. The switched inverter is slow for long runs (every switching instant is located); the average model is the default.
- Linear analysis works on single blocks; linearising whole models arrives in 0.3.
- Datum Plot has the same zip 2.x advisories (fix in Plot's chat: zip 9).
- After the first release: add Datum Sim to the hub's `apps.json` and copy `docs/brand/datum-sim-icon.svg` into the hub's `brand/` (in the hub chat), then regenerate the brain.

### 2026-12-11: Session 9 continued (0.7.5, wind, sensors and the autopilot)
- 0.7.4 released (CI and the release build green, first time).
- **Wind** (`flight.rs`): inputs V and white noise (a BandNoise block with PSD [1 1 1]); output the wind in earth axes.
  - Steady wind plus a (1 − cos) gust that rises over `dg` from `tg` and then holds (`next_hit` lands on both corners).
  - Dryden filters (along first order, across and vertical second order, observer form), gains × √π so that noise of intensity 1 gives variance σ². V is held ≥ 1 m/s. Output from states only (`feed` false), so Air data → Wind → Air data is not a loop.
  - The turbulence is added in earth axes, a simplification stated in the block's help.
- **Sensors** (`Sensor`): each element is scale·u + bias + noise, sampled every ts and passed on `delay` samples later; the first reading fills the delay. `feed` only when the delay is 0. Noise and bias take one value per input or one per element (`groups`).
  - IMU: ω, φθψ and F (without gravity) → rates, attitude and F/m. GPS: x_e, v_e. Air data sensor: V, h.
  - `rt::Noise` is now `pub(crate)` with `Noise::new`.
- **Example `autopilot`**:
  - `aircraft_sub`: the Trainer as one masked block (its 17 data as mask parameters, the TRAINER defaults); outputs x_e, v_e, φθψ, ω, h, V, α, β, F (air loads, for the IMU).
  - `autopilot_sub`: height → climb rate (limited 2 m/s) → PI → pitch → elevator with pitch-rate damping; heading (wrapped with atan2) → bank (limited 25°) → aileron with roll-rate damping; washed-out yaw damper; airspeed PI → throttle. 16 mask parameters (gains and trims).
  - It starts from the trim of `trainercruise` (copied: thr, de, θ and the body, propeller and actuator states).
  - The Trainer cannot climb at 3 m/s and 55 m/s: the throttle saturates. At 2 m/s it still does, with the speed sagging to about 52 m/s; the notes say so.
- **Tests (`verify.rs`):** `wind_gust_and_steady` (exact), `dryden_turbulence_statistics` (σ within 6 % and the along correlation at L/V within 0.06 over 2000 s), `sensors_sample_delay_bias_noise` (delay, bias, hold, F/m, σ within 3 %), `autopilot_example` (height, heading, speed and bank bands).
- **UI:** Modules › Flight › Wind and Sensors; the Autopilot in the Flight examples; help and Where Is…; UI checks for both.

### 2026-12-11: Session 9 continued (0.7.6, the Mission showcase)
- 0.7.5 released (CI and the release build green, first time).
- **Setup scripts set numbers only** (overrides are `f64` through sweeps, sliders and `--set`), so the Mission's route is 16 scalar variables (n1 e1 h1 v1 … n4 e4 h4 v4) that its setup script computes from the circuit's size and prints as a table of legs. The model's values equal the script's, so `set` is empty and the run is the same without Python (the Rust test drops the setup script). Letting scripts set vectors is a possible later change.
- **Waypoints** (`flight.rs`): input x_e; outputs targets [h ψ V], the active waypoint (1-based) and the distance to it. Direct-to heading (atan2); the switch happens in `update` (major steps) inside the capture radius; after the last waypoint, start again or hold the last heading.
- **Example `mission`** (330 s, about 3 s to run): `fly` and `start_trimmed` now build the shared Autopilot, Aircraft, wind and sensors for both examples. The Aircraft mask gained `ref` (the aerodynamic reference from the CG), set to `[xcg 0 0]`; `mass` feeds the Aircraft and the IMU. Heading scopes show −45° to 315° so that north does not jump.
  - The Mass and CG study script: five cases; the holding error from when each new height is first reached within 1 m; mean throttle and elevator. Results: held within 3.2 to 3.7 m; elevator −1.1° (CG 15 cm forward) to +2.5° (15 cm aft).
  - The worst error after 100 s, and a 60 s "level" window, both measured the climb, not the holding; hence the per-segment measure.
- **UI:** a Showcase tile on the File page (drawn route art); Mission Example is the Flight group's big button (the glide stays in Flight Examples); Waypoint guidance in Wind and Sensors.
- **Tests:** `waypoint_guidance` (headings, switching, restart and hold), `mission_example` (the order 1 2 3 4 1 2, each waypoint left within 520 m, heights within 10 m when level); Python `MissionExample` (the setup changes nothing and prints four legs; the study prints five rows and one plot and puts the mass back); UI checks for the tile and the button.

### 2026-12-11: Session 9 continued (0.7.7, the aircraft 3D view)
- 0.7.6 released (CI and the release build green, first time).
- **AircraftView** (Flight): a sink with inputs x_e and φθψ; parameters Aircraft drawn (× life size, 60) and Play speed (× real time, 10). It is listed with the other view sinks in `rt.rs`, `compile.rs` (logged channels), `scope.tsx`, `canvas.tsx`, `frame.tsx` and `cmds.ts`.
- `flight::frames(view, results, max)`: time, position and the body-to-earth matrix per drawn frame (about 1500 from the app). The window only places them.
- The window (`aircraft3d.tsx`): the grid spacing is a round 1, 2 or 5 × 10ⁿ, about ten lines across the track. The camera fits the path. The aircraft at 30× was hard to see over a 4 km circuit, so the default is 60×.
- In the Autopilot and Mission examples (double-click after a run; their notes say so).
- **Tests:** `aircraft_view_frames` (positions are the results; the matrices are orthonormal, with body x along heading and pitch; an unfed view says what it needs). UI checks: every frame drawn over a grid, with the play bar; Play moves the aircraft. The fixture has the Autopilot's frames.
- **Real app:** the Mission's 3D view on the Scopes page, before and during Play (t = 91 s, h = 1653 m).
- **Next:** 0.8.0, the milestone: the flight verification record, help cards and docs. Not requested yet.


### 2026-12-11: Session 9 continued (0.7.8, the road to 1.0)
- 0.7.7 released (CI and the release build green, first time).
- **The user's request:** a deep look at what block-diagram tools offer, including their add-on modules ("toolboxes"), and at open-source tools; where Datum Sim stands; a bigger roadmap. The verification record and the signed installer **move to 1.0**, far away; the gaps are filled first.
- **The named comparison was given in the chat only** (ROADMAP §7). `docs/PLAN-roadmap.md` has the generic result: what the field offers by area, our gaps by size, fifteen more stages, why this order, five questions with defaults.
- **New stages after FL, DS and U:** K core blocks (0.10.x), L logic (0.11.x), V diagnostics (0.12.x), SP signal processing (0.13.x), CE control and estimation (0.14.x), D exchange with SSP (0.15.x), P power and energy (0.16.x), VE vehicle (0.17.x), M multibody, mobile robots and drones (0.18.x), FT fluids and thermal (0.19.x), E studies (0.20.x), F speed and scale (0.21.x), X open up with Linux and macOS (0.22.x), then 1.0.
- **Field stages are modules** on the Modules tab (the user did not know what to call toolboxes; the window already says Modules).
- Updated: ROADMAP (§1, §3 and every stage table, §7b), COVERAGE (where each gap is planned), site.json (the public roadmap, 17 stages to 1.0), `features.ts` (35 planned features with their releases), the library's planned FMU block (0.15.1), SUPPORT.md.
- **Open questions** (PLAN-roadmap §5): the order; which module first; Linux and macOS earlier; place communications, discrete events, neural networks or spacecraft; split big stages.
- **Next:** 0.8.0, the flight milestone, when the user asks.

### 2026-12-11: Session 9 continued (the two studies combined)
- 0.7.8 released (CI and the release build green, first time).
- The user shared their own depth study of 0.7.7 (made with another assistant; it names commercial tools, so it stays out of the repository). Combined with the breadth study in `docs/PLAN-0.8.md`, in generic words.
- **Reproduced here** (`datum-sim-cli serve`): F1, the importer takes bare `A^2` and `A/B` element-wise (`*` and `.*` are right); F2, a relay on a 6 ms pulse is missed with a 0.2 s maximum step (9 steps, 0 events) and found at 1 ms (2 events). F6, two ResourceWarnings in the Python tests (Python 3.13).
- **Proposed order:** 0.7.9 correctness patch (F1, F2, linearisation labels, F6) → 0.8.0 flight milestone with its limits → drive studies → diagnostics and discrete linearisation (stage V moves up) → FMI 2.0 import and physical subsystem ports → ease of use → core blocks, state machines and the modules. Five questions in PLAN-0.8 §4; nothing built yet.

### 2026-12-13: Session 9 continued (0.7.9, the correctness patch)
- The user agreed every default in PLAN-0.8 §4, and asked whether Datum Sim opens .m files generally. Testing that found more: Octave's `endif`-style closers left the rest of the file "inside the block", a `# [unit]` after `;` lost its unit, ranges and transposes were refused. All fixed in 0.7.9. Not done: `.mat` files (exchange stage), running whole scripts (would need an installed Octave as a separate program; later, optional).
- **F1 (`expr.rs`, `mfile.rs`):** `expr::parse_m`/`eval_m`, a parameter-file reading: bare `^` is the matrix power (`Bin('p')`, whole powers by squaring, negative through the inverse), bare `/` the right division (`Bin('r')`, `solve_right` with partial pivoting, refused below 1e-12 of the largest entry), `.^` `./` element-wise, `'` and `.'` the transpose, `a:b` and `a:s:b` ranges (`_range`, below + and −), powers left to right and tighter than a sign (2^3^2 = 64, −2^2 = −4), `**` the matrix power. The engine's own `parse` is unchanged (`^` and `/` element-wise, no `'` or `:`): `expr::tests::engine_and_file_meanings`. Octave: `CLOSERS` (`endif` … `until`), `do`/`unwind_protect` open blocks, `#` comments after `;` keep their unit. Test `mfile::tests::matrix_meanings_and_octave`.
- **F2 (`solve.rs`):** `Opts::event_res`: with switching functions, each accepted step is also checked at evenly spaced points on the dense output no further apart than the resolution (at most 255 inner points; the largest step is capped at 256 × resolution), and the first crossing is bisected from there. `SimSettings::event_res` (0 = automatic: span / 2000), `RunStats::zc_checks`, the session setting `event_res`, the Inspector row "Event resolution". Test `verify::narrow_pulse_events`: the 6 ms pulse at a 0.2 s step is found with both edges exact (the relay is high for 6 ms within 1e-9), as at 1 ms; under 40 steps and about 2000 checks.
- **F3 (`linearise.rs`):** `Linear::basis` ("continuous" or "continuous, discrete held"), in the report JSON and the Loop analysis dialog. Test `linear_basis_is_stated`; UI check.
- **F6:** the setup-runner test and `Session.close` closed their pipes.

### 2026-12-13: Session 9 continued (0.8.0, the flight milestone)
- 0.7.9 released (CI and the release build green, first time).
- **Verification record** `docs/verification/2026-12-13-flight.md`: every flight check with its method; **verification, not validation**: the Trainer is invented and no independent tool was run; a table of where the model holds (flat earth that does not turn, standard atmosphere to 32 km, subsonic with Mach reported but unused, linear coefficients into a smoothed flat-plate stall at ±16°, fixed-pitch propeller, Gagg–Ferrar engine lapse, no spins, ground effect, slipstream or flexible structure).
- **Smoke test** (`ui/src/smoke.ts`): a new step flies the Mission (its setup script on the app's Python), checks the results reach the stop time and draws the 3D frames. Locally under Xvfb: 9 of 9 steps, 66 063 points, 1470 frames, ending at 1651 m.
- **Help**: the Flight card ends with the limits. UI check.
- site.json: Flight done, Drive studies next; highlights for the event resolution, the records' meaning and `.m` import.
- **Next:** stage DS, drive studies. It opens with `docs/PLAN-study.md` and questions (PLAN-0.8 §3 step 3 holds the agreed shape: case file and command line first, checks, tolerant comparison, a bundle, first study a PMSM with a flexible shaft and load).
- 0.8.0 released (CI and the release build green, first time). The installed Windows app's smoke test passed all 9 steps, the Mission flight included (release run 49069443911).

### 2026-12-13: Session 9 continued (work in phases)
- The user: "instead of going one by one, let's work in phases; if a few versions come one by one I can check tomorrow." ROADMAP §3 "How a phase works": a phase is one stage, its plan's questions answered once, then every release built and published in a row; the user checks at the end; stop early only for a decision that is the user's or a failure that cannot be fixed inside the phase.
- The stages after flight renumbered as **phases 1–16** in PLAN-0.8's combined order: 1 drive studies 0.8.x, 2 diagnostics 0.9.x, 3 the bridge (FMU import, physical subsystem ports) 0.10.x, 4 ease of use 0.11.x, 5 core blocks 0.12.x, 6 logic 0.13.x, 7 signal processing 0.14.x, 8 control and estimation 0.15.x, 9 exchange 0.16.x (with .mat import), 10 power 0.17.x, 11 vehicle 0.18.x, 12 multibody 0.19.x, 13 fluids 0.20.x, 14 studies 0.21.x, 15 speed and scale 0.22.x, 16 open up 0.23.x, then 1.0. ROADMAP, COVERAGE, site.json, `features.ts` (36 planned features, a new Studies one at 0.8.5) and the library's planned FMU block (0.10.1) follow.
- **Phase 1's plan:** `docs/PLAN-study.md` (study file, checks, baselines, provenance and bundle, Studies page, report and three example studies), five questions with defaults. Waiting for the answers; nothing built.

### 2026-12-13: Session 9 continued (phase 1 begins: 0.8.1, study files)
- The user: "go ahead with phase 1 with defaults but don't jump to 0.9.0, complete until 0.8.7; later I will verify the version and the app, and we correct issues before we jump version numbers." All five PLAN-study answers are the defaults (JSON `.dstudy`, a zip `.dbundle`, a printable report saved as HTML from the command line, publish each release as it is done, three example studies). The phase now ends at **0.8.7** (the verification record and a rerun from a bundle on the installed app); ROADMAP and PLAN-study say so.
- **0.8.1** `crates/core/src/study.rs`: `Study::parse` checks names, stop times, sources and that `from` names an earlier case; `run` applies the study's inputs (they must be model variables), then per case: numeric `set` as this run's overrides (recorded as "run"), text `set` as a new expression, `params` by block path, `files` (a From file block's file, relative to the study), `sim`, `stop`; `from` a case's end (continuous states and time carry over; discrete blocks restart, and the case's notes say so) or `op:NAME` (its states, time and variables). An error is that case's result; the rest still run. `compile::run_x` returns the final state; `Session::with` and `Session::path`.
- `datum-sim-cli study FILE [--case NAME] [--out DIR]` (a CSV per case and `study.json`; exit 2 when a case could not run); the `study` request in `serve`; Python `ds.Study(path).run()` → `StudyRun`. Help › Automation shows both (UI check).
- Tests: `study::tests` (the mass–spring–damper's three cases against closed forms: peak 1 + e^(−πζ/√(1−ζ²)) and its time, final values, the free release from the first case's end state; the plan for one case; every mistake named), `cli::study_runs_its_cases` (same numbers as the engine, exit codes), `py/tests/test_api.py::Studies` (Python equals the command line's CSV exactly).

### 2026-12-13: Session 9 continued (0.8.2, checks)
- 0.8.1 pushed and dispatched (results in the next entry).
- `crates/core/src/checks.rs`: ten kinds on the logged points, crossings by linear interpolation. Settling: the band is a fraction of the step |target − start| (default 2 %) or `tol` absolute; the value is the time it enters the band for good, from the interval's start; still outside at the end → no value, fail. Overshoot % of the step past the target, rise 10–90 %, both refuse a zero step. A check that cannot be measured (missing signal, no points) is an **error**, not a failure. Checks are validated when the study is read ("Case 'a': …").
- `CaseRun::checks`, `study::Verdict` (passed, failed, errors; `code()`), in `case_json`, the `study` request (`verdict`, `pass`) and the CLI (a line per check; `summary.json`, which replaces 0.8.1's `study.json`). Python `StudyRun.checks`, `failures`, `passed`, `verdict`.
- Tests: `checks::tests` (every kind against closed forms on 1e-4 s samples: second-order peak and its time, overshoot, 1 − e^−t rise ln 9, settling ln 50 and ln 10, mean, sine RMS 1/√2, crossings at ln 2 and 5/12 s, order and out of order; failures and errors in words), `study::tests::checks_give_the_verdict` (the msd's 52.66 % overshoot, a deliberate peak failure), `cli::study_checks_set_the_exit_code` (0, 1, 2), the Python test's failure and verdict.

### 2026-12-13: Session 9 continued (0.8.3, baselines)
- 0.8.1's release: CI, the release build and the installed smoke test (9 of 9) green (run 49134043583). 0.8.2 pushed and dispatched.
- The container's disk allowance filled (40 GB of old test binaries in `target/debug/deps`); `cargo clean -p datum-core -p datum-sim -p datum-sim-cli` freed 38.7 GB. Remember it when builds pile up.
- `crates/core/src/baseline.rs`: a study's `"baseline": "folder"` turns comparison on; `"compare"` holds the policy, saved with the baseline (if the study's later differs, the saved one is used and the case's notes say so). Results are `CheckResult`s of kind "baseline" (value = largest difference, `at` = first failure or largest; `run`, `baseline`, `allowed` at the first failure), so they count in the verdict and the exit code. Saving one case keeps the other saved cases. `study::save_baseline`; the CLI's `--save-baseline` and the request's `save_baseline` run without comparing.
- Tests: `baseline::tests` (a run against itself is exactly zero; 2 % more gain fails just after the step, inside before that point; a loose tolerance passes; a step moved 10 ms passes with ± 20 ms shift, fails with ± 5 ms, per-signal shift wins; short runs and missing cases named), `cli::study_baseline_save_and_compare` (exit 0 then 1), the Python test (save, then pass).

### 2026-12-13: Session 9 continued (0.8.4, provenance and the bundle)
- 0.8.2's release: CI, the release build and the installed smoke test green. 0.8.3 pushed and dispatched.
- **Dependencies:** `zip` 9 (MIT) with only `deflate-flate2-zlib-rs` (flate2 needs a backend chosen; zlib-rs is already in the app's tree), `sha2` 0.10 (already in the tree). NOTICE says so; cargo deny ok.
- **Provenance:** each case's `provenance` lists every model variable the run used: value, unit, source and reference from the study's `inputs` ("default" when not listed), and `set_by` (model, setup, run). Input files are hashed (`files`); a case file given as `{"file", "sha256"}` must still match.
- **Bundle:** `bundle::write` gathers the model (files its blocks read, other than To file, copied to `inputs/` and the parameters rewritten), the study rewritten to `model.dsim` and hashed inputs, the baseline, `results/CASE.csv` and `summary.json`; `manifest.json` lists every file's SHA-256 and size, the verdict and each check's pass. `bundle::open` checks every hash before anything runs. The CLI's `--bundle FILE` and `study FILE.dbundle` (exit 1 when the rerun's verdict differs); the request's `bundle` and `rerun`; Python `run(bundle=…)`, `StudyRun.provenance`, `files`, `rerun`. Not gathered: meshes a URDF file names, and files a setup or Python script opens itself.
- Tests: `bundle::tests` (made in one folder, rerun from the bundle alone elsewhere to the same verdict with a deliberate failure; a changed input caught inside a bundle and through a study's hash; the verdict comparison names the case; SHA-256 known answers), `cli::study_bundle_reruns_elsewhere` (provenance in the summary, rerun after the folder is deleted), the Python test (rerun equals the original exactly).

### 2026-12-13: Session 9 continued (0.8.5, the Studies page)
- 0.8.4's release: CI, the release build and the installed smoke test green (10 ok).
- **Studies page** (Simulate › Studies): New (needs a saved model; the study names its file), Open (`.dstudy` or `.dbundle`; a bundle is read-only), Save, Save As; tabs Cases (name, start from, stop, values as `J = 0.03, Kp = Ki/2`; checks per case), Inputs (source and reference per model variable), Results (verdict, one row per check, provenance), Study file (the JSON, Check and Apply). Run all and Run This Case; Save Baseline; Make Bundle.
- **The open model runs** when the study names its file (`run_on`), so unsaved changes count; the results say so.
- **A results row** closes the page and opens the case's run in the scopes (`study_show` puts it in the history as "Study · case"), with cursor A at the first failure (`scopeFocus`, ignored after 3 s so a later scope does not jump) and the baseline's min–max band on the signal's plot (`study_envelope` → `studyEnv`).
- **Real-app check found two bugs, both with UI checks now:** the page's button rows used the class `row`, which the grid view makes absolute (renamed `srow`); and a new check had no signal before the model had run (`study_signals` lists the compiled model's signals).
- Not checked in the real app: Save Baseline, the band in the scopes, Make Bundle and opening a bundle (covered by UI checks with mocks and by the core and CLI tests).

### 2026-12-13: Session 9 continued (0.8.6, the report and example studies)
- 0.8.5's release: CI, the release build and the installed smoke test green (10 ok).
- **Report:** `report::html` makes one page with its own CSS and inline SVG plots (each signal thinned to about 600 points keeping each bucket's extremes; round ticks; limit lines green or red, a target or level grey; the reading time marked; the checked interval shaded; the baseline's band when there is one). The date is passed in, so the same runs give the same page. The shell makes it when a study run ends (`Last.report`); Studies › Results › Report… shows it in a frame with Print (the frame's own print) and Save as Web Page (`study_report`).
- **Example studies** in `crates/core/studies/`, all passing: `pmsm-shaft` (start, load step and stop chained with `from`, then the start with the switched inverter: settling, peak torque and shaft torque agree with the average model within 1 %), `induction-start` (rated fan, heavier fan, weak mains: inrush, peak torque, run-up time to 90 % of synchronous speed, running speed), `inverter-heating` (40 °C, 55 °C, overload: the junction settles at ambient + 0.4 K/W × loss, 66.5 °C for 66.2 W). `Study::load` and `study::text_of` take `example:ID`, so the CLI, the request and Python open them by name. The test `study::tests::example_studies_pass` checks all three.
- **New example** `pmsmshaft`: the 15 kW drive with a flexible shaft (twist rate, twist, ks and cs, built from blocks) and a load inertia; the speed PI is tuned on Jm + JL; `wref`, `TL` and `tload` are variables so cases can change them. Example count 37; thumbnails regenerated (only the new one changed).
- Removed the planned "report" entry.
- **Real-app check:** the example list, the PMSM study run (14 passed) and the report dialog seen in the app. It found the results table laid out by the global `.grid` rule (header off its columns): renamed `sgrid`, and a UI check now asserts every Studies table lays out as a table with its header over its columns (seen failing with the old class). Not checked in the real app: Print (the WebView's print dialog) and Save as Web Page.
- **Decision:** class names on new pages get a page prefix (`srow`, `sgrid`, `sinputs`); `.row`, `.grid` and `.inputs` are taken by older views.

### 2026-12-13: Session 9 continued (0.8.7, close of phase 1)
- 0.8.6's release: CI, the release build and the installed smoke test green (10 ok). 0.8.7's: the same, with 11 ok on the installed Windows app, including the new study step (14 checks pass; a bundle of 8 files reruns to the recorded verdict).
- **Smoke test:** a step "an example study, bundled and rerun": `study_open("example:pmsm-shaft")`, `study_run` with `then: "bundle"` and `out` (next to the smoke report, so no dialog), `study_open` of the bundle, `study_run` from it (rerun same), `study_report` (verdict and plots). Ran here on Linux through the real bridge: 14 checks pass, a bundle of 8 files, the rerun gives the recorded verdict.
- **Verification record** `docs/verification/2026-12-13-studies.md`: what each test checks, the example studies' numbers against closed forms, where the results hold, and what was not verified (Print and Save in the real app, the band in the real app's scopes, the Open dialog for a bundle; this session on Linux only).
- **Phase 1 is done (0.8.1–0.8.7).** Per the user (2026-12-13): stop at 0.8.7; the user checks the app and the version; fixes ship as 0.8.x before 0.9.0.

### 2026-12-28: An outside audit of 0.8.7 (under discussion, nothing built yet)
- The user ran an outside audit of 0.8.7 (with Datum Schema 0.11.28) and shared the report and its evidence. The report names commercial tools: keep every name and comparison out of the repo (FAMILY §13).
- **Checked here against the code:**
  - **SIM-02 reproduced:** a model with no states logs NaN (1/0, sqrt(−1)) and the run still reports success.
  - **SIM-03:** past `MAX_POINTS` (2 000 000) the run carries on unlogged; checks then run on the cut-off series without saying so.
  - **SIM-04:** Check and the sample-time colours (`rates`) run the model's setup script (Python), and there is no trust step for a model from someone else. SECURITY.md does not say so.
  - **SIM-05:** a Python block waits for its answer with no time limit, so Stop cannot end a hung function.
  - **SIM-12:** an unknown solver name silently becomes Dopri5.
  - **SIM-15:** To File writes wherever the model says, absolute paths included.
  - **SIM-01** (the network Newton accepts a small step without a residual check) is visible in `physical.rs` but was not reproduced with a failing model.
- **The rest:** SIM-06…16 are plausible from the code but not checked. SCH-01…04 are in Datum Schema, which is not in this session.
- **The audit proposes:** an S0 correctness-and-trust track first; a Schema↔Sim exchange contract (stable IDs, units with basis, provenance, hashes, review-only results); then a process track (liquid tank slice, gas, pumps, heat exchangers), operator screens, alarms and scenarios. That is offline only, never a plant connection.
- **Pending:** the user's decisions on the order and scope (the next session's discussion).

### 2026-12-28: 0.8.8 (audit fixes I)
- The user chose fixes first (0.8.8–0.8.10), before any new phase.
- **Non-finite signals:** `Runner::major` checks every logged channel after the outputs. The first one that is not finite stops the run: "The signal 'F' became infinite at t = 0 s: look for a division by zero…". All 37 examples and every test still pass, so no example logs a non-finite value.
- **Physical networks:** `Network::solve` needs the step criterion and also a residual 1e6 below its start (or below 1e-8·(1 + start)) with every unknown finite. `NetRt::update` (accepted steps only) records a fault when the network has no solution; `run_x` reports it. A runtime-only unsolvable network was not built for the test (the model check refuses contradictory sources first); the test feeds a zero-state circuit a NaN source.
- **The log limit:** `Results.t_end` is the time reached. `run_checks` on a truncated run gives an error ("not judged") per check. The study's `end` uses `t_end`, and the live progress bar too. `Sim.max_points` defaults to `MAX_POINTS` and the test sets 10.
- Tests: `api::tests::non_finite_signals_end_the_run`, `api::tests::a_full_log_is_not_judged`.

### 2026-12-28: 0.8.9 (audit fixes II: trust and control)
- 0.8.8's release: CI, the release build and the installed smoke test green (11 ok).
- **Trust (SIM-04):**
  - `App.trusted` is set on open: true if the model has no Python (`compile::code_in`) or its file text's SHA-256 is in `trusted.json` (beside options.json). It is true for new models and examples. On recovery it is true only if the model has no Python.
  - Saving while trusted adds the saved text's hash. `trust_model` sets it and adds the file's hash if it is saved and unchanged.
  - `py::ensure_for(app, m, trusted)` refuses untrusted code (run, sweep, analyses, studies). Check uses `compile_with(..., false)` with a warning; `rates` and `study_signals` compile without the setup script when untrusted.
  - Studies: a model file or a bundle's model that is not trusted gives an error ending `[trust:SHA]`; the page asks, calls `trust_hash` and runs again. The CLI and the Python API still run everything (SECURITY.md says so).
  - Window: `TrustBar` (frame.tsx) under the bar above the diagram, Show Code (`trust_code`), Trust This Model.
- **Python block deadlines (SIM-05):** the reader thread and channel; `CALL_MS` 10 s per call (tests set 400 ms), `LOAD_MS` 60 s to start; `pyblock::cancel()` (the app's Stop) ends a wait within 50 ms. Test in `verify::python_block`.
- **To File (SIM-15):** `to_file_path` takes a relative path inside the model's folder only (no absolute, no `..`); an unsaved model writes nothing and says why. Test in `src-tauri` (`to_file_stays_in_the_models_folder`).
- Real-app check: the scripting example saved as a file opens with the trust bar; Run is refused with the message; after Trust the run works with its setup script. The Studies trust prompt and Show Code were checked with UI checks only.

### 2026-12-28: 0.8.10 (audit fixes III: no silent repairs)
- **Unknown solvers (SIM-12):** `compile_with` refuses a solver not in `model::SOLVERS`, naming the valid ones. `set_sim` already did. Files, studies and the CLI now meet the same rule.
- **Repairs reported:** `model::repair` writes notes into `Model.repaired` (`#[serde(skip)]`). `compile` turns them into warnings ("When the file was read, … Save the model to keep the repair."). The window's `open` sends them once (`Out.repaired`), the store toasts them, and saving clears them.
- **Ids (SIM-11):** a file whose largest id is above u32::MAX/2 is refused as damaged, so `next` can never overflow.
- Test: `hardening::tests::no_silent_repairs`; UI check 13h.
- **Left from the audit for later phases:** SIM-06 (loop tolerances), SIM-07 (conflicting initial conditions), SIM-08 (event edge cases), SIM-09 (live-tuning identity), SIM-10 (full snapshots for chained cases), SIM-13 (runtime install staging), SIM-14 (Python block cache), SIM-16 (run manifests). The SCH items need the Schema repository.
- Release results: 0.8.9 and 0.8.10 published, each installed smoke test 11 ok. CI for 0.8.10: check, deny and Windows green. **macOS was cancelled twice (the run and one re-run) after 15 minutes with no runner assigned and no steps**: GitHub's macOS runner supply, not the code (the audit saw the same on Datum Schema). If it keeps happening, consider a timeout or a macOS job only on tags.
- **Decision (the user, 2026-12-28): macOS is skipped in CI.** `ci.yml`'s platforms matrix is Windows only. Linux runs the full checks in `check`; the release build is Windows. macOS may come back with phase 16 (Linux and macOS builds).

### 2026-12-28: 0.9.0 and the overnight plan
- The user (2026-12-28): "you can do a over night work you can start with 0.9.0 complete one by one and complete till 0.9.7; once one version is completed and CI is green you can go to next." So phase 1 is closed at 0.9.0, phase 2 is planned in `docs/PLAN-0.9.md` with defaults and no question round, and each release waits for green CI before the next.

### 2026-12-28: 0.9.1 (the run report)
- **Event timeline:** after the solver locates an event, it evaluates the switching functions at the event time and passes the crossed ones (with direction) to `Hooks::event`. `Runner` maps each index to its block (`zo..zo+nz`). Sample hits are not events (they are scheduled); a block's rate is in `rates`.
- **RunReport:** `compile::RunReport::of(&Results)` is the one owner of the words. Notes: more than a quarter of the steps rejected (at least 100 tried); a block with at least 1000 events or more than 10⁴ per second ("chattering"); dropped events; a cut-off log; a stopped run. `time_words` and `rate_words` ("every 250 ms").
- **Window:** Results › Run Report and the RUN chip open it. Events by block, with "Only these"; the timeline shows the first 500; clicking an event closes the page and opens the scopes with cursor A at its time (`scopeFocus`).
- Tests: `verify::event_timeline` (a 1 Hz sine into a ±0.5 relay switches at 1/12, 7/12, 13/12 and 19/12 s, each to 1e-9), `cli::run_report_lists_the_events`, the Python `RunReport` test, UI check 13i. Real-app check: the thermostat's 11 relay events.

### 2026-12-28: 0.9.2 (rates and sizes on the diagram, Model Check)
- `rate_view` now carries `words` and `outs`, so the window only draws. The legend reads "Every 100 µs".
- Model Check: the planned register's description promised unit clashes; those are not built (there is no unit checking yet). The help says what it does find: Check's errors and warnings, rates, sizes, and blocks fed by several rates.
- Real-app check: the digital PMSM shows "1 ms", "100 µs", "mixed" and "const." above blocks and /3 and /2 on its vector wires. It found unnamed blocks (Sums) listed blank in Issues › Rates, now "Sum (no name)", and an unsorted rate summary, now continuous first, then fastest first.
- Tests: `api::tests::rates_and_sizes_for_the_diagram`, UI check 13j.



### 2026-12-28: 0.9.3 (physical networks say what failed)
- **Starting values (SIM-07):** `Network::new` takes `Labels`. Two `Cap` prims in one group with different non-zero starts (after the ratio) are an error naming both parts and the unit. A 0 start is the default value and gives way to a set one. I chose that because an explicit 0 cannot be told from the default; the earlier rule, where the first start won, silently ignored the second.
- **Check:** a zero column of the Jacobian names "nothing sets the voltage at VS.p"; a zero row names the equation. Fighting sources, such as two voltage sources in parallel, still give the general message, because their Jacobian is singular without a zero row.
- **Failed solves at run time:** `Sol.worst` names the largest residual, for example "the balance of currents at R1.n is off by 0.3 A". That path is not covered by a test: the model check refuses the models I could build that fail this way.
- **Loops (SIM-06):** each torn signal converges to 1e-11·(1 + |g|) on its own; failure means any signal is outside 1e-8·(1 + |g|) at an accepted step; a failed guess is not kept.
- Test: `api::tests::networks_say_what_is_wrong`. There is no visible window change beyond the messages, so no real-app check was needed.

### 2026-12-28: 0.9.4 (events and live tuning)
- **Event search (SIM-08):** the behaviour stays the same and is now stated. A switching function is checked at each step's end, and inside steps when `event_res` is set. Bisection places each event to about 1e-12 of the run's length. A tangent touch is not a crossing (by design, documented in the report and the help). Simultaneous crossings are all recorded at one time in block order.
- **The test** `verify::events_edge_cases`: two relays on one sine switch together at 1/12 s. A 0.2 ms Gaussian pulse at 0.5007 s is missed with no resolution (the steps of a stateless model reach 2 ms; a first try at 0.5 s sat on the step grid and was found by luck) and found with 10 µs at its exact times.
- **Live tuning (SIM-09):** `live_set` compiles the model with the old values too and calls `take_rts_checked`. A change of sample time, of a block's state count or of its output size is refused with "stop the run and start it again". Test: `verify::live_changes_keep_meaning`. The live refusal was not seen in the real app; it is the same error path as other live errors (a toast).

### 2026-12-28: 0.9.5 (discrete linearisation)
- **Engine:** `bode` and `margins` now go through `bode_by` and `margins_by`, so one code path serves both continuous and discrete. `margins_z` also tests z = −1, where a discrete loop's response is real: the phase crossover sits exactly at the Nyquist frequency, and a grid only approaches it.
- **Test:** `lti::discrete_against_closed_forms`. 1/(s+1) at h gives Ad = e^(−h) and Bd·C = 1 − e^(−h). 1/s at h = 0.1 gives h/(z − 1): phase margin 90° − asin(h/2) = 87.134° (to 1e-4°), gain margin 2/h = 20 at π/h. The continuous margins of 1/(s(s+1)(s+2)) are still 6 at √2.
- **Window:** the sample time defaults to the model's fastest discrete rate (`fastest_rate`). With none, the tab asks for one.
- **Real-app check:** the DC motor loop at Ts = 0.01 s gives discrete margins of 21.04 dB and 78.96° against 84.76° continuous. It found two bugs, both fixed:
  - The plot was not redrawn when a result arrived; an effect on the result now redraws it. The UI check was seen failing without the fix.
  - The PID's integrator at z = 1 was reported as "not all inside"; the facts now count poles inside, on and outside the unit circle.

### 2026-12-28: 0.9.6 (Python reliability)
- **Runtime install (SIM-13):** `install` is a pure function of paths, with the check passed in. The test runs it on Linux with fake runtimes: a failed check, a zip without python.exe, a good install (3 removed, 4 kept, 5 in place, zip gone, no lock), already installed, and a stale lock. The real check (`python -c "import numpy, scipy, control"`) runs only in the Windows release build, so it is covered by the installed-app smoke test, not by a unit test.
- **Python block cache (SIM-14):** keyed by the input. A sampled block inside an algebraic loop (y = f(1 − y), f = u/2) now settles at 1/3; with the old cache it gave 0.33350 (the test was seen failing). Consequence, in the help: inside a loop, f may be called again at one sample while its input settles.

### 2026-12-28: 0.9.7 (reference cases)
- **Cases:** six, with closed forms. Errors seen: about 1e-14 for the exponentials (the crossing time and the final value), 1e-16 for the discrete integrator, and 8e-9 and 1.2e-8 for the mass–spring peak and first crossing (read from points 0.5 ms apart). Tolerances: 1e-9 relative, 1e-12 for the integrator, 1e-7 for the mass–spring. Each case sets tight run settings (rtol 1e-10, a largest step) so the logged points are fine enough.
- **Why studies:** the cases reuse study files, so the CLI, Python, the Studies page and a test all run them with nothing new to maintain. `docs/reference/README.md` lists the cases with their closed forms, tolerances and the errors seen.
- **Check wording:** a band narrower than 1e-4 of its centre reads "1.5266205993 ± 1.52662e-7 m", with the measured value at 10 significant figures. Before, it read "between 1.52662 and 1.52662".
- **Phase 2 is built (0.9.1–0.9.7).** 0.10.0 closes it after the user's check (the verification record).
- **Overnight run results:** 0.9.0 to 0.9.7 each published only after the previous one's CI was green. Each release had CI green (Linux checks, Windows, deny) and its installed Windows smoke test at 11 ok. The 0.9.6 smoke ran the new staged Python install for real. Next: the user's check of phase 2, then 0.10.0 (the verification record).

### 2026-12-29: plan for 0.9.8 onward
- The user: the review's fixes and features continue as 0.9.8, 0.9.9, … ; **0.10.0 only when the user says so**. Plan: `docs/PLAN-0.9.8.md` (0.9.8 snapshots SIM-10, 0.9.9 manifests SIM-16, 0.9.10 licences beyond Rust, 0.9.11 loose ends, 0.9.12 phase record; Schema exchange and process track pending the user's choice). Four questions asked; nothing built yet.
- Answer 1 (2026-12-29): the Schema exchange and the process track are part of 0.9.x, after 0.9.12, each with its own plan and questions. Questions 2–4 still being discussed.
- Answers 2–4 (2026-12-29): snapshots note when a Python block's state starts again; manifests are recorded on every run, shown in the Run Report, written on request (button, `--manifest`) and inside bundles and reports; **the bundled Python runtime is an accepted licence exception** (NOTICE, CLAUDE.md). Building 0.9.8 now.

### 2026-12-29: 0.9.8 (whole-state snapshots)
- **What carries:** every block's own state, through `Rt::save` and `load`. `Sim::shape` is each node's id, kind, states, switching functions, output sizes and rate; a snapshot fits only the same shape. A parameter change keeps the shape; a sample-time or size change does not, and the case then restarts its discrete blocks with a note saying why (the old behaviour, now explained).
- **A real bug found by the test:** the instant where the first case ended was sampled twice, at the end of one run and the start of the next. `Sim.resumed` now skips the first accepted step's updates after a restore. The test (`study::tests::snapshots_carry_every_state`, the digital DC motor at a fixed 0.5 ms step, split at 1.3 s) agrees with one whole run to 1e-9. With the snapshot off it gives 0.99260 against 1.00027.
- **Python blocks:** their held output carries over; their own variables cannot, and the case's notes say so.
- **Operating points** still hold only continuous states, so a case started from one notes that discrete blocks start again.

### 2026-12-29: 0.9.9 (run manifests)
- **One owner:** `manifest::of` serves the window, the CLI, the request, Python and studies. As decided, no file is written beside CSV exports; the manifest is saved on request (button, `--manifest`) and goes into studies' summary.json, so into bundles and reports as well.
- **Live changes:** `live_set` pushes the changed names and values to `Control.swap_notes`, and the runner records them, with the time, when the swap takes effect.
- **Python versions:** `python_info()` runs the Python blocks' interpreter once per process (at most 20 s), and only for models with Python, so a plain run starts no Python.
- Tests: `manifest::tests::a_run_records_what_it_used`, `cli::run_writes_a_manifest`, the Python RunReport test, UI check 13i.

### 2026-12-29: 0.9.10 (licences beyond Rust)
- **Found:** the runtime carries more than numpy, scipy and control. python-control loads **matplotlib** on import (a PSF-style licence), and matplotlib brings Pillow (MIT-CMU), contourpy, kiwisolver, cycler, dateutil, fonttools, pyparsing, packaging and tzdata, all permissive. **NumPy and SciPy do carry libgfortran and libquadmath** (GPL-3.0 with the GCC Runtime Library Exception) beside OpenBLAS, seen in the Linux wheels; the release job checks the Windows runtime itself.
- **Decision applied:** matplotlib joins the bundled-Python exception the user accepted (it is part of the runtime, needed by python-control). MIT-CMU counts as allowed, being an MIT variant. The npm packages are all MIT or BSD, except the IBM Plex fonts under the OFL, which NOTICE already listed.
- Tests: `py/tests/test_licences.py` (expressions, METADATA reading, npm all allowed); CI runs the script.

### 2026-12-29: 0.9.10 release fix, and 0.9.11 (loose ends)
- **0.9.10's first release run failed** in the new licence step on Windows: the pattern `*LICEN*` also matched NumPy's `licenses` folder, which was then read as a file. Fixed to read files only (commit aaea2df, no version change). The re-run published 0.9.10, with the licence check passing on the real Windows runtime.
- **The real-app check found a real bug:** the Live Tuning panel decided "running" from `out().running`, which a run never refreshes. So moving a slider during a run sent nothing, and the panel kept saying "run the model". It now uses the store's `running()`. Seen in the app afterwards: moving the Ts slider of the digital DC motor during a run is refused ("would change the rate of 'Discrete PID' (every 5 ms → every 8.92 ms)"). UI check 13k was seen failing without the fix.
- **Networks failing mid-run:** with states, a NaN source used to show only "the step became too small". The network now keeps its last trial failure (`hint`), and `run_x` reports it when the solver gives up. Test: `api::tests::a_network_failing_during_a_run_says_where`.
- **Units:** `units::clashes` flags only certain clashes. A formula that is a plain number with a unit (Kt = 1.5*pp*0.4 in N·m/A) is not flagged. Test: every one of the 37 examples is free of clashes, and planted clashes are found.

### 2026-12-29: 0.9.12 (the verification record)
- **The record** for the review's fixes and phase 2 is written: 206 Rust tests (193 engine, 10 command line, 3 shell) and 31 Python tests, every release's installed smoke test at 11 ok, and five bugs found while checking.
- **Next, in 0.9.x:** the Schema ↔ Sim exchange (0.9.13 on), then the first process slice, each with its own plan and questions first. Both need the user's answers before building. The exchange also needs Datum Schema added to the session (`add_repo`).

### 2026-12-29: the Schema ↔ Sim exchange plan (`docs/PLAN-0.9.13.md`)
- Released 0.9.10 (after the Windows licence-step fix), 0.9.11 and 0.9.12: CI green and installed smoke 11 ok for each.
- Read Datum Schema 0.12.3 (a read-only clone, nothing changed there). All four review findings still hold: `links.rs::to_sim` reads roles with `tags::split`, invents tags and typical values, and writes a `.dsim` with no project id or hash; items and lines have no stable ids.
- The plan: a `.dplant` plant snapshot written by Schema (only what the drawing says; unknowns marked as unknown); Sim builds a draft model from it in a preview, and the draft never runs on its own; results go back as a `.dproposal` for review, marked stale against a newer snapshot. Five questions are open; **nothing is built until they are answered.**

### 2026-12-29: 0.9.13 (the plant snapshot contract)
- **Answers (the user):** all five recommendations in `PLAN-0.9.13.md`. Schema's changes are made in Schema's own chat from `docs/exchange/HANDOFF-SCHEMA.md`. The `.dplant` snapshot replaces Schema writing whole models. A loop with an unknown action opens as a draft that cannot run. Loops come first. The contract lives in this repository.
- **Decisions:**
  - The hash is taken of Sim's own canonical form (keys sorted, compact). `serde_json` cannot be trusted for key order, because schemars turns on `preserve_order` in the shell's build.
  - Python's `json.dumps(sort_keys)` gives the same bytes for the fixtures: integers stay integers, and the fixtures avoid exponents.
  - Unknown means `null` or absent; `Loop::unknown` lists what a model would need.
- Tests: `plant::tests::the_shared_files_read_as_described`, `cli::plant_snapshots_are_checked`.

### 2026-12-29: 0.9.14 (snapshots open as draft models)
- **Signs from the plant, never guessed.** `Act` is 1 (reverse) or −1 (direct) and multiplies the error. A level loop's valve sits on the inlet (+) or the outlet (−) side of the tank balance.
  - Drafts of every fixture loop settle at the set point: 730 (direct, outlet) and 740 (reverse, inlet) both do.
  - A combination that would run away (outlet with reverse, or inlet with direct) is said in the notes.
  - An unknown position is assumed to be the inlet, and the notes say so.
- **An unknown action leaves `Act` empty.** Check then says "Variable Act has no value yet: controller action, not on the P&ID: set 1 (reverse) or −1 (direct)". Seen in the real app, along with the preview of `unknowns.dplant` and the draft's diagram.
- **Assumed values** (Kp, Ti, Kproc, the lags, Qother) are listed as warnings while they keep their drafted value; changing one drops its warning. SP and Act are not listed as assumed.
- Tests: `plant::draft_tests::drafts_follow_the_plant`, `api::tests::a_plant_loop_opens_as_a_draft`, UI checks 13d2 (preview, Create Draft with the same file, refusal list).
- Not yet: a new snapshot of the same plant compared with the draft (0.9.15).

### 2026-12-29: 0.9.15 (a later snapshot of the same plant)
- **Shown before anything changes:** with a draft open, Plant Loop on a snapshot of the same project lists that loop's changes (action, valve side, fail position, tags, roles, ranges, instruments added or removed). The loop is matched by `uid`, so a re-tagged loop is still recognised. Update Draft applies them as one edit that Undo reverses.
- **Kept:** every variable except Act; Act changes only when the plant's action changes. If the plant stops giving an action, Act keeps its value and the note says to check it.
- Seen in the real app: revision 3 → 4 of `level-prefixed` listed five changes, and the update renamed the controller, set Act = 1 and moved the valve to the inlet.
- Tests: `plant::update_tests::a_later_snapshot_updates_the_draft` (the updated loop still settles at its set point, and a tuned Kp is kept), UI checks for the change list and Update Draft.

### 2026-12-29: 0.9.16 (proposals back to Schema)
- **A proposal is for review only.** It is tied to the snapshot (project, revision, hash) and to the controller's object `uid`. It is stale against any other snapshot. `basis` says which process values were still typical, so a reviewer knows what the tuning rests on.
- **An action is proposed only when the P&ID lacked it.** If Act is not set, proposing is refused with the reason.
- Seen in the real app: a draft of FIC-101, then Propose to Schema, saved a `.dproposal` whose hash verified with the Python canonical form.
- Tests:
  - `proposal::tests::proposals_go_back_for_review`;
  - `api::tests::a_plant_loop_opens_as_a_draft` (now also proposes);
  - `cli::plant_snapshots_are_checked` (a model without a plant link is refused);
  - Python `test_plant_draft_and_proposal`;
  - a UI check for Propose to Schema.
- **The exchange's Sim side (0.9.13–0.9.16) is done.** Schema's side is in `docs/exchange/HANDOFF-SCHEMA.md`, for Schema's own chat. Next in 0.9.x: the process slice, with its own plan and questions first.

### 2026-12-29: the process slice plan (`docs/PLAN-0.9.17.md`)
- 0.9.13–0.9.16 released: CI green, installed smoke 11 ok each.
- The plan:
  - a new "Process liquid" physical domain on the existing network engine (absolute pressure, volume flow, shown in bar and m³/h), separate from the oil hydraulics;
  - 0.9.17 boundary and open vessel; 0.9.18 control valve, manual valve and pipe; 0.9.19 centrifugal pump and check valve; 0.9.20 transmitters, two examples and the verification record;
  - each part checked against the review's closed forms (B01, B02, B04, B05, B06, B08, B10) and a mass audit.
- Five questions are open. **Nothing is built until they are answered.**

