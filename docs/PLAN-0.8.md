# Datum Sim: the two studies combined (plan, after 0.7.8)

Written 2026-12-11 at 0.7.8. Two studies of 0.7.7 are combined here:
- **the breadth study** (0.7.8, `docs/PLAN-roadmap.md`): what block-diagram tools and their add-on modules offer, and the modules Datum Sim lacks;
- **the depth study** (the user's, 2026-12-11): a review of the tagged 0.7.7 source, local runs and CI records against three mature tools, one commercial and two open source. It found two defects, a set of engineering gaps, and a benchmark protocol.

Both named studies stay out of the repository (ROADMAP §7); this file uses generic words only.

## 1. Where we are

| Question | Combined answer |
| --- | --- |
| What is Datum Sim today? | A substantial early simulator for controls and system dynamics, useful for small and medium exploratory models whose assumptions are stated. Closest in kind to the open-source block-diagram simulator of a numerical platform. |
| Against the mature commercial platform | Well behind as an end-to-end engineering platform: model references and variants, formal test cases, signal and sample-time diagnostics, sampled-data analysis, exchange, and dozens of field modules. The core draw–run–inspect workflow, control design and drives already work. |
| Against the open block-diagram simulator | Behind in solver choices and long-standing workspace integration; level in graphical modelling and headless runs; ahead in drive examples, the bundled Python and the record of each run's inputs. |
| Against the open equation-based environment | A different class for physical networks: it compiles declarative equations, with richer initialisation, diagnostics, a far larger physical library and FMI/SSP. Datum Sim solves its own component networks numerically. Full parity is a separate project; FMI is the bridge. |
| What the evidence supports | 135 of 180 block kinds checked one by one against known answers, 14 exercised in a checked example, 31 shipped without a numerical check. **None is validated against measurements or an independent tool yet.** |

## 2. Findings, checked on 0.7.8

Both defects were reproduced in this session through `datum-sim-cli serve`.

| # | Finding | Reproduced | Severity |
| --- | --- | --- | --- |
| F1 | **Parameter import: bare `^` and `/` on matrices.** `A^2` gives `[1 4; 9 16]` (element-wise), not the matrix power `[7 10; 15 22]`; `A/B` gives element-wise division, not `A·B⁻¹` = `[3 −2; 2 −1]`. `.*` and `*` are right. | ✓ | Wrong value accepted silently: fix first |
| F2 | **Events: a narrow pulse can be missed.** A relay on `(t−0.333)(0.339−t)`: with a 0.2 s maximum step, 9 steps, 0 events, the relay never switches. With 1 ms, 2 events. Roots are only looked for where a step's ends differ in sign. | ✓ | Wrong result without a warning: fix first |
| F3 | Linearisation holds discrete dynamics and does not say which convention a result uses (continuous, frozen, sampled). | from the source | Label now; discrete linearisation in stage V |
| F4 | Physical networks: no named, scaled residuals or initial constraints in a failure; no physical ports across subsystem borders. | from the source | Stage V and D |
| F5 | Results memory: the 2 000 000-sample cap × 100 channels ≈ 1.6 GB of values alone. Needs output policies and streaming, profiled. | from the source | Stage F |
| F6 | The Python tests leave two file handles open (two ResourceWarnings on Python 3.13). | ✓ | Small fix with F1 |
| F7 | Replayable studies need more than the input table: preserved source files, case identity, versions, checks, a baseline. | agrees with DS | Stage DS |

## 3. The order, combined

The depth study says **trust before breadth**; the breadth study says **which modules**. Both agree on drive studies next. The combined order:

Since 2026-12-13 these steps are **phases** (ROADMAP §3): steps 3 to 6 are phases 1 to 4, step 7 phases 5 to 16.

| Step | Versions | What | From |
| --- | --- | --- | --- |
| 1 | **0.7.9** ✅ | **Correctness patch**: F1 (matrix `^` and `/` done right or refused with the line and the reason), F2 (an event-resolution setting, a warning when an event indicator may have been skipped, a step-refinement check), F3 labels, F6 | depth |
| 2 | **0.8.0** ✅ | **Flight milestone**: the verification record with its limits (invented data, the declared validity range); the release smoke test also runs an installed flight example | both |
| 3 | 0.8.x → 0.9.0 | **Drive studies**: a versioned case file and the command line first, then the window; signal checks (peak, RMS, settling time, event order); a tolerant comparison with its alignment and interpolation saved with the baseline; an exported bundle with hashes and versions; first study: a PMSM or induction drive with a flexible shaft and load, average and switched variants from the same parameters | both |
| 4 | 0.9.x → 0.10.0 | **Diagnostics** (stage V moves up): event and rate timeline with block paths, a rate overlay on the diagram, signal sizes shown, Issues that select the block; physical residuals and initial constraints; **discrete linearisation** at one sample rate; reference cases | depth |
| 5 | 0.10.x → 0.11.0 | **FMI 2.0 co-simulation import** and **physical ports across subsystems** (the first part of stage D moves up) | depth |
| 6 | 0.11.x → 0.12.0 | **Easy to find your way** (stage U) | both |
| 7 | 0.12.x → | Core blocks, state machines, then the modules (signal processing, control and estimation, the rest of exchange, power, vehicles, multibody, fluids), studies, speed and scale, opening up | breadth |
| 8 | 1.0 | Verification across the app, the benchmark suite, the user guide, the signed installer | both |

### The benchmark suite (published with the reference cases)
Pinned versions, the same units, initial conditions and conventions, tolerances declared before running, and formulation differences kept apart from numerical error:
1. Mass–spring–damper and a PI step against the closed form, at two tolerances (convergence).
2. A digital PI at two sample rates: outputs at the same samples, holds, one-step latency, discrete poles.
3. A narrow relay pulse and simultaneous events: count, times, the state after each event, under step refinement.
4. An RC circuit, a flexible shaft and a hydraulic network: conserved quantities, static and transient references, an incompatible constraint and a badly initialised start.
5. A PMSM speed loop or induction start against an independent averaged reference: speed and current errors, load-step recovery, energy balance.
6. The trainer's trim and a short disturbance against independent equations: trim residuals, frames and signs, modal estimates.
7. A timed user study: set up, run, diagnose and hand over one model; a second engineer reruns it from the exported files.

Independent references are closed forms and open-source tools whose licences allow it. Comparisons with commercial tools are done outside the repository, if at all.

## 4. Questions for the user

**Answered 2026-12-13: the defaults, all five.** The user also asked about `.m` files in general: Octave closers (`endif` …), `#` comment units, transposes and ranges were added to 0.7.9 (found while answering); `.mat` files and running whole scripts are not done (`.mat` belongs with exchange; running a file would need an installed Octave as a separate program, a later option).


1. **0.7.9 first?** A correctness patch for F1, F2, F3 and F6 before the flight milestone. *Default: yes.*
2. **F1:** implement matrix `^` (whole powers) and `/` (solve), or refuse them with the line and reason? *Default: implement both for square, well-conditioned matrices, refuse the rest.*
3. **F2:** the default event strategy: a visible event-resolution setting with a warning, or also sample the event indicators inside each step (slower, safer)? *Default: the setting and the warning first; interior sampling after a timing check.*
4. **Diagnostics and FMI import before ease of use?** *Default: yes, as in §3.*
5. **The first drive study:** PMSM or induction motor? *Default: PMSM with a flexible shaft and load.*
