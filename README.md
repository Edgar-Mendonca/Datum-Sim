<p align="center"><img src="docs/brand/datum-sim-icon.svg" width="96" alt="Datum Sim"></p>

<h1 align="center">Datum Sim</h1>

<p align="center">Model and simulate dynamic systems: block diagrams, control and motors.</p>

<p align="center">
  <a href="https://github.com/Edgar-Mendonca/Datum-Sim/releases"><img src="https://img.shields.io/github/v/release/Edgar-Mendonca/Datum-Sim?include_prereleases&color=C2410C" alt="Release"></a>
  <a href="https://github.com/Edgar-Mendonca/Datum-Sim/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Edgar-Mendonca/Datum-Sim/ci.yml?label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT">
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-0C1A2B" alt="Windows">
  <img src="https://img.shields.io/badge/Rust-engine-B7410E" alt="Rust">
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB" alt="Tauri 2">
  <img src="https://img.shields.io/badge/SolidJS-window-2C4F7C" alt="SolidJS">
</p>

<p align="center">
  <a href="https://github.com/Edgar-Mendonca/Datum-Sim/releases/latest"><img src="https://img.shields.io/badge/Download_for_Windows-C2410C?style=for-the-badge" alt="Download for Windows"></a>
  <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/What's_new-0C1A2B?style=for-the-badge" alt="What's new"></a>
  <a href="docs/MEMORY.md"><img src="https://img.shields.io/badge/Memory_&_roadmap-5B6878?style=for-the-badge" alt="Memory and roadmap"></a>
</p>

![Datum Sim: a DC motor speed loop with live scopes](docs/images/diagram.png)

Draw a model as blocks and wires, press Run, and see how the system behaves over time. Datum Sim is for control, mechanical, electrical, process and mechatronics engineers, researchers and students. It is free and open source (MIT), Windows first, installs in seconds and updates itself.

## What it does

- **Block diagrams**: sources, math, transfer functions, state space, PID, delays, discontinuities, lookup tables, discrete control, buses and routing. Wires find their own way around the blocks; move their segments, branch from them and name the signals they carry. Notes, block colours and Find (Ctrl+F) on the diagram.
- **Subsystems** with **masks** (parameters of their own, help, typical ratings), kept in **My blocks**, your own library. Goto/From tags send signals without wires.
- **Solvers** from fixed-step Euler to variable-step and stiff; the variable-step solvers find switching times exactly. Discrete blocks run at their own sample times.
- **Motors and drives**: DC, induction, synchronous, switched reluctance, BLDC and stepper motors with typical values for low, medium and high voltage ratings; inverters (average or switched), PWM and space-vector PWM, losses and junction temperature, Clarke and Park transforms; spectrum and THD.
- **Robot arms** with any number of joints, or read from URDF files: a 3D view, inverse kinematics, controllers, a gripper and a task scheduler for pick and place.
- **Physical parts** drawn as they are built and joined by ports: rotational and translational mechanics, electrical circuits, heat and hydraulics. The app writes their equations.
- **Control design** on the whole model: analysis points on wires, loop Bode with gain and phase margins, Nyquist, root locus, sensitivity, closed-loop responses; trim finds operating points; a PID tuner and one-click drive tuning; live tuning on sliders while the model runs.
- **Scopes** with measuring cursors, step-response marks, comparison of earlier runs and PNG or SVG pictures; a probe reads any wire after a run. Parameter sweeps; results as CSV or sent to Datum Plot.
- **Python, for those who want it**: a console beside the diagram with the open model ready to use, scripts saved with the model, a **setup script** that computes parameters before every run, sweep and analysis, a Python block, building models from code, and import of plain `.m` parameter files. Every run records the inputs it used.
- **Checked in public**: blocks, solvers and examples are tested against known answers; the [support matrix](docs/SUPPORT.md) lists, for each one, the test that checks it. The verification records are in [docs/verification](docs/verification). Reference cases with closed-form answers, their models and a script to rerun them are in [docs/reference](docs/reference).

### In numbers

<!-- facts:start (generated: cargo run -p datum-core --example support) -->
**180 blocks** in 18 groups, **5 solvers** and **37 worked examples**. 136 blocks have their own known-answer test, 13 more are checked inside a verified example and 1 more have unit tests only; see the [support matrix](docs/SUPPORT.md) for each block, solver and example, and what is planned.

| Group | Blocks |
| --- | --- |
| Sources | Constant, Step, Ramp, Sine wave, Pulse, Clock, From table, From file (CSV), Square wave, Triangle wave, Chirp (frequency sweep), Repeating sequence, Band-limited white noise, Random noise |
| Math | Gain, Sum, Product, Divide, Abs, Sign, Min / Max, Python block, Cross product, Matrix product, Function, Saturation |
| Continuous | Integrator, Derivative, Transfer function, Zero-pole-gain, State space, PID controller, Transport delay |
| Discontinuities | Dead zone, Rate limiter, Relay, Backlash, Quantiser |
| Discrete | Zero-order hold, Unit delay, Discrete transfer function, Discrete state space, Discrete integrator, Discrete PID, Rate transition |
| Routing | Mux, Demux, Switch, Selector, Goto, From, Bus Creator, Bus Selector |
| Sinks | Terminator, Scope, XY graph, Display, To file (CSV), To Datum Plot |
| Lookup tables | 1-D lookup table, 2-D lookup table |
| Robot arm | Robot arm, two links, Robot arm, any joints, Arm controller (any arm), Gravity torques, Inverse dynamics, Payload and table, Task scheduler, Joint motors, Joint trajectory, Arm controller, Inverse kinematics, Inverse kinematics (any arm), Tool path, 3D view, Arm view, Joint flange |
| Flight | Rigid body, six degrees of freedom, Standard atmosphere, Gravity, Air data, Aerodynamics, Propeller and engine, Actuator, Wind and turbulence, IMU and attitude, GPS, Air data sensor, Waypoint guidance, Aircraft 3D view |
| Subsystems | Subsystem, In, Out |
| Motors | DC motor, PMSM (d–q), DC motor, separately excited, DC motor, shunt, DC motor, series, DC motor, compound, Induction motor, squirrel-cage, Induction motor, double-cage, Induction motor, wound-rotor, PMSM, three-phase, Synchronous reluctance motor, Synchronous motor, wound field, BLDC motor, Stepper motor, hybrid, Switched reluctance motor, DC motor (physical), PMSM d–q (physical) |
| Drives | Three-phase source, Inverter, three-phase, PWM, Inverter losses, Thermal network, DC link, Inverter DC current, Current sensor, abc → αβ, αβ → abc, αβ → dq, dq → αβ, Encoder |
| Rotational | Inertia, Torsion spring, Rotational damper, Rotational friction, Rotational backlash, Gear, Fixed flange, Torque source, Speed source, Speed and angle sensor, Torque sensor |
| Translational | Mass, Spring, Damper, Friction, Hard stop, Fixed point, Force source, Velocity source, Velocity and position sensor, Force sensor, Rack and pinion, Lead screw |
| Electrical | Resistor, Capacitor, Inductor, Ground, DC voltage source, Voltage source, DC current source, Current source, Switch, Diode, Ideal transformer, Op-amp, Voltage sensor, Current sensor |
| Thermal | Heat capacity, Conduction, Convection, Radiation, Ambient, Temperature source, Heat flow source, Thermometer, Heat flow sensor |
| Hydraulic | Tank, Pump, Orifice, Valve, Pipe, Fluid volume, Accumulator, Cylinder, Relief valve, Pressure sensor, Flow sensor |
<!-- facts:end -->

![Scopes of a permanent-magnet motor's speed control](docs/images/scopes.png)

## Automation

Run models without the window, from scripts, batch files and build servers, or drive them from Python. Both use the app's own engine. The command line `datum-sim-cli` is installed next to the app; Help › Automation shows the commands for the open model.

```bash
datum-sim-cli run motor.dsim --set Kp=120 --stop 5 --out speed.csv
datum-sim-cli sweep motor.dsim --var Kp --values 50,100,150 --out runs
datum-sim-cli check motor.dsim          # exit code 1 when the model has errors
datum-sim-cli study motor.dstudy --out results   # a study's cases and checks; exit 1 when a check fails
datum-sim-cli study motor.dstudy --save-baseline # keep these runs; later runs are compared with them
datum-sim-cli study motor.dstudy --bundle motor.dbundle   # one file to rerun anywhere: study motor.dbundle
datum-sim-cli study motor.dstudy --report report.html     # a printable page: verdict, checks, plots, provenance
datum-sim-cli study example:pmsm-shaft                     # a built-in example study (also induction-start, inverter-heating)
```

```python
# pip install "git+https://github.com/Edgar-Mendonca/Datum-Sim#subdirectory=py"
import datum_sim as ds
m = ds.open("motor.dsim")
m.set(Kp=120)                     # model variables
m.set_param("PID", "D", 5)        # block parameters, by name or path
r = m.run(stop=5)                 # NumPy arrays: r.t, r["Speed"]
st = ds.Study("motor.dstudy").run()   # every case: st["load step"]["Speed"]
```

## Build from source

```bash
npm ci
npm run build:ui
cargo test --workspace
python -m pip install -r py/requirements.txt && python -m unittest discover -s py/tests   # after cargo test: the Python API uses the command line it builds
npx tauri dev            # run the app
```

Datum Sim is part of [Datum](https://edgar-mendonca.github.io/Datum/apps/sim), a family of free and open-source desktop tools for engineers, scientists, researchers and analysts. Its design guide is [FAMILY.md](https://github.com/Edgar-Mendonca/Datum/blob/HEAD/FAMILY.md); this repo's memory and roadmap are in [docs/MEMORY.md](docs/MEMORY.md).

Licence: [MIT](LICENSE). Third-party notices: [NOTICE](NOTICE).

Product and file-format names are trademarks of their owners and are used only to describe file compatibility.


## Part of the Datum family

Free, open-source desktop tools for engineers, scientists, researchers and analysts: [edgar-mendonca.github.io/Datum](https://edgar-mendonca.github.io/Datum). MIT licence; see [NOTICE](NOTICE) for third-party code and data.


## The apps

| | App | What it is for | Latest | |
| :---: | --- | --- | --- | --- |
| <img src="brand/datum-plan-icon.svg" width="56" alt=""> | **[Datum Plan](https://edgar-mendonca.github.io/Datum/apps/plan)** | Plan, schedule, track and report projects. For project managers, planners, engineers and contractors. | [![release](https://img.shields.io/github/v/release/Edgar-Mendonca/Datum-Plan?label=&color=0B5CAD)](https://github.com/Edgar-Mendonca/Datum-Plan/releases/latest) | [Download](https://github.com/Edgar-Mendonca/Datum-Plan/releases/latest) · [Repo](https://github.com/Edgar-Mendonca/Datum-Plan) |
| <img src="brand/datum-plot-icon.svg" width="56" alt=""> | **[Datum Plot](https://edgar-mendonca.github.io/Datum/apps/plot)** | Analyse data and make publication-ready graphs. For scientists, researchers, lab teams and students. | [![release](https://img.shields.io/github/v/release/Edgar-Mendonca/Datum-Plot?label=&color=0E8C7F)](https://github.com/Edgar-Mendonca/Datum-Plot/releases/latest) | [Download](https://github.com/Edgar-Mendonca/Datum-Plot/releases/latest) · [Repo](https://github.com/Edgar-Mendonca/Datum-Plot) |
| <img src="brand/datum-atlas-icon.svg" width="56" alt=""> | **[Datum Atlas](https://edgar-mendonca.github.io/Datum/apps/atlas)** | Choose materials with property charts and selection indices. For design and materials engineers, and students. | [![release](https://img.shields.io/github/v/release/Edgar-Mendonca/Datum-Atlas?label=&color=6C4AB6)](https://github.com/Edgar-Mendonca/Datum-Atlas/releases/latest) | [Download](https://github.com/Edgar-Mendonca/Datum-Atlas/releases/latest) · [Repo](https://github.com/Edgar-Mendonca/Datum-Atlas) |
| <img src="brand/datum-sim-icon.svg" width="56" alt=""> | **[Datum Sim](https://edgar-mendonca.github.io/Datum/apps/sim)** | Model and simulate dynamic systems: block diagrams, control and motors. For control, mechanical, electrical, process and mechatronics engineers. | [![release](https://img.shields.io/github/v/release/Edgar-Mendonca/Datum-Sim?label=&color=C2410C)](https://github.com/Edgar-Mendonca/Datum-Sim/releases/latest) | [Download](https://github.com/Edgar-Mendonca/Datum-Sim/releases/latest) · [Repo](https://github.com/Edgar-Mendonca/Datum-Sim) |
| <img src="brand/datum-calc-icon.svg" width="56" alt=""> | **[Datum Calc](https://edgar-mendonca.github.io/Datum/apps/calc)** | Engineering calculations with real units, readable maths, checks and a printable calc sheet. For every engineer who writes calculations. | [![release](https://img.shields.io/github/v/release/Edgar-Mendonca/Datum-Calc?label=&color=A8650F)](https://github.com/Edgar-Mendonca/Datum-Calc/releases/latest) | [Download](https://github.com/Edgar-Mendonca/Datum-Calc/releases/latest) · [Repo](https://github.com/Edgar-Mendonca/Datum-Calc) |
| <img src="brand/datum-mesh-icon.svg" width="56" alt=""> | **[Datum Mesh](https://edgar-mendonca.github.io/Datum/apps/mesh)** | Finite-element analysis: stresses, deflections and temperatures in parts and frames, with a verification report. For mechanical, structural and process engineers. | [![release](https://img.shields.io/github/v/release/Edgar-Mendonca/Datum-Mesh?label=&color=B83250)](https://github.com/Edgar-Mendonca/Datum-Mesh/releases/latest) | [Download](https://github.com/Edgar-Mendonca/Datum-Mesh/releases/latest) · [Repo](https://github.com/Edgar-Mendonca/Datum-Mesh) |
| <img src="brand/datum-pipe-icon.svg" width="56" alt=""> | **[Datum Pipe](https://edgar-mendonca.github.io/Datum/apps/pipe)** | Pipe stress analysis: displacements, support and nozzle loads, code stresses and an automatic isometric. For piping, stress and plant engineers. | [![release](https://img.shields.io/github/v/release/Edgar-Mendonca/Datum-Pipe?label=&color=4D7C0F)](https://github.com/Edgar-Mendonca/Datum-Pipe/releases/latest) | [Download](https://github.com/Edgar-Mendonca/Datum-Pipe/releases/latest) · [Repo](https://github.com/Edgar-Mendonca/Datum-Pipe) |
