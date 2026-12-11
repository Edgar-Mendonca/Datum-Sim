# Verification record: 2026-12-11 (0.6.2 to 0.7.0, scripting)

What was checked for stage S (`docs/PLAN-script.md`), and what was not. Every check below ran in this session on Linux x86-64, rustc 1.97.0, Python 3.13.18 with numpy 2.5.4, scipy 1.18.1 and control 0.10.2. The earlier records still pass:
- `cargo test --workspace`: 135 tests;
- `python -m unittest discover -s py/tests`: 24 tests;
- the UI checks: 148;
- `cargo clippy -D warnings` and `cargo deny check`.

For each block, solver and example, the test that checks it is in the [support matrix](../SUPPORT.md), which is generated from the source.

| Check | Method | Result |
| --- | --- | --- |
| Console: expressions, output and errors | `test_console::test_expressions_output_and_errors`: results and printed text; the namespace lasts; the last expression of a block is its result; ZeroDivisionError and SyntaxError reported, and the console keeps working after them | pass |
| Console: control commands | `test_control_commands_and_plots`: the step of 1/(s+1) ends at 1.0 (two decimals); Bode of the closed loop gives a log-x figure; `plot` names its series and refuses mismatched lengths | pass |
| Console: the open model | `test_model_is_the_open_model`: setting `zeta` reaches the model as one request; `model.run` returns results; a bad block name raises `DatumSimError` | pass |
| Setup script: the runner | `test_setup::test_runner`: LQR of a double integrator (Q = I, R = 1) gives K = [1, √3] within 1e-6; printed text comes back; each run starts from a fresh namespace; a non-number is refused; an error names `<setup script>` and the process lives on | pass |
| Setup script: every entry point | `api::setup_runs_on_every_path`: the mass–spring–damper with `k = 4 * k`: final position 0.25 (F/4k); k = 40 from the setup script, c follows it; an override k = 20 wins (0.5); a sweep runs it per case; the check is clean; the run's JSON lists the inputs; an error stops the run with Python's message and line | pass |
| Setup script: Python API and command line | `test_setup::Parity`: the same final value through `datum_sim`, through `datum-sim-cli` with a Python, and an exit code 1 with the message when the command line finds no Python | pass |
| The scripting example | `test_console::ScriptingExample`: through the Python API its setup script gives ζ = 4/(3√10) (9 places) for a 3 s settling time and the model keeps its own value; the "Compare dampings" script prints five overshoots and draws one figure | pass |
| Python block | `verify::python_block`: y = 2·u + t on a sine within 1e-9; a sampled counter keeping state reaches exactly 11 (one call per sample, in order); an exception and a wrong width stop the run with the block's name and Python's message | pass |
| Python block process | `test_pyblock`: load, call and errors; a Python without numpy says so; the Python API's blocks use the API's own Python | pass |
| Building models from code | `api::build_a_model_from_requests`; `scripts_are_kept_with_the_model` (scripts survive save and open) | pass |
| `.m` parameter import | `mfile::reads_plain_assignments`, `study_cases`, `merge_updates_and_adds`: values not formulas; `.*` element-wise; nothing read inside `if`/`for`/`while`/`switch`/`function`/`try` blocks, each skipped line listed; non-finite values skipped; unit and note changes counted | pass |
| Sweep values | `sweep::value_lists`: `0.1 0.5 1`, `0.1, 0.5, 1`, `[0.1 0.5 1]` and `linspace` all give the same three values | pass |
| Support matrix | `support::support_is_current` (the README's facts, `docs/SUPPORT.md` and site.json's counts match the source); `matrix_facts` | pass |
| The window | UI checks: the console, script editor, setup notes and errors, the Python block's dialog, the import preview, the Results page's inputs table | pass (mocked bridge) |
| **The real bridge** (new) | `datum-sim --smoke report.json` (`ui/src/smoke.ts`): the debug app under Xvfb opens the scripting example, checks it, runs it (ζ from the setup script), sweeps `m` over `1 2` (the swept value wins), runs numpy in the console and asks the analysis engine for its versions | all 8 steps pass, exit code 0; a failing step gives exit code 1 |

Bugs found and fixed in this milestone:
- **The sweep dialog refused its own example.** The hint says "e.g. 0.1 0.5 1", but only bracketed lists (`[0.1 0.5 1]`) were accepted; comma lists failed too. The mocked UI tests never reached the parser; the smoke test did. Plain lists are now read as vectors, and the command line uses the same parser, so `--values` also takes `linspace(…)`. Test: `sweep::value_lists`; the smoke test's sweep step uses the dialog's form.
- (0.6.12) **The signal Backlash block could not be used** since 0.5.1. It shared its kind with the rotational backlash and took that block's ports. Tests: `signal_backlash` (known answer), `block_kinds_unique`, `old_rotational_backlash_opens`.
- (0.6.11) The inputs table's setup-script rows took the setup panel's style. UI check: "every inputs row lays out as a table row".

Not verified here:
- **The installed Windows app.** The release workflow now installs the built installer silently, runs the same smoke test on it (the bundled Python unpacked on first use, the resources, WebView2) and publishes only if it passes. That result is recorded in `docs/MEMORY.md`, not here, because it runs after this record is committed.
- The setup script's 60 s limit and the runner's cache are exercised but not timed.
- Setup scripts and Python blocks on macOS and Linux installers (not shipped yet).
- Console figures are checked as data, not as drawn pictures.
