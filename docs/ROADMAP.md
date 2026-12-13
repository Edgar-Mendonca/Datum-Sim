# Datum Sim: roadmap

First written 2026-11-07 (coverage: `docs/COVERAGE.md`); **rewritten 2026-11-15 at 0.5.1** after the user's review, and **reordered 2026-12-10 at 0.6.10** after the user's technical study of 0.6.9 (correctness first, then drive studies; §7), and **grown 2026-12-11 at 0.7.8** to every module up to 1.0 (§7b, `docs/PLAN-roadmap.md`):
- the motto (§2.6);
- a new scripting stage (S);
- a new ease-of-use stage (U);
- the later stages renumbered.

## 1. Where we are (0.7.8)

- **Done:** the basics; control design (0.3.0); drives in depth (0.4.0); robotics (0.5.0); physical parts (0.6.0); scripting (0.7.0); flight up to the 3D view (0.7.7).
- **180 blocks** in 18 groups (135 checked against known answers), **5 solvers**, **36 examples**.
- **Strong:** a first result in minutes; motors and drives; control design; robot arms; a light aircraft with an autopilot; Python built in; public verification.
- **Gaps** (`docs/PLAN-roadmap.md` §2): core blocks (logic, conditional subsystems, matrices), state machines, signal processing, estimation, exchange (FMI), power, vehicles, general multibody, fluids, studies, speed, openness, Linux and macOS, a signed installer.

## 2. How we plan

1. **Small numbered steps, no jumps.** Each patch is one focused piece that works on its own and reaches users through the updater, with its tests. A minor number (0.6.0, 0.7.0 …) closes a stage and brings its verification record.
2. **No race to 1.0.** 1.0 means "validated and documented for everyday professional use": the verification record across the app and the signed installer come at 1.0, after every module (the user, 2026-12-11).
3. **Fixes take the next number;** planned items move down one. The order stays; the numbers are labels.
4. **One stage at a time,** each with a short plan and questions first. The user's answers decide the details.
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

| Stage | Versions | What | Status |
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
| **DS** | 0.8.1 → 0.9.0 | **Drive studies**: cases, checks, provenance, comparison, a report another engineer can rerun | **next** |
| U | 0.9.1 → 0.10.0 | **Easy to find your way** | then |
| K | 0.10.1 → 0.11.0 | **Core blocks complete**: logic, conditional and iterated subsystems, matrices, n-D tables, signal editor, dashboard controls | then |
| L | 0.11.1 → 0.12.0 | **Logic**: state machines, truth tables, flow charts | then |
| V | 0.12.1 → 0.13.0 | Diagnostics and reference cases | then |
| SP | 0.13.1 → 0.14.0 | **Signal processing** module | later |
| CE | 0.14.1 → 0.15.0 | **Control and estimation** module | later |
| D | 0.15.1 → 0.16.0 | Exchange: FMI, SSP, MAT/HDF5, Modelica | later |
| P | 0.16.1 → 0.17.0 | **Power and energy** module | later |
| VE | 0.17.1 → 0.18.0 | **Vehicle** module | later |
| M | 0.18.1 → 0.19.0 | **Multibody**, mobile robots and drones | later |
| FT | 0.19.1 → 0.20.0 | **Fluids and thermal** module | later |
| E | 0.20.1 → 0.21.0 | Studies: Monte Carlo, sensitivity, optimisation, fitting, reports | later |
| F | 0.21.1 → 0.22.0 | Speed and scale | later |
| X | 0.22.1 → 0.23.0 | Open up: custom parts, shared libraries, Linux and macOS | later |
| **1.0** | after 0.23 | Verification across the app, a benchmark suite, a user guide, a signed installer | far |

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

### Drive studies (0.8.1 → 0.9.0)
The user's technical study of 0.6.9 (2026-12-10): the opportunity is reproducible drive and equipment studies with evidence attached to every run. A plan with questions comes first (`docs/PLAN-study.md`). Pieces, to be decided there:
- a **case table** (time, command, disturbance, overrides, initial conditions, expected ranges) that drives the window, the command line and Python alike;
- **checks** on signals with pass/fail, each failure giving the signal, the time or interval, the limit and the value;
- **provenance**: each input marked measured, assumed, fitted or default, with its source;
- **comparison** of a candidate run against a baseline, and an **exported bundle** (model, cases, results, figure data, a readable report) that another engineer can rerun;
- a machine-readable summary so CI can fail on a regression;
- first studies: PMSM FOC, induction motor start, inverter heating; later a motor–drive–gearbox–load study with average and switched variants.

### Stage U: easy to find your way (0.9.1 → 0.10.0)
The user, 2026-11-15: "the interface is okay, but navigating between the tools and understanding where to go is very difficult." This stage gets its own plan with questions (`docs/PLAN-ease.md`), written from a walk through the app and the user's notes. Possible pieces, to be decided in that plan:
- a **start page** organised by task ("simulate a motor", "tune a loop", "move a robot arm", "build a circuit"), each opening the right example and tools;
- a **map of the tools**: where each one lives and when to use it;
- **guided first steps** (a short tour, then hints that stop once known);
- a ribbon that **follows the selection** (select a PID and its tools come forward);
- clearer names and fewer places to look;
- **tutorials** for teaching.

### Stage K: core blocks complete (0.10.1 → 0.11.0)
What every later module leans on (`docs/PLAN-roadmap.md` §2, gap 1).

| Release | What it adds |
| --- | --- |
| 0.10.1 | **Logic and comparison** blocks (AND, OR, NOT, XOR, relational, compare to constant, interval test, bit operations, edge detection, counters) |
| 0.10.2 | **Enabled and triggered subsystems**, with held or reset outputs |
| 0.10.3 | **Iterator subsystems** (for, while) and **data stores** |
| 0.10.4 | **Matrix signals** through the maths blocks, and **n-D lookup tables** |
| 0.10.5 | A **signal editor** (draw test signals by hand), variable transport delay |
| 0.10.6 | **Dashboard controls** on the diagram: knobs, sliders, switches, lamps and gauges that work while the model runs |
| **0.11.0** | **Milestone**: verification record |

### Stage L: logic (0.11.1 → 0.12.0)
| Release | What it adds |
| --- | --- |
| 0.11.1 | **State machines**: states, transitions with conditions, entry, during and exit actions |
| 0.11.2 | Hierarchy, parallel states and history; events between charts |
| 0.11.3 | **Truth tables** and **flow charts** |
| 0.11.4 | Charts **animated** while the model runs, with breakpoints on states |
| **0.12.0** | **Milestone**: verification record, examples (a battery charger, a gearbox shift schedule, a traffic light, a machine's modes) |

### Stage V: diagnostics and reference cases (0.12.1 → 0.13.0)
- Step, rejection and event counts in the run report; an **event timeline** with block paths; Newton iterations and residuals for physical networks.
- A **model check** before a run (unconnected ports, unit clashes, rates, algebraic loops) with a click to each place.
- Regression cases for simultaneous events, chatter, close crossings and badly scaled networks.
- **Reference cases** published with data and scripts: closed forms, and independent open-source solvers where their licences allow.
- **Units on ports** of drive templates (rpm/rad/s, RMS/peak, line/phase, °C/K, gauge/absolute).
- Measured equipment data when the user has some (none yet, 2026-12-10).

### Stage SP: signal processing module (0.13.1 → 0.14.0)
| Release | What it adds |
| --- | --- |
| 0.13.1 | A **spectrum analyser** scope; FFT and power-spectrum blocks with windows |
| 0.13.2 | A **filter designer** (FIR; Butterworth, Chebyshev and elliptic IIR) that writes the filter block |
| 0.13.3 | **Frames and buffers**; **multirate** (decimate, interpolate, resample) |
| 0.13.4 | Statistics, correlation, envelope and RMS blocks |
| 0.13.5 | Examples: vibration analysis, sensor filtering, an audio equaliser |
| **0.14.0** | **Milestone** |

### Stage CE: control and estimation module (0.14.1 → 0.15.0)
| Release | What it adds |
| --- | --- |
| 0.14.1 | **Frequency response from a simulation** (for models that cannot be linearised, such as switched drives) |
| 0.14.2 | **Kalman filters** (linear, extended, unscented) and **observers** as blocks |
| 0.14.3 | **LQR/LQG** design, **MIMO** analysis (singular values, loop margins), discretisation |
| 0.14.4 | **Model predictive control** block |
| 0.14.5 | **System identification** from measured data (transfer functions, state space) |
| 0.14.6 | **Gain scheduling** and uncertain parameters (bands of responses) |
| **0.15.0** | **Milestone** |

### Stage D: exchange (0.15.1 → 0.16.0)
| Release | What it adds |
| --- | --- |
| 0.15.1 | **FMU import** (FMI 2.0 and 3.0 co-simulation first), checked against the reference FMUs |
| 0.15.2 | **FMU export**; **physical parts inside subsystems** |
| 0.15.3 | Results as **MAT and HDF5** |
| 0.15.4 | **SSP** (system structure and parameters) import and export |
| 0.15.5 | **Modelica models** through an external compiler (if one with a fitting licence is installed) |
| **0.16.0** | **Milestone** |

### Stage P: power and energy module (0.16.1 → 0.17.0)
| Release | What it adds |
| --- | --- |
| 0.16.1 | **Batteries**: cells (equivalent circuit, state of charge, heat, ageing) and packs |
| 0.16.2 | **Device-level switches** (MOSFET, IGBT, diode) with conduction and switching losses |
| 0.16.3 | **Three-phase grids**: sources, lines, transformers, loads, breakers and faults |
| 0.16.4 | **Grid-tied inverters**: PLL, power and RMS measurement, grid-following control |
| 0.16.5 | **Renewables**: a PV array with MPPT and a wind turbine |
| 0.16.6 | **Magnetics**: saturating inductors and transformer cores |
| **0.17.0** | **Milestone** |

### Stage VE: vehicle module (0.17.1 → 0.18.0)
| Release | What it adds |
| --- | --- |
| 0.17.1 | **Longitudinal vehicle** and **drive cycles** |
| 0.17.2 | **Drivelines**: clutch, gearbox, differential, shafts |
| 0.17.3 | **Tyres** and handling (bicycle and two-track models) |
| 0.17.4 | **Driver model**; engine and electric-machine maps |
| 0.17.5 | **Electric and hybrid** reference vehicles with the battery from stage P |
| **0.18.0** | **Milestone** |

### Stage M: multibody, mobile robots and drones (0.18.1 → 0.19.0)
| Release | What it adds |
| --- | --- |
| 0.18.1 | **3-D bodies and joints** for any mechanism (beyond serial arms) |
| 0.18.2 | **Contact and friction** between shapes; shapes from STL |
| 0.18.3 | A general **3D view** for any mechanism |
| 0.18.4 | A **quadrotor drone** with its controller |
| 0.18.5 | **Mobile robots** (differential drive, path following); **arc tool paths** for arms |
| **0.19.0** | **Milestone** |

### Stage FT: fluids and thermal module (0.19.1 → 0.20.0)
| Release | What it adds |
| --- | --- |
| 0.19.1 | More **hydraulics**: valve, pump, accumulator and cylinder families |
| 0.19.2 | **Thermal liquids**: cooling loops, pumps, radiators |
| 0.19.3 | **Gases and pneumatics** |
| 0.19.4 | **Moist air** and rooms; **heat exchangers** |
| 0.19.5 | Examples: a battery cooling loop, a pneumatic actuator, a heated room |
| **0.20.0** | **Milestone** |

### Stage E: studies (0.20.1 → 0.21.0)
| Release | What it adds |
| --- | --- |
| 0.20.1 | **Monte Carlo**, **sensitivity** and design of experiments, run in parallel on every core |
| 0.20.2 | **Optimisation** against goals |
| 0.20.3 | **Parameter fitting** to measured data |
| 0.20.4 | **Report builder** |
| **0.21.0** | **Milestone** |

### Stage F: speed and scale (0.21.1 → 0.22.0)
| Release | What it adds |
| --- | --- |
| 0.21.1 | **Faster runs** for big models (a compiled mode) |
| 0.21.2 | **Model references** and **linked libraries** |
| 0.21.3 | **Variants** and **model comparison and merge** |
| 0.21.4 | **Shared parameter sets** across models |
| **0.22.0** | **Milestone** |

### Stage X: open up (0.22.1 → 0.23.0)
| Release | What it adds |
| --- | --- |
| 0.22.1 | **Custom physical parts** written as equations |
| 0.22.2 | **Shared block libraries**: package your blocks as a module and share it as a file |
| 0.22.3 | **Linux and macOS installers** (CI already builds and tests on both; "later, not needed now", the user 2026-11-15) |
| 0.22.4 | **Contributor guide** |
| **0.23.0** | **Milestone** |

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
