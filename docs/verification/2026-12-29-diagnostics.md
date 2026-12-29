# Verification record: 2026-12-29 (0.8.8 to 0.9.11, fixes from the outside review and diagnostics)

This record covers the fixes from the outside review of 0.8.7 and phase 2, diagnostics (`docs/PLAN-0.9.md`, `docs/PLAN-0.9.8.md`). It says what was checked, what the results mean, and what they do not. Every check below ran on Linux x86-64 with rustc 1.97.0 and Python 3.13. The earlier records still pass:
- `cargo test --workspace`: 206 tests (193 in the engine, 10 for the command line, 3 for the shell);
- `python -m unittest discover -s py/tests`: 31 tests;
- the UI checks (with the bridge simulated), `cargo clippy -D warnings` and `cargo deny check`;
- the licence check of the npm and Python packages (`scripts/licences.py`), in CI and in the release job, on the real Windows runtime;
- the self-test of the installed Windows app (`datum-sim --smoke`) for every release 0.8.8 to 0.9.10: 11 of 11 steps each time.

For each block, solver and example, the support matrix (`docs/SUPPORT.md`) names the test that checks it.

## What the results mean

**This is verification, not validation.** The checks show that the engine reports what it did and refuses what it cannot do; they say nothing about whether a model describes a real machine. The reference cases (`docs/reference`) compare the engine with closed forms only.

## Checks

| Check | Method | Result |
| --- | --- | --- |
| Invalid values stop the run (0.8.8) | `api::tests::non_finite_signals_end_the_run`: 1/0 and √−1 in a model with no states, a signal turning undefined at 0.5 s, and a stateless circuit fed one; each run fails, naming the signal and the time | pass |
| Cut-off logs not judged (0.8.8) | `api::tests::a_full_log_is_not_judged`: a log limit of 10 points; the run still reaches its stop time and the checks read "not judged" | pass |
| Trust before Python runs (0.8.9) | `api::tests::setup_runs_on_every_path`: a check without trust leaves no trace of the setup script (a file it would write is absent); with trust it runs. UI checks: the trust bar, Show Code, the Studies trust prompt. In the real app: Run refused until trusted | pass |
| Python deadlines and Stop (0.8.9) | `verify::python_block`: a call that never answers ends at a 0.4 s limit; Stop ends a waiting call within 2 s | pass |
| To File stays in the model's folder (0.8.9) | `to_file_stays_in_the_models_folder` (shell): absolute paths, `..` and unsaved models refused | pass |
| No silent repairs (0.8.10) | `hardening::tests::no_silent_repairs`: an unknown solver is an error; invalid run times and tolerances are repaired and reported; ids out of range refused | pass |
| Event timeline (0.9.1) | `verify::event_timeline`: a 1 Hz sine into a ±0.5 relay switches at 1/12, 7/12, 13/12 and 19/12 s, each to 1e-9; `cli::run_report_lists_the_events`; in the real app, the thermostat's 11 events | pass |
| Rates and sizes (0.9.2) | `api::tests::rates_and_sizes_for_the_diagram`: "1 ms" for a hold every 1 ms, "const.", a three-input Mux carrying 3 values. In the real app: the digital PMSM's rates and vector sizes | pass |
| Networks say what failed (0.9.3, 0.9.11) | `api::tests::networks_say_what_is_wrong`: conflicting starts named; a set start wins over the default 0; a floating node named. `api::tests::a_network_failing_during_a_run_says_where`: a source turning undefined at 0.5 s is named with the capacitor's equation | pass |
| Events, edge cases (0.9.4) | `verify::events_edge_cases`: two relays switch at the same instant and both are recorded; a 0.2 ms pulse is missed without an event resolution (the report says what could be missed) and found with 10 µs at t = 0.5007 ∓ 0.0002·√ln 2 and √ln 2.5, each to 1e-9 | pass |
| Safer live tuning (0.9.4, 0.9.11) | `verify::live_changes_keep_meaning`: a gain change swaps in; a sample-time change is refused with its reason. UI check 13k: a slider moved during a run sends its value (it sent nothing before 0.9.11). In the real app: the Ts slider's refusal | pass |
| Discrete linearisation (0.9.5) | `lti::discrete_against_closed_forms`: 1/(s+1) at h gives e^(−h); 1/s at 0.1 s gives a phase margin of 87.134° (to 1e-4°) and a gain margin of 20 at π/h. In the real app: the DC motor at 10 ms, 78.96° against 84.76° continuous | pass |
| Python reliability (0.9.6) | `install_is_staged_checked_and_kept_on_failure` (shell): a failed check keeps the zip and the old runtimes; a good install keeps one fallback; a stale lock is taken over. `verify::python_block`: a sampled block inside an algebraic loop settles at 1/3 (0.33350 before) | pass |
| Reference cases (0.9.7) | `study::tests::reference_cases_pass`: six closed-form cases, errors about 1e-14 (1e-8 for the mass–spring peak read from points) | pass |
| Whole-state snapshots (0.9.8) | `study::tests::snapshots_carry_every_state`: the digital DC motor split at 1.3 s equals one whole run to 1e-9 (0.99260 against 1.00027 without snapshots); a sample-time change between cases is explained | pass |
| Run manifests (0.9.9) | `manifest::tests::a_run_records_what_it_used`: the model's hash equals its file's when saved and unchanged; changes flagged; a read file hashed; a live change recorded with its time. `cli::run_writes_a_manifest` | pass |
| Licences beyond Rust (0.9.10) | `py/tests/test_licences.py`; the script in CI and in the release job. The runtime carries matplotlib (python-control loads it) and the GNU Fortran runtime inside NumPy and SciPy, all within the owner's accepted exception (NOTICE) | pass |
| Unit clashes (0.9.11) | `units::tests`: unit strings read as dimensions; planted clashes found; none in the 37 examples | pass |

## Bugs found while checking, and fixed

- The Live Tuning panel sent nothing while a model ran (0.9.11; found in the real app).
- The Studies page's layout fell into the diagram's own `.row` and `.grid` styles (0.8.5 and 0.8.6; found in the real app).
- A run continued from a snapshot sampled the start instant twice (0.9.8; found by the test).
- The Discrete tab did not redraw when a result arrived (0.9.5; found in the real app).
- The licence check failed on Windows on a `licenses` folder (0.9.10's first release run).

## Not verified

- **Windows by hand:** this record ran on Linux. The installed-app self-test runs on Windows for every release, but it covers 11 steps, not every feature.
- **The real-app check is on Linux only.** It used WebKitGTK on a virtual display; the Windows WebView was not driven by hand.
- **Unit clashes** are found only among variables that have units; signals between blocks carry no units yet.
- **A physical network failing at an accepted step** (rather than on a trial step) is covered only through the same message path.
- **macOS:** not built in CI (the owner's decision, 2026-12-28).
