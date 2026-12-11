# Datum Sim: roadmap

First written 2026-11-07 (coverage: `docs/COVERAGE.md`); **rewritten 2026-11-15 at 0.5.1** after the user's review, and **reordered 2026-12-10 at 0.6.10** after the user's technical study of 0.6.9 (correctness first, then drive studies; §7):
- the motto (§2.6);
- a new scripting stage (S);
- a new ease-of-use stage (U);
- the later stages renumbered.

## 1. Where we are (0.6.0)

- **Done (0.6.0, 2026-11-15):**
  - the basics (editor, solvers, scopes, 14 motor types);
  - stage A, control design (0.3.0);
  - stage B, drives in depth (0.4.0);
  - stage R, robotics (0.5.0);
  - stage C, physical parts (0.6.0): rotational, translational, electrical, thermal and hydraulic parts, motors on ports, six examples.
- **Strong:** a first result in minutes; control design built in; motors and drives; robot arms; public verification; scripting from outside (command line and Python API).
- **Weak:**
  - no scripting inside the window;
  - **the app is hard to find your way around** (the user, 2026-11-15);
  - no FMU exchange or state machines;
  - Windows only.

## 2. How we plan

1. **Small numbered steps, no jumps.** Each patch is one focused piece that works on its own and reaches users through the updater, with its tests. A minor number (0.6.0, 0.7.0 …) closes a stage and brings its verification record.
2. **No race to 1.0.** 1.0 means "validated and documented for everyday professional use".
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
| **FL** | 0.7.1 → 0.8.0 | **Flight**: a light aircraft in six degrees of freedom, built from reusable blocks; trim, flight modes, autopilot, a mission, a 3D view | **now** (0.7.7 done) |
| **DS** | 0.8.1 → 0.9.0 | **Drive studies**: cases, checks, provenance, comparison, a report another engineer can rerun | then |
| U | 0.9.1 → 0.10.0 | **Easy to find your way** | then |
| V | 0.10.1 → 0.11.0 | Diagnostics and reference cases | then |
| D | 0.11.1 → 0.12.0 | Exchange with other tools | later |
| E | 0.12.1 → 0.13.0 | Studies and logic | later |
| F | 0.13.1 → 0.14.0 | Reach and speed | later |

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
| **0.8.0** | **Milestone**: the flight verification record, help, docs |

### Drive studies (0.8.1 → 0.9.0)
The user's technical study of 0.6.9 (2026-12-10): the opportunity is reproducible drive and equipment studies with evidence attached to every run. A plan with questions comes first (`docs/PLAN-study.md`). Pieces, to be decided there:
- a **case table** (time, command, disturbance, overrides, initial conditions, expected ranges) that drives the window, the command line and Python alike;
- **checks** on signals with pass/fail, each failure giving the signal, the time or interval, the limit and the value;
- **provenance**: each input marked measured, assumed, fitted or default, with its source;
- **comparison** of a candidate run against a baseline, and an **exported bundle** (model, cases, results, figure data, a readable report) that another engineer can rerun;
- a machine-readable summary so CI can fail on a regression;
- first studies: PMSM FOC, induction motor start, inverter heating; later a motor–drive–gearbox–load study with average and switched variants.

### Stage V: diagnostics and reference cases (0.10.1 → 0.11.0)
- Step, rejection and event counts in the run report; an **event timeline** with block paths; Newton iterations and residuals for physical networks.
- Regression cases for simultaneous events, chatter, close crossings and badly scaled networks.
- **Reference cases** published with data and scripts: closed forms, and independent open-source solvers where their licences allow.
- **Units on ports** of drive templates (rpm/rad/s, RMS/peak, line/phase, °C/K, gauge/absolute).
- Measured equipment data when the user has some (none yet, 2026-12-10).

### Stage U: easy to find your way (0.9.1 → 0.10.0)
The user, 2026-11-15: "the interface is okay, but navigating between the tools and understanding where to go is very difficult." This stage gets its own plan with questions (`docs/PLAN-ease.md`), written from a walk through the app and the user's notes. Possible pieces, to be decided in that plan:
- a **start page** organised by task ("simulate a motor", "tune a loop", "move a robot arm", "build a circuit"), each opening the right example and tools;
- a **map of the tools**: where each one lives and when to use it;
- **guided first steps** (a short tour, then hints that stop once known);
- a ribbon that **follows the selection** (select a PID and its tools come forward);
- clearer names and fewer places to look;
- **tutorials** for teaching (moved here from stage F).

### Stage D: exchange (0.11.1 → 0.12.0)
| Release | What it adds |
| --- | --- |
| 0.11.1 | **FMU import** (FMI 2.0 co-simulation first), checked against the reference FMUs |
| 0.11.2 | **FMU export**; **physical parts inside subsystems** |
| 0.11.3 | Results as **MAT and HDF5** |
| 0.11.4 | **Modelica models** through an external compiler (if one with a fitting licence is installed) |
| **0.12.0** | **Milestone** |

### Stage E: studies and logic (0.12.1 → 0.13.0)
| Release | What it adds |
| --- | --- |
| 0.12.1 | **State machines** |
| 0.12.2 | **Monte Carlo** and **sensitivity** |
| 0.12.3 | **Optimisation** and **parameter fitting** to measured data |
| 0.12.4 | **Report builder** |
| **0.13.0** | **Milestone** |

### Stage F: reach and speed (0.13.1 → 0.14.0)
| Release | What it adds |
| --- | --- |
| 0.13.1 | **Linux and macOS installers** (CI already builds and tests on both; "later, not needed now", the user 2026-11-15) |
| 0.13.2 | **Faster runs** for big models |
| 0.13.3 | **Variants** and **model comparison** |
| 0.13.4 | **Contributor guide** |
| **0.14.0** | **Milestone** |

### After that
The way to **1.0**: a public benchmark suite, a complete user guide and a signed installer.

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

## 7a. Decisions (2026-12-11)
The user asked for a flight stage before drive studies (`docs/PLAN-flight.md` §1): a light plane, invented data, reusable blocks, the 3D view last, extras as needed. Drive studies and every later stage moved down one minor number.

## 7. Decisions (2026-12-10, after the technical study of 0.6.9)
The user agreed:
- the import fix ships at once as 0.6.10;
- setup scripts on the command line use the installed app's Python if found, else stop with a clear error;
- drive studies come before stage U;
- no measured equipment data is available yet;
- the study stays out of the repository, and **no commercial product is named anywhere in the repository**, internal files included (`docs/COMPARISON.md` became `docs/COVERAGE.md`).
