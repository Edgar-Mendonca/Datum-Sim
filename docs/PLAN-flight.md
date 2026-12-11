# Plan: stage FL, flight (0.7.1 → 0.8.0)

Written 2026-12-11. The user: "we need to make a very complicated airplane simulation example module to show the capability of our app".

## 1. The user's answers (2026-12-11)

1. **Order:** this stage comes **before** drive studies. Drive studies move to 0.8.1 → 0.9.0, and every later stage moves down one minor number.
2. **Aircraft:** a **light propeller plane**.
3. **Data:** an **invented**, self-consistent aircraft. It is ours, so it carries no real aircraft or maker's name: the **Datum Trainer**.
4. **Depth:** **reusable blocks** in a Flight group of the Modules tab and library, as the robot arm module did, not one big example.
5. **3D view:** **last**.
6. **Extras** (wind and gusts, ground contact, export to Datum Plot): **as needed**.

## 2. What we build on

The engine already has:
- vector signals (Mux, Demux, widths found by the compiler) and buses;
- Fcn, Product, Saturation, transfer functions, PID, discrete blocks, ZOH, rate transitions;
- trim, linearisation, loop analysis and live tuning;
- sweeps, setup scripts, the Python block, the console and the CLI;
- a WebGL 3D view (the robot arm's), which the aircraft view will follow.

It also has 1-D and 2-D lookup tables and a seeded Noise block (the support matrix of 0.6.12 showed this plan had missed them; the 2-D table has no known-answer test yet).

Missing, and built here: vector maths for the body (cross product, matrix product), band-limited noise for turbulence, a 6-DOF rigid body, an atmosphere, wind, aerodynamics, a propeller, aircraft sensors, a flight-modes display and an aircraft 3D view.

## 3. The aircraft: the Datum Trainer

An invented two-seat trainer with a single propeller, chosen to have the gentle, textbook dynamics of its class:

- mass 1000 kg; wing area 16 m²; span 10.5 m; mean chord 1.5 m;
- cruise 55 m/s at 1500 m;
- inertias that fit those sizes;
- lift, drag, side force and moment coefficients given as stability derivatives, plus tables against angle of attack, with stall past about 16°;
- a fixed-pitch propeller with thrust and torque against advance ratio, and an engine with power against throttle and altitude.

The data live in one variable set with units and notes, so a setup script or a sweep can change any of them. Each value is checked for physical sense: static margin, trim at cruise, and stall speed.

## 4. The blocks (Modules › Flight, and the library's Flight family)

| Block | In | Out | Notes |
| --- | --- | --- | --- |
| **Cross Product**, **Matrix Product** | vectors, matrices | vector, matrix | General purpose, in Math. (The existing 1-D and 2-D lookup tables carry the aero tables.) |
| **Band-Limited Noise** | — | n | White noise of a set power density, seeded, so runs repeat; drives the turbulence filters. General purpose. |
| **Rigid Body 6DOF** | forces and moments (body axes), mass and inertia optional | position (north, east, down), velocity, attitude (quaternion and Euler angles), body rates, accelerations | Flat, non-rotating Earth; quaternion inside with renormalisation; Euler angles for output only. |
| **Atmosphere** | altitude | density, pressure, temperature, speed of sound | Standard atmosphere up to 20 km. |
| **Wind** | position, time | wind in body and earth axes | Steady wind, a (1 − cos) gust, and turbulence (Dryden filters driven by the Noise block). |
| **Air Data** | velocity, attitude, wind, atmosphere | true airspeed, angle of attack, sideslip, dynamic pressure, Mach | |
| **Aerodynamics** | air data, body rates, surfaces (elevator, aileron, rudder, flaps) | forces and moments in body axes | Coefficient build-up; the coefficients come from a mask (the Datum Trainer by default) or tables. |
| **Propeller** | throttle, airspeed, density | thrust, torque, shaft speed | Optionally driven by a motor on a rotational port, for an electric version. |
| **Gravity**, **Ground Contact** | attitude, position | forces and moments | Ground contact is a spring–damper per wheel with friction, added only if the examples need it (answer 6). |
| **Actuator** | command | deflection | Second order, with rate and position limits. |
| **IMU**, **GPS**, **Air Data Sensor** | true values | measured values | Noise, bias, sample rate and delay. |
| **Autopilot** (a masked subsystem) | sensors, targets | surfaces, throttle | Pitch and roll damping and attitude loops; altitude, heading and airspeed hold; built from PID blocks you can open. |
| **Aircraft** (a masked subsystem) | surfaces, throttle, wind | the state and air data | Wires the blocks above together, so a beginner drops one block. |

## 5. The analyses (built on what exists)

- **Trim** for straight-and-level flight, a steady climb and a coordinated turn. It finds throttle, elevator and angle of attack, using the existing trim.
- **Linearise** about the trim, using the existing linearisation.
- **Flight modes:** a table of each mode with its eigenvalue, frequency, damping, period and time to half (or double) amplitude. The modes are short period, phugoid, roll, Dutch roll and spiral, named by their shape.

## 6. The examples

| Example | What it shows |
| --- | --- |
| **Glide** | The 6-DOF body, the atmosphere and aerodynamics, with no engine: steady glide angle = atan(D/L). |
| **Trimmed cruise and modes** | Trim, linearisation and flight modes; an elevator doublet to see the short period and phugoid. |
| **Autopilot** | Altitude, heading and airspeed hold through a climb, a turn and a descent, with gusts and sensor noise. |
| **Mission** (the showcase) | A setup script builds a waypoint route. The autopilot flies it. A sweep varies mass and centre of gravity. The flight data goes to Datum Plot, and the 3D view shows the aircraft. |

## 7. Releases

| Release | What it adds |
| --- | --- |
| 0.7.1 | **Cross Product**, **Matrix Product** and **Band-Limited Noise**, with tests; a known-answer test for the existing 2-D lookup table |
| 0.7.2 | **Rigid Body 6DOF**, **Atmosphere**, **Gravity**, with the verification cases; the Flight group of the Modules tab |
| 0.7.3 | **Air Data**, **Aerodynamics**, **Propeller**, **Actuator**; the Datum Trainer data; the **Glide** example |
| 0.7.4 | Aircraft **trim** (level, climb, turn), linearisation and the **flight modes** table; the **Trimmed cruise and modes** example |
| 0.7.5 | **Wind** and gusts, **sensors**, the **Autopilot** and **Aircraft** subsystems; the **Autopilot** example |
| 0.7.6 | The **Mission** example: waypoints from a setup script, sweeps of mass and centre of gravity, export to Datum Plot, a home-page tile |
| 0.7.7 | The **aircraft 3D view**: the aircraft, its path, the ground grid and a play bar (as the robot's) |
| **0.8.0** | **Milestone**: the flight verification record (`docs/verification/…-flight.md`), help cards, docs |

Ground contact is added in 0.7.5 or 0.7.6 only if an example needs it (a take-off).

## 8. Verification (each against a known answer, in `verify.rs`)

- **6DOF:**
  - free fall, z = ½gt²;
  - a constant force gives constant acceleration in any attitude;
  - torque-free spin about a principal axis stays constant;
  - spin about the intermediate axis is unstable; about the other two it is stable;
  - the quaternion norm stays 1, and kinetic energy is conserved without forces.
- **Atmosphere:** the standard-atmosphere table at 0, 1, 5, 11 and 20 km.
- **Lookup Table 2-D:** exact at the breakpoints and bilinear between them; ends held.
- **Vector maths:** cross and matrix products against hand results.
- **Band-limited noise:** the same seed gives the same signal; the variance matches the power asked for.
- **Aerodynamics:**
  - at zero rates and surfaces, the force equals q·S·C for hand-set coefficients;
  - the moment reference point moves the pitching moment by force × arm.
- **Glide:** the steady glide angle equals atan(CD/CL) at the trimmed angle of attack.
- **Trim:** lift equals weight·cos γ; the pitching moment is zero; the residuals are below 1e-8.
- **Modes:**
  - the phugoid period is close to √2·π·V/g (the textbook approximation, within its known error);
  - the short period matches its two-state approximation;
  - the linear model's eigenvalues match a run of the nonlinear model with a small disturbance.
- **Autopilot:** holds altitude within a stated band through the stated gust; the UI checks the example runs.

## 9. Not in this stage

- A round, rotating Earth; supersonic flight; flexible wings; helicopters.
- Real aircraft data or names.
- Pilot-in-the-loop and joystick input.
- Quadcopters may come later as another module.

## 10. Order after this stage

| Stage | Versions |
| --- | --- |
| DS: drive studies | 0.8.1 → 0.9.0 |
| U: easy to find your way | 0.9.1 → 0.10.0 |
| V: diagnostics and reference cases | 0.10.1 → 0.11.0 |
| D: exchange | 0.11.1 → 0.12.0 |
| E: studies and logic | 0.12.1 → 0.13.0 |
| F: reach and speed | 0.13.1 → 0.14.0 |

Before this stage, 0.6.12 (the README and support matrix) and 0.7.0 (the scripting milestone) still close stage S.
