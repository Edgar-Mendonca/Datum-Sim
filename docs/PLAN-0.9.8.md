# Plan: the rest of the outside review, 0.9.8 onward

Written 2026-12-29 at 0.9.7. The user: "renumber the versions from 0.9.8 and so on as these are all fixes and features from the audit; I will let you know when we can move to the next numbers." So 0.10.0 waits for the user's word, and the outside review's remaining items ship as 0.9.8, 0.9.9, 0.9.10, …, one at a time, each after the last one's CI is green.

## Where the review stands

| Item | What | State |
| --- | --- | --- |
| SIM-01 … SIM-05 | invalid results, trust, Python deadlines, the log limit | done (0.8.8, 0.8.9) |
| SIM-06 … SIM-09 | loop tolerances, starting values, events, live tuning | done (0.9.3, 0.9.4) |
| SIM-11, SIM-12, SIM-15 | ids, strict settings, To File | done (0.8.9, 0.8.10) |
| SIM-13, SIM-14 | runtime install, Python block cache | done (0.9.6) |
| **SIM-10** | a case that starts where another ended restarts discrete blocks, modes and delays | done (0.9.8) |
| **SIM-16** | an ordinary run does not record the model's hash, its files' hashes, Python's versions or live changes | done (0.9.9) |
| §7 licences | `cargo deny` checks Rust only; the Python wheels and npm packages are not checked in CI | done (0.9.10) |
| SCH-01 … SCH-04 | Datum Schema's loop export: tag parsing, invented values, ids | **open, in Datum Schema** |
| Exchange contract | Schema → Sim plant snapshot, Sim → Schema review-only results | **open, needs both repositories** |
| Process track | tanks, valves, pipes, pumps, then gas, screens, alarms | **open, a direction to decide** |

Also left from the overnight phase (0.9.1–0.9.7), not verified: the live-tuning refusal in the real app, a test of a physical network failing during a run, and Model Check's "unit clashes" (not built). **Done in 0.9.11**, and the real-app check found that live tuning sent nothing while running (fixed).

## Releases (proposed)

| Release | What | Review item |
| --- | --- | --- |
| 0.9.8 | **Whole-state snapshots**: a case started from another carries every block's state (discrete states, held outputs, delay buffers, PID memory, switch modes), not only the continuous states; the snapshot is tied to the model's structure and refused if the structure changed; the "discrete blocks restart" note goes | SIM-10 |
| 0.9.9 | **Run manifests**: every run records the model's SHA-256, each input file's SHA-256, the engine's version, Python's and its packages' versions when Python ran, the resolved settings and every live change; shown in the run report, saved beside exported CSVs, `--manifest` on the command line | SIM-16 |
| 0.9.10 | **Licences beyond Rust**: CI lists and checks the licences of the bundled Python packages and the npm packages against the family's allowed list; NOTICE generated from it | §7 |
| 0.9.11 | **Loose ends of phase 2**: a test of a physical network failing during a run; the live-tuning refusal checked in the real app; Model Check reports variables used with clashing units where the model's units say so | overnight leftovers |
| 0.9.12 | **The phase 2 verification record** (what 0.10.0 was to bring), ready for the user's check | |
| 0.9.13 → | **Schema ↔ Sim exchange** (the user, 2026-12-29: part of 0.9.x): the shared contract (stable ids, units with their basis, provenance, hashes), a plant snapshot opened in Sim as a preview that never runs on its own, results sent back to Schema only as proposals for review; Datum Schema's four findings fixed in that repository. Its own short plan and questions first | SCH-01 … 04, contract |
| then 0.9.x | **The first process slice** (the user: part of 0.9.x): a liquid tank, valve, pipe, pump and level transmitter with mass conservation and the existing PID, checked against the review's closed-form cases; its own plan and questions first | process |

## Questions

1. ~~Schema exchange and the process track~~ **answered 2026-12-29: both are part of 0.9.x**, after 0.9.12, each with its own short plan and questions first.
2. ~~Snapshots~~ **answered 2026-12-29 (the recommendation):** a case that starts from another with a sampled Python block says in its notes that the block's own state starts again.
3. ~~Manifests~~ **answered (the recommendation):** every run records its manifest and the Run Report shows it; a Save Manifest button and `--manifest FILE` write it when asked; study bundles and reports include it. No file is written beside every CSV.
4. ~~Licences~~ **answered:** the bundled Python runtime (CPython, NumPy, SciPy and what they carry inside) is an accepted exception to the family's licence rule, recorded in NOTICE and CLAUDE.md now; 0.9.10 lists each piece with its licence.
