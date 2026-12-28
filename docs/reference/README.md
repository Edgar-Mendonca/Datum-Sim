# Reference cases

Small models whose answers are known in closed form, published with their data and scripts so anyone can rerun them and see how close the engine comes. Each folder holds:
- `model.dsim`, the model (built by `make.py` with the Python API);
- `case.dstudy`, a study whose checks are the closed-form answers with their tolerances.

Run one with `datum-sim-cli study docs/reference/first-order/case.dstudy` (exit code 0 when it passes), all of them with `python docs/reference/run.py`, or open a case's study in Simulate › Studies. The engine's tests run every case on each change (`study::tests::reference_cases_pass`).

| Case | Model | Closed form | Checked | Tolerance | Engine's error (2026-12-28) |
| --- | --- | --- | --- | --- | --- |
| `first-order` | 1/(2s + 1), unit step | y = 1 − e^(−t/2) | crossing of 1 − 1/e at t = 2 s; y(20) | 1e-9 relative | 5e-15 s; 0 |
| `discrete-integrator` | ∫1, forward Euler every 0.1 s | y = 0.1·k | y(1 s) = 1 | 1e-12 | 1e-16 |
| `rc-circuit` | 10 V, 1 kΩ, 1 mF (physical parts) | v = 10·(1 − e^(−t)) | crossing of 10·(1 − 1/e) at 1 s; v(10) | 1e-9 relative | 1e-15 s; 2e-15 V |
| `thermal-rc` | 50 W into 1000 J/K, 2 W/K to 20 °C | T = 20 + 25·(1 − e^(−t/500)) | crossing at 500 s; T(5000) | 1e-9 relative | 1e-12 s; 7e-15 °C |
| `spin-up` | 2 N·m into 0.5 kg·m² against 0.1 N·m·s/rad | ω = 20·(1 − e^(−t/5)) | crossing at 5 s; ω(50) | 1e-9 relative | 8e-14 s; 7e-15 rad/s |
| `mass-spring` | m = 1, k = 10, ζ = 0.2, 10 N step at 0.5 s | peak 1 + e^(−ζπ/√(1 − ζ²)); first reaching 1 m at 0.5 + (π − atan(√(1 − ζ²)/ζ))/ω_d | peak 1.5266206 m; 1.0719603 s | 1e-7 relative | 8e-9 m; 1.2e-8 s |

The run settings are in each case (tight tolerances, and a largest step so the logged points are close enough to read a crossing or a peak from). With the default settings the answers are less precise but still well within everyday needs.

**This is verification, not validation:** it shows the engine solves these equations correctly, not that the equations describe a real device.
