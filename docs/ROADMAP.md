# Datum Sim: roadmap

First written 2026-11-07 (coverage: `docs/COVERAGE.md`); **rewritten 2026-11-15 at 0.5.1** after the user's review, and **reordered 2026-12-10 at 0.6.10** after the user's technical study of 0.6.9 (correctness first, then drive studies; §7), and **grown 2026-12-11 at 0.7.8** to every module up to 1.0 (§7b, `docs/PLAN-roadmap.md`):
- the motto (§2.6);
- a new scripting stage (S);
- a new ease-of-use stage (U);
- the later stages renumbered.

## 1. Where we are (0.8.0)

- **Done:** the basics; control design (0.3.0); drives in depth (0.4.0); robotics (0.5.0); physical parts (0.6.0); scripting (0.7.0); flight (0.8.0), with the correctness patch of the depth study (0.7.9).
- **180 blocks** in 18 groups (135 checked against known answers), **5 solvers**, **37 examples**.
- **Strong:** a first result in minutes; motors and drives; control design; robot arms; a light aircraft with an autopilot; Python built in; public verification.
- **Gaps** (`docs/PLAN-roadmap.md` §2): core blocks (logic, conditional subsystems, matrices), state machines, signal processing, estimation, exchange (FMI), power, vehicles, general multibody, fluids, studies, speed, openness, Linux and macOS, a signed installer.

## 2. How we plan

1. **Small numbered steps, no jumps.** Each patch is one focused piece that works on its own and reaches users through the updater, with its tests. A minor number (0.6.0, 0.7.0 …) closes a stage and brings its verification record.
2. **No race to 1.0.** 1.0 means "validated and documented for everyday professional use": the verification record across the app and the signed installer come at 1.0, after every module (the user, 2026-12-11).
3. **Fixes take the next number;** planned items move down one. The order stays; the numbers are labels.
4. **One phase at a time** (from 0.8.1, the user 2026-12-13): a phase is one stage, its plan and questions answered first, then every release of it built and published in a row; the user checks the phase at its end (§3, "How a phase works").
5. **House rules every step:**
   - engine logic in `crates/core`, tested against known answers;
   - a UI check for everything visible, and a real-app check;
   - CHANGELOG, site.json and MEMORY kept true.
6. **The motto:** *Draw a dynamic system, run it and trust the result: free, open, and no coding needed.*
   - Everything can be done with the mouse. Python is there for those who want it, never required.
   - Built the Datum way from free, open parts. We copy no one and replace no one; we work beside other tools.
   - Every block is checked against a known answer, in public.
   - MIT licence: free for students, teachers, small firms and companies alike.
   - Production code generation, hardware in the loop and certification are **out of scope**.

## 3. The stages

| Stage or phase | Versions | What | Status |
| --- | --- | --- | --- |
| Basics | 0.1.0 → 0.2.1 | Editor, solvers, scopes, motors, masks, command line and Python API | ✅ |
| A | 0.2.2 → 0.3.0 | Control design: analysis points, linearisation, Nyquist, root locus, trim, PID and drive tuning, live tuning, buses, algebraic loops | ✅ |
| B | 0.3.1 → 0.4.0 | Drives in depth: FFT/THD, SVPWM, dead time, losses, thermal, saturation, nameplate, robot arm module | ✅ |
| R | 0.4.1 → 0.5.0 | Robotics: any arm, URDF, 3D view, IK, controllers, gripper, scheduler, pick and place | ✅ |
| C | 0.5.1 → 0.6.0 | Physical parts: rotational, translational, electrical, thermal, motors on ports, hydraulics, examples | ✅ |
| U1 | 0.6.1 | **Easy to find your way, first step**: tabs in working order, one home per tool, Modules by area, the library in families, examples by topic, Where Is…? | ✅ |
| S | 0.6.2 → 0.7.0 | Scripting, the Datum way | ✅ |
| U2 | 0.6.6 → 0.6.7 | **A professional look**: coloured icons, the window's frame, the home page (asked for between 0.6.5 and 0.6.6) | ✅ |
| **FL** | 0.7.1 → 0.8.0 | **Flight**: a light aircraft in six degrees of freedom, built from reusable blocks; trim, flight modes, autopilot, a mission, a 3D view | ✅ |
| **1** | 0.8.1 → 0.9.0 | **Drive studies**: study files, checks, baselines, provenance and a bundle, the Studies page, a report, three example studies; fixes from an outside review (0.8.8–0.8.10) | ✅ |
| **2** | 0.9.1 → 0.10.0 | **Diagnostics**: event timeline, rate overlay, network residuals, events, discrete linearisation, Python reliability, reference cases | **in progress** |
| 3 | 0.10.1 → 0.11.0 | **The bridge**: FMU import, physical ports across subsystems | then |
| 4 | 0.11.1 → 0.12.0 | **Easy to find your way** | then |
| 5 | 0.12.1 → 0.13.0 | **Core blocks**: logic, conditional and iterated subsystems, matrices, n-D tables, signal editor, dashboard controls | then |
| 6 | 0.13.1 → 0.14.0 | **Logic**: state machines, truth tables, flow charts | later |
| 7 | 0.14.1 → 0.15.0 | **Signal processing** module | later |
| 8 | 0.15.1 → 0.16.0 | **Control and estimation** module | later |
| 9 | 0.16.1 → 0.17.0 | **Exchange**: FMU export, MAT/HDF5 and .mat, SSP, Modelica | later |
| 10 | 0.17.1 → 0.18.0 | **Power and energy** module | later |
| 11 | 0.18.1 → 0.19.0 | **Vehicle** module | later |
| 12 | 0.19.1 → 0.20.0 | **Multibody**, mobile robots and drones | later |
| 13 | 0.20.1 → 0.21.0 | **Fluids and thermal** module | later |
| 14 | 0.21.1 → 0.22.0 | **Studies**: Monte Carlo, sensitivity, optimisation, fitting, reports | later |
| 15 | 0.22.1 → 0.23.0 | **Speed and scale** | later |
| 16 | 0.23.1 → 0.24.0 | **Open up**: custom parts, shared libraries, Linux and macOS | later |
| **1.0** | after 0.24 | Verification across the app, a benchmark suite, a user guide, a signed installer | far |

### Stage C: physical parts (0.5.1 → 0.6.0)
Draw parts as they are built; the app writes the equations. Plan: `docs/PLAN-0.6.md` (agreed with the defaults).

| Release | What it adds |
| --- | --- |
| 0.5.1 ✅ | The network engine; physical ports and connections in the editor; **rotational** parts |
| 0.5.2 ✅ | **Translational** parts; rack and pinion, lead screw |
| 0.5.3 ✅ | **Electrical** parts with ideal switches and diodes |
| 0.5.4 ✅ | **Thermal** parts and heat ports |
| 0.5.5 ✅ | **Motors on ports** (DC, PMSM) and robot joints with rotational ports |
| 0.5.6 ✅ | **Hydraulics** |
| 0.5.7 ✅ | **Examples**: H-bridge motor and gearbox, buck converter, motor heating, hydraulic press, robot joint |
| **0.6.0** ✅ | **Milestone**: verification record (`docs/verification/2026-11-15-physical.md`), docs |

### 0.6.1: easy to find your way, first step (2026-11-15)
The user asked for one small update on ease of use before scripting. Done:
- tabs in working order, Model · Simulate · Analyze · Results · Modules · View · Help, each kind of tool with one home (the Control tab's tools joined Analyze; Live Tuning went to Simulate; scopes, results and export to Results; the Python engine buttons to Help);
- Modules by area (motors and drives, robotics with four menus, physical parts by domain);
- the library in four families with remembered folding;
- examples by topic (menu and File page chips);
- Help › Where Is…? and Tell Me finding everyday tasks and lighting up their button;
- quieter planned features.

### A professional look (0.6.6 → 0.6.7)
The user, 2026-12-10: make the window as professional as Datum Mesh, Pipe and Flow, colour every icon, and give the home page Datum Plot's richness. Built against approved mock-ups. Plan: `docs/PLAN-look.md`.

| Release | What it adds |
| --- | --- |
| 0.6.6 ✅ | **Coloured icons**, a plain left rail, the **browser** (Model, Library, Results), the bar above the diagram with the model's state, **one panel** under the diagram with tabs, the **Inspector on selection**, the model's facts in the title bar |
| 0.6.7 ✅ | **The home page**: New tiles with drawn pictures and five new starter models (control loop, motor drive, circuit, mechanism, robot arm), recent models with pictures of their results, examples by topic with their results, the version card |
| 0.6.8 ✅ | The File sidebar's icons are the family's line icons, as in Datum Plot (the user's report on 0.6.7) |

### Stage S: scripting, the Datum way (0.6.2 → 0.7.0)
Python for those who want it, inside the window, on the Python already bundled. Plan: `docs/PLAN-script.md`.

| Release | What it adds |
| --- | --- |
| 0.6.2 ✅ | **Python console** in the window: the open model is ready to use (`model.vars`, `model.run()`, results as arrays); control commands (`tf`, `step`, `bode`, `lqr`) |
| 0.6.3 ✅ | **Script editor** and **setup scripts** saved with the model, run before every simulation |
| 0.6.4 ✅ | **Build models from code**: add blocks and wires from Python; scripting examples |
| 0.6.5 ✅ | **Python block**: a block whose behaviour is a Python function |
| 0.6.9 ✅ | **Import parameter files (.m)**: plain assignments become model variables (read, never run) |
| 0.6.10 ✅ | **The import made exact** (the study's P0): values not formulas, `.*` element-wise, nothing read inside control-flow blocks, unit or note changes count, a preview before anything changes |
| 0.6.11 ✅ | **Setup parity** (the study's P0): one prepare step for Run, sweeps, analyses, the command line and Python; the command line uses the installed app's Python or stops with a clear error; each run records the values it used |
| 0.6.12 ✅ | **README and support matrix** generated from the source: shipped, verified, validated, planned |
| **0.7.0** ✅ | **Milestone**: the scripting verification record (`docs/verification/2026-12-11-scripting.md`), a smoke test of the installed app through the real bridge (`datum-sim --smoke`, run by the release workflow before publishing), docs |

### Stage FL: flight (0.7.1 → 0.8.0)
The user, 2026-12-11: a complicated airplane example module to show what the app can do; before drive studies; a light plane; invented data; reusable blocks; the 3D view last. Plan: `docs/PLAN-flight.md`.

| Release | What it adds |
| --- | --- |
| 0.7.1 ✅ | **Cross Product**, **Matrix Product**, **Band-Limited Noise**; a known-answer test for the 2-D lookup table |
| 0.7.2 ✅ | **Rigid Body 6DOF**, **Atmosphere**, **Gravity**; the Flight group in Modules |
| 0.7.3 ✅ | **Air Data**, **Aerodynamics**, **Propeller**, **Actuator**; the invented Datum Trainer; the **Glide** example |
| 0.7.4 ✅ | Aircraft **trim** (level, climb, turn), linearisation, the **flight modes** table; the **Trimmed cruise and modes** example |
| 0.7.5 ✅ | **Wind** and gusts, **sensors**, the **Autopilot** and **Aircraft** subsystems; the **Autopilot** example |
| 0.7.6 ✅ | The **Mission** example: waypoints from a setup script, sweeps of mass and centre of gravity, export to Datum Plot, a home-page tile |
| 0.7.7 ✅ | The **aircraft 3D view** |
| 0.7.8 ✅ | **The road to 1.0**: a study of what block-diagram simulators offer, and this roadmap grown to fifteen more stages (`docs/PLAN-roadmap.md`) |
| 0.7.9 ✅ | **Correctness patch** (the depth study of 0.7.7, `docs/PLAN-0.8.md`): parameter files read `^` `/` `'` and ranges as the file means them, and Octave files; an **event resolution** so a narrow pulse is never missed; linear results state their basis |
| **0.8.0** ✅ | **Milestone**: the flight verification record (`docs/verification/2026-12-13-flight.md`) with its limits (invented data, the validity range), help, docs; the release smoke test also runs a flight example |

### How a phase works (the user, 2026-12-13)
"Instead of going one by one, let's work in phases": a phase is one stage, several releases built and published one after another without stopping, and the user checks the whole phase afterwards (often the next day).
1. **Before a phase:** its plan (`docs/PLAN-….md`) with every question and a default. The user answers once ("go" takes the defaults).
2. **During a phase:** each release is built, checked (every check in CLAUDE.md, a real-app look where visible) and published through the updater in order, with no stop between them. A fix the user asks for mid-phase takes the next number.
3. **The phase ends** with its milestone (x.y.0, a verification record) and a short summary: what shipped, what each release adds, what to look at first, what was not verified.
4. **Stop early only** for a decision that is the user's (a question the plan did not foresee) or a failure that cannot be fixed inside the phase; then the phase pauses with a note of where it stands.

### Phase 1: drive studies (0.8.1 → 0.8.7)
The depth study's first workflow (`docs/PLAN-0.8.md` §3), planned in `docs/PLAN-study.md`.

| Release | What it adds |
| --- | --- |
| 0.8.1 | **Study files and the command line**: a study file (model, cases with overrides, initial conditions, stop time and input files), `datum-sim-cli study`, the same through the Python API |
| 0.8.2 | **Checks** on signals: peak, minimum, final value, RMS, settling time, overshoot, crossing time and event order, each pass/fail with the signal, time, limit, value and unit; a machine-readable summary and an exit code for CI |
| 0.8.3 | **Baselines**: compare a run with a saved one within tolerances, the alignment and interpolation kept with the baseline, the first point out of tolerance |
| 0.8.4 | **Provenance and the bundle**: each input marked measured, specified, fitted, assumed or default with its source; one file with the model, cases, inputs (hashed), versions, results and checks that reruns anywhere |
| 0.8.5 | **The Studies page** in the window: the case table, Run all, a pass/fail grid, open a run at its first failure, the tolerance envelope on the scopes |
| 0.8.6 | **The report** (printable); the first studies: a PMSM drive with a flexible shaft and load (average and switched inverter from one set of parameters), an induction motor start, an inverter heating up |
| 0.8.7 | **Close of the phase**: verification record; a rerun from the bundle on the installed app |

0.9.0 comes after the user has checked 0.8.1–0.8.7; fixes found in the check ship as 0.8.x first.

**Fixes before 0.9.0** (an outside review of 0.8.7, the user 2026-12-28: fixes first):

| Release | What it fixes |
| --- | --- |
| 0.8.8 ✅ | **No invalid result looks good**: a logged signal that is not a finite number stops the run with its name and time; a physical network with no solution at an accepted step stops the run; the network solver also checks its equations are met; past the log's limit the run keeps its true end time and checks on the cut-off log are not judged |
| 0.8.9 ✅ | **Trust and control**: a model from elsewhere runs no Python (setup script, Python blocks) until you trust it; Python blocks get a time limit and Stop ends them; To File writes only inside the model's folder |
| 0.8.10 ✅ | **No silent repairs**: an unknown solver or a bad run setting is an error, not quietly replaced |


### Phase 2: diagnostics (0.9.1 → 0.10.0)
Plan: `docs/PLAN-0.9.md` (built overnight with its defaults, the user 2026-12-28).

| Release | What it adds |
| --- | --- |
| 0.9.0 ✅ | Phase 1 closed; the phase 2 plan |
| 0.9.1 ✅ | The **run report**: step, rejection and event counts; an **event timeline** with block paths and times |
| 0.9.2 ✅ | **Rates and sizes on the diagram**; Issues that select the block |
| 0.9.3 ✅ | **Physical networks**: named, scaled residuals and the failing equation; conflicting initial conditions reported; per-signal loop tolerances |
| 0.9.4 ✅ | **Events**: tangent, simultaneous and short events found; safer live tuning |
| 0.9.5 ✅ | **Discrete linearisation** at one sample rate (z-domain), next to the continuous one |
| 0.9.6 ✅ | **Python reliability**: a staged runtime install; a Python block cache keyed by its inputs |
| 0.9.7 ✅ | **Reference cases** published with data and scripts |
| 0.9.8 ✅ | Whole-state snapshots for chained study cases (SIM-10) |
| 0.9.9 ✅ | Run manifests (SIM-16) |
| 0.9.10 ✅ | Licences beyond Rust: npm and the bundled Python checked in CI and the release job |
| 0.9.11 ✅ | Loose ends: live tuning while running (a real bug), networks failing mid-run named, unit clashes in Model Check |
| 0.9.12 ✅ | The phase's verification record (docs/verification/2026-12-29-diagnostics.md) |
| 0.9.13 ✅ | The plant snapshot contract (docs/exchange): Sim reads and checks `.dplant` files; the hand-over to Datum Schema |
| 0.9.14 ✅ | Model › Plant Loop: a snapshot's preview and a draft model of one loop, signs from the plant, assumptions listed, an unknown action holds the run |
| 0.9.15 ✅ | A later snapshot of the same plant: its changes listed, and Update Draft keeps tuned values |
| 0.9.16 ✅ | Proposals back to Schema (`.dproposal`): tuning and a missing action, tied to the controller's object and the snapshot, for review only |
| 0.9.17 → | The first process slice (its own plan and questions first) (`docs/PLAN-0.9.8.md`): whole-state snapshots, run manifests, licences beyond Rust, loose ends, the phase record; numbered 0.9.x until the user moves on (the user, 2026-12-29) |
| **0.10.0** | When the user says so |

### Phase 3: the bridge (0.10.1 → 0.11.0)
| Release | What it adds |
| --- | --- |
| 0.10.1 | **FMU import**, FMI 2.0 co-simulation: typed variables, communication step, parameters, bounded failures |
| 0.10.2 | FMU import checked against the reference FMUs: initialisation, reset, sampled discontinuities, step refinement |
| 0.10.3 | **Physical ports across subsystems** (the same conserved flows before and after grouping) |
| **0.11.0** | **Milestone** |

### Phase 4: easy to find your way (0.11.1 → 0.12.0)
The user, 2026-11-15: "the interface is okay, but navigating between the tools and understanding where to go is very difficult." Its plan (`docs/PLAN-ease.md`) is written from a walk through the app. Possible pieces: a start page by task; a map of the tools; guided first steps; a ribbon that follows the selection; clearer names; tutorials for teaching.

### Phase 5: core blocks (0.12.1 → 0.13.0)
| Release | What it adds |
| --- | --- |
| 0.12.1 | **Logic and comparison** blocks (AND, OR, NOT, XOR, relational, compare to constant, interval test, bit operations, edge detection, counters) |
| 0.12.2 | **Enabled and triggered subsystems**, with held or reset outputs |
| 0.12.3 | **Iterator subsystems** (for, while) and **data stores** |
| 0.12.4 | **Matrix signals** through the maths blocks, and **n-D lookup tables** |
| 0.12.5 | A **signal editor**, variable transport delay |
| 0.12.6 | **Dashboard controls** on the diagram: knobs, sliders, switches, lamps and gauges |
| **0.13.0** | **Milestone** |

### Phase 6: logic (0.13.1 → 0.14.0)
| Release | What it adds |
| --- | --- |
| 0.13.1 | **State machines**: states, transitions with conditions, entry, during and exit actions |
| 0.13.2 | Hierarchy, parallel states and history; events between charts |
| 0.13.3 | **Truth tables** and **flow charts** |
| 0.13.4 | Charts **animated** while the model runs |
| **0.14.0** | **Milestone**, with examples (a battery charger, a gearbox shift schedule, a machine's modes) |

### Phase 7: signal processing module (0.14.1 → 0.15.0)
| Release | What it adds |
| --- | --- |
| 0.14.1 | A **spectrum analyser**; FFT and power-spectrum blocks with windows |
| 0.14.2 | A **filter designer** (FIR; Butterworth, Chebyshev and elliptic IIR) |
| 0.14.3 | **Frames and buffers**; **multirate** |
| 0.14.4 | Statistics, correlation, envelope and RMS blocks |
| 0.14.5 | Examples: vibration analysis, sensor filtering, an audio equaliser |
| **0.15.0** | **Milestone** |

### Phase 8: control and estimation module (0.15.1 → 0.16.0)
| Release | What it adds |
| --- | --- |
| 0.15.1 | **Frequency response from a simulation** |
| 0.15.2 | **Kalman filters** (linear, extended, unscented) and **observers** |
| 0.15.3 | **LQR/LQG**, **MIMO** analysis, discretisation |
| 0.15.4 | **Model predictive control** |
| 0.15.5 | **System identification** from measured data |
| 0.15.6 | **Gain scheduling** and uncertain parameters |
| **0.16.0** | **Milestone** |

### Phase 9: exchange (0.16.1 → 0.17.0)
| Release | What it adds |
| --- | --- |
| 0.16.1 | **FMU export** |
| 0.16.2 | Results as **MAT and HDF5**; **.mat files read into model variables** |
| 0.16.3 | **SSP** import and export |
| 0.16.4 | **Modelica models** through an external compiler (if one with a fitting licence is installed) |
| **0.17.0** | **Milestone** |

### Phase 10: power and energy module (0.17.1 → 0.18.0)
| Release | What it adds |
| --- | --- |
| 0.17.1 | **Batteries**: cells (equivalent circuit, state of charge, heat, ageing) and packs |
| 0.17.2 | **Device-level switches** with losses |
| 0.17.3 | **Three-phase grids**: sources, lines, transformers, loads, breakers and faults |
| 0.17.4 | **Grid-tied inverters**: PLL, power and RMS measurement |
| 0.17.5 | **Renewables**: PV with MPPT, a wind turbine |
| 0.17.6 | **Magnetics** |
| **0.18.0** | **Milestone** |

### Phase 11: vehicle module (0.18.1 → 0.19.0)
| Release | What it adds |
| --- | --- |
| 0.18.1 | **Longitudinal vehicle** and **drive cycles** |
| 0.18.2 | **Drivelines**: clutch, gearbox, differential, shafts |
| 0.18.3 | **Tyres** and handling |
| 0.18.4 | **Driver model**; engine and machine maps |
| 0.18.5 | **Electric and hybrid** reference vehicles |
| **0.19.0** | **Milestone** |

### Phase 12: multibody, mobile robots and drones (0.19.1 → 0.20.0)
| Release | What it adds |
| --- | --- |
| 0.19.1 | **3-D bodies and joints** for any mechanism |
| 0.19.2 | **Contact and friction**; shapes from STL |
| 0.19.3 | A general **3D view** |
| 0.19.4 | A **quadrotor drone** |
| 0.19.5 | **Mobile robots**; **arc tool paths** for arms |
| **0.20.0** | **Milestone** |

### Phase 13: fluids and thermal module (0.20.1 → 0.21.0)
| Release | What it adds |
| --- | --- |
| 0.20.1 | More **hydraulics** |
| 0.20.2 | **Thermal liquids**: cooling loops |
| 0.20.3 | **Gases and pneumatics** |
| 0.20.4 | **Moist air**, rooms, **heat exchangers** |
| 0.20.5 | Examples |
| **0.21.0** | **Milestone** |

### Phase 14: studies (0.21.1 → 0.22.0)
| Release | What it adds |
| --- | --- |
| 0.21.1 | **Monte Carlo**, **sensitivity**, design of experiments, in parallel |
| 0.21.2 | **Optimisation** |
| 0.21.3 | **Parameter fitting** to measured data |
| 0.21.4 | **Report builder** |
| **0.22.0** | **Milestone** |

### Phase 15: speed and scale (0.22.1 → 0.23.0)
| Release | What it adds |
| --- | --- |
| 0.22.1 | **Faster runs** (a compiled mode); results streamed, with output policies (the depth study's memory note) |
| 0.22.2 | **Model references** and **linked libraries** |
| 0.22.3 | **Variants**; a **model diff** that tells a moved block from a changed connection |
| 0.22.4 | **Shared parameter sets** |
| **0.23.0** | **Milestone** |

### Phase 16: open up (0.23.1 → 0.24.0)
| Release | What it adds |
| --- | --- |
| 0.23.1 | **Custom physical parts** written as equations |
| 0.23.2 | **Shared block libraries** |
| 0.23.3 | **Linux and macOS installers** |
| 0.23.4 | **Contributor guide** |
| **0.24.0** | **Milestone** |

### Later, not yet placed
Spacecraft orbit and attitude; communications (modulation, channels, error rates); discrete events and queues; neural-network blocks from standard model files; teaching courseware; a results viewer in the browser; the hardware bench with the planned Datum bench app.

### 1.0
**1.0 means validated and documented for everyday professional use.** It comes after every stage above:
- a verification record covering the whole app, and a **public benchmark suite**;
- a **complete user guide**;
- a **signed installer**.

## 4. What is not planned
Production code generation, hardware in the loop and real-time targets, certification kits, fixed-point data types, and requirements management.

## 5. Size and pace
- Each patch is one focused piece. If one turns out larger, it is split rather than shipped late.
- Stage S has 5 patches plus its milestone. Stage U is sized by its plan.

## 6. Decisions (2026-11-15)
The user agreed:
- the motto (§2.6);
- the scripting stage, built the Datum way from free, open parts (Python), with `.m` parameter-file import as its last, optional item;
- the order: finish stage C, then S, then U;
- Linux and macOS later;
- the bundled Python stays as it is (`docs/PLAN-script.md` §3).

## 7c. Decisions (2026-12-13, phases)
- The user agreed every default of `docs/PLAN-0.8.md` §4: diagnostics and the FMU bridge come before ease of use; the first drive study is a PMSM.
- **Work in phases** (§3, "How a phase works"): the stages after flight are renumbered as phases 1 to 16 in the combined order of PLAN-0.8 §3; 1.0 follows phase 16.

## 7b. Decisions (2026-12-11, the road to 1.0)
The user asked for a deep look at what other block-diagram tools and their add-on modules offer, and a bigger roadmap. The named study went to the user in the chat; `docs/PLAN-roadmap.md` holds the generic result. Agreed with the request:
- the verification record across the app and the signed installer **move to 1.0**, after every gap is filled;
- 0.7.8 is the roadmap update; the flight milestone stays 0.8.0;
- field-specific stages are **modules** on the Modules tab;
- the order in PLAN-roadmap §3 applies until the user answers its questions (§5).

## 7a. Decisions (2026-12-11)
The user asked for a flight stage before drive studies (`docs/PLAN-flight.md` §1): a light plane, invented data, reusable blocks, the 3D view last, extras as needed. Drive studies and every later stage moved down one minor number.

## 7. Decisions (2026-12-10, after the technical study of 0.6.9)
The user agreed:
- the import fix ships at once as 0.6.10;
- setup scripts on the command line use the installed app's Python if found, else stop with a clear error;
- drive studies come before stage U;
- no measured equipment data is available yet;
- the study stays out of the repository, and **no commercial product is named anywhere in the repository**, internal files included (`docs/COMPARISON.md` became `docs/COVERAGE.md`).
