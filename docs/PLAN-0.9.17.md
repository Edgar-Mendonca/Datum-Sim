# Plan 0.9.17 onward: the first process slice

Part of 0.9.x (the user, 2026-12-29). This page is the plan and its questions; nothing is built until they are answered.

## Why, and where we start

The Schema exchange (0.9.13–0.9.16) drafts a control loop with a **transfer-function process**: typical gains and lags, each listed as assumed. To simulate the plant itself, Sim needs process parts that obey physics: a vessel whose level comes from its inventory, a valve that passes what its Cv and pressure drop allow, a pump on its curve, a pipe with friction.

What Sim has today is the **hydraulic domain** (0.5.6). It is built for oil power hydraulics: gauge pressure, incompressible oil, laminar pipes, fixed-displacement pumps. It has no free-surface vessel, no Cv valve, no centrifugal pump and no turbulent friction. Its parts and examples should not change meaning.

The outside review proposed a small, well-proven liquid slice first: "tank level + pump loop" rather than a compressor. A compressor needs a gas model and validated maps. The review also gave closed-form test cases (B01–B10) to check the parts against.

## The proposal

A new physical domain, **Process liquid**, on the same network engine as the other physical parts (pure Rust, the equation-level diagnostics of 0.9.3). The across variable is **absolute pressure** (Pa) and the through variable is **volume flow** (m³/s). It is shown in the units engineers use: bar(a) or bar(g), and m³/h. One liquid per network, with its density and viscosity (water by default).

| Version | Parts | Checked against |
| --- | --- | --- |
| 0.9.17 | **Pressure boundary** (fixed absolute pressure: a header or the atmosphere) and **open vessel**: the level from its volume (vertical cylinder first), the bottom pressure p_atm + ρ·g·h, overflow at the top that is counted, never lost, and a dry bottom with no negative inventory | B01 constant fill (1 m at 120 s); B02 Torricelli drain (1.459939 m at 300 s); a mass audit: relative imbalance below 1e-6 |
| 0.9.18 | **Control valve**: Q = Kv(a)·sign(Δp)·√(\|Δp\|/SG), Kv = 0.865·Cv; linear, equal-percentage and quick-opening characteristics; an actuator lag with a stroke limit and a fail position. **Manual valve.** **Pipe**: Darcy–Weisbach with a turbulent friction factor and fittings K, smooth through zero flow | B04 valve (0.0012014 m³/s); B05 pipe (16211.39 Pa); reverse flow when Δp changes sign; a closed valve isolating part of the network |
| 0.9.19 | **Centrifugal pump**: a head curve H(Q) scaled by speed (affinity laws), shaft power ρ·g·Q·H/η and its torque on the existing rotational port (so a motor can drive it), and a clear stop at zero speed. **Check valve** | B06 pump against system (Q = 0.01 m³/s, H = 30 m); zero speed with no division by zero; reverse flow blocked |
| 0.9.20 | **Level and flow transmitters** with a range (4–20 mA, or %) and a lag. Two examples: a **level loop** (a vessel with an outlet control valve, PID) and a **pump loop** (a motor-driven pump filling a vessel through a valve). The verification record | B08 and B10 (12 mA at mid-range); both examples conserve mass and settle where hand calculation says |

Every parameter has a unit and a meaning in its help. Nothing outside its stated range is extrapolated silently: a valve below its rangeability, or a pump beyond its curve, is reported.

## Questions

1. **Pilot: a tank level and pump loop** (the review's recommendation), not the compressor? *Recommendation: yes.* A compressor needs a gas equation of state and a validated map. It can follow once the liquid parts are proven.
2. **The same network engine, not a new DAE solver?** *Recommendation: yes, for this slice.* The engine already solves physical networks with diagnostics, and these liquid parts fit it. A general DAE solver (for example SUNDIALS IDA, BSD-licensed) is a larger change, worth deciding only when a model needs it.
3. **A new "Process liquid" domain, separate from the oil hydraulics?** *Recommendation: yes.* Oil models keep their meaning, and the process parts can use absolute pressure, turbulent flow and free surfaces without compromise. The two domains do not connect to each other.
4. **Drafts from P&ID snapshots using these parts:** later, once Datum Schema writes equipment data (vessel size, valve Cv, pump curve) in a version 2 snapshot? *Recommendation: later.* Until then, drafts keep their transfer-function process.
5. **Operator screens (HMI) not part of this slice?** *Recommendation: not now.* The slice is parts, examples and their verification. Screens belong with the dashboard controls already on the roadmap.
