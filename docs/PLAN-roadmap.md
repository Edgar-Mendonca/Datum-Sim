# Datum Sim: the road to 1.0 (plan, 0.7.8)

Written 2026-12-11 at 0.7.7, after the user asked for a deep look at what block-diagram simulators offer, where Datum Sim stands and how the roadmap should grow (the user, 2026-12-11). The named study was given to the user in the chat and stays out of the repository (ROADMAP §7). This file uses generic words only.

**Decided by the user with the request:**
- The verification record across the app and the **signed installer move to 1.0**, and 1.0 is far away: every gap below is filled first.
- 0.7.8 is this roadmap update; the flight milestone stays 0.8.0.

## 1. What the field offers

Mature block-diagram tools are a core editor plus **add-on modules** (often called toolboxes or blocksets), each a library of blocks, tools and examples for one field. Open-source tools cover parts of the same ground: a numerical platform with a block editor and palettes, equation-based modelling environments with a large standard library of physical parts, fluid-power simulators, and Python frameworks for block diagrams.

Across them, the modules people reach for most are:

| Area | What the modules give |
| --- | --- |
| Core blocks | Logic and bit operations, comparisons, enabled, triggered and iterated subsystems, matrix signals, n-D tables, data stores, a signal editor, dashboard controls on the diagram |
| Logic | State machines with hierarchy and parallel states, truth tables, flow charts, animation while running |
| Signal processing | Spectrum analyser, FFT and power spectra, filter design (FIR and IIR), frames and buffers, multirate, statistics |
| Control | Frequency response estimated from a simulation, LQR/LQG, model predictive control, gain scheduling, robust analysis, MIMO analysis |
| Estimation | Kalman filters (linear, extended, unscented), observers, system identification from measured data |
| Power and energy | Batteries, device-level power electronics, three-phase grids, transformers, renewables, magnetics |
| Vehicles | Longitudinal and handling models, tyres, drivelines, drive cycles, driver models, electric and hybrid reference designs |
| Mechanics | General 3-D multibody (joints, contact, shapes from CAD), mobile robots, drones |
| Fluids and thermal | Hydraulics, thermal liquids, gases and pneumatics, moist air, heat exchangers |
| Aerospace | Aircraft (Datum Sim has this since 0.7.x), spacecraft orbit and attitude, rotorcraft |
| Studies | Monte Carlo, sensitivity, design of experiments, optimisation, fitting to data, parallel runs, reports |
| Testing | Test harnesses, test cases with pass/fail, coverage, regression in CI |
| Exchange | FMI (import and export), SSP, Modelica, MAT and HDF5 files |
| Scale | Compiled fast runs, model references, linked libraries, variants, model diff and merge, shared parameter sets |
| Open up | Custom physical components written as equations, user block libraries packaged and shared |
| Delivery | Windows, Linux and macOS; signed installers |
| Out of our scope | Production code generation, hardware in the loop and real-time targets, certification kits, fixed-point types, requirements management |

## 2. Where Datum Sim stands (0.7.7)

- **180 blocks in 18 groups** (135 checked against known answers), **5 solvers**, **36 examples**.
- **Already strong:** a first result in minutes; motors and drives in depth (14 machine types, inverters, FOC, SVPWM, losses, thermal, FFT/THD); control design (linearisation, trim, Bode, Nyquist, root locus, PID and drive tuning, live tuning); robot arms; physical networks in five domains; a light aircraft in six degrees of freedom with an autopilot and a 3D view; Python built in; every block checked in public; free under MIT.
- **Gaps, by size:**
  1. **Core blocks:** no logic or bit blocks, no enabled or triggered subsystems, no iterators, scalars and vectors only, 1-D and 2-D tables only, no signal editor, no dashboard controls.
  2. **Logic:** no state machines.
  3. **Signal processing:** FFT/THD only as a drive tool; no filter design, frames or multirate.
  4. **Estimation:** no Kalman filters or observers as blocks; no identification from data.
  5. **Control:** no MPC, LQG or frequency response from a simulation; little MIMO.
  6. **Exchange:** no FMI, SSP, MAT/HDF5 or Modelica.
  7. **Power, vehicles, general multibody and fluids/thermal beyond the basics** are missing.
  8. **Studies:** sweeps only; no Monte Carlo, optimisation, fitting or reports.
  9. **Scale:** no compiled mode, model references, linked libraries or variants.
  10. **Openness:** no way to write a new physical part as equations, or to share a block library.
  11. **Delivery:** Windows only; unsigned installer.

## 3. The plan

**Rules kept:** small numbered releases; one stage at a time; each stage opens with its own short plan and questions; each closes with a verification record. The numbers are labels: fixes take the next number and the rest move down.

**Modules:** each field-specific stage becomes a **module** on the Modules tab (the same word the window already uses), with its own library group, examples, help page and verification record.

| Stage | Versions | What |
| --- | --- | --- |
| FL | 0.7.1 → 0.8.0 | Flight (0.7.8: this roadmap) |
| DS | 0.8.1 → 0.9.0 | Drive studies: cases, checks, provenance, comparison, a report to rerun |
| U | 0.9.1 → 0.10.0 | Easy to find your way |
| K | 0.10.1 → 0.11.0 | Core blocks complete |
| L | 0.11.1 → 0.12.0 | Logic: state machines |
| V | 0.12.1 → 0.13.0 | Diagnostics and reference cases |
| SP | 0.13.1 → 0.14.0 | Signal processing module |
| CE | 0.14.1 → 0.15.0 | Control and estimation module |
| D | 0.15.1 → 0.16.0 | Exchange: FMI, SSP, MAT/HDF5, Modelica |
| P | 0.16.1 → 0.17.0 | Power and energy module |
| VE | 0.17.1 → 0.18.0 | Vehicle module |
| M | 0.18.1 → 0.19.0 | Multibody, mobile robots and drones |
| FT | 0.19.1 → 0.20.0 | Fluids and thermal module |
| E | 0.20.1 → 0.21.0 | Studies: Monte Carlo, sensitivity, optimisation, fitting, reports |
| F | 0.21.1 → 0.22.0 | Speed and scale |
| X | 0.22.1 → 0.23.0 | Open up: custom components, shared libraries, Linux and macOS |
| 1.0 | after 0.23 | Verification across the app, a public benchmark suite, a complete user guide, a signed installer |

The release-by-release lists are in `docs/ROADMAP.md` §3.

**Later, unplaced:** spacecraft orbit and attitude; communications (modulation, channels, error rates); discrete events and queues; neural-network blocks from standard model files; teaching courseware; a results viewer in the browser; the hardware bench with the planned Datum bench app.

## 4. Why this order

1. **Drive studies and ease of use stay first:** both were agreed before (ROADMAP §7) and they are about trust and finding your way.
2. **Core blocks and logic next:** every later module needs them (a battery management system needs logic and state machines; signal processing needs frames; vehicles need drive-cycle signals).
3. **Diagnostics after the engine grows:** conditional subsystems and state machines bring new events to explain.
4. **Signal processing and control/estimation** build on what users already do with drives and flight.
5. **Exchange** before the big physical modules, so their parts can be checked against FMUs from other tools.
6. **Power, vehicles, multibody, fluids:** in the order the existing motors, drives, flight and robotics lead into.
7. **Studies, scale and openness last,** when there are large models to study and speed up.

## 5. Questions for the user (with defaults; the order above applies until answered)

1. **Order:** keep drive studies and ease of use first, or bring core blocks and state machines forward? *Default: keep.*
2. **Which module matters most to you:** signal processing, control and estimation, power and energy, vehicles, multibody, or fluids? *Default: the order above.*
3. **Linux and macOS:** stay in stage X, or earlier? *Default: stage X.*
4. **Communications, discrete events, neural networks, spacecraft:** keep as "later", or place one now? *Default: later.*
5. **A stage's size:** keep about five releases per stage, or split big modules (power, multibody) into two stages? *Default: split if a stage plan finds more than seven releases.*
