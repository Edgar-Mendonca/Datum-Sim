# Plan 0.9.13 onward: the Schema ↔ Sim exchange

Part of 0.9.x (the user, 2026-12-29). This page is the plan and its questions. **Answered 2026-12-29: all five recommendations taken** (Schema's changes in Schema's own chat, from `docs/exchange/HANDOFF-SCHEMA.md`; the snapshot; a loop with an unknown action opens as a draft; loops first; the contract lives here in `docs/exchange/`).

## Where things stand (checked against Datum Schema 0.12.3)

Today Datum Schema writes a whole `.dsim` model for one control loop (`links.rs::to_sim`). The outside review's four findings all still hold:

| # | Finding | Still true in 0.12.3 |
| --- | --- | --- |
| SCH-01 | The exporter finds each instrument's role with the old tag reader (`tags::split`). Loop grouping moved to `tags::loop_of` in 0.11.28, so "730-LT-0101" is grouped right but read as having no letters, and a missing role is filled with a made-up tag | yes: `links.rs` line 189 |
| SCH-02 | Missing controller, transmitter or valve tags are invented. So are typical gains, time constants, a 50 % set point and a 40 % outflow. Inlet and outlet level valves look the same, and direct or reverse action is never read. The notes say "typical values", but nothing in the file marks which values were assumed | yes |
| SCH-03 | The file carries local ids, a name and a note only: no project id, no revision or hash, no map back to Schema's objects, and no way to tell later that the P&ID changed | yes |
| SCH-04 | Objects have a `uid`. Items and lines have only local numbers, and a project has no id of its own. A drawn line can branch, end free or continue on another sheet, which a single from→to link cannot describe | yes |

The deeper problem: **Schema builds Sim's model.** So Schema has to know Sim's blocks, and every value it cannot read from the drawing gets invented.

## The proposal

1. **One shared file: a plant snapshot (`.dplant`, JSON).** Schema writes only what the drawing says, and Sim builds the model.
   - The project's id and revision.
   - A hash of the snapshot's contents.
   - For each loop:
     - every instrument with its Schema `uid`, its tag, its role read with `loop_of`, and its range and units where they are known;
     - the valve's fail position, and whether it is on the inlet or the outlet where the drawing shows it;
     - the controller's action where it is known.
   - **Anything not on the drawing is written as unknown, never guessed.**
2. **Sim opens a snapshot as a preview** (engine: `crates/core/src/plant.rs`; window: a dialog).
   - It lists the loops, what is known, and what is unknown.
   - From that it builds a draft model. Every value it had to assume is shown as assumed, in the model and in Model Check.
   - **The draft never runs on its own.** A loop whose action is unknown stays a draft: Run asks for the action first.
   - The model remembers the snapshot's id and hash, so a later snapshot of the same plant is recognised and its changes are shown.
3. **Results go back only as a proposal** (`.dproposal`): for example tuned Kp and Ti per loop, with the Schema `uid` of each value and the snapshot hash it was made from.
   - Schema shows the proposal for review. It never changes the drawing by itself.
   - A proposal made from an older snapshot is marked stale.
4. **Schema's side** (in Datum Schema, its own releases):
   - SCH-01: read roles with `loop_of`. Add tests for 730-LT-0101, 730-LIC-0101, 730-LV-0101, a similar tag in unit 740, and 101 against 0101.
   - SCH-02: no invented tags or values.
   - SCH-03: write `.dplant` with a project id and hash.
   - SCH-04: a project id, and stable ids for connections.
   - The old "Send to Datum Sim" stays until the snapshot replaces it.
5. **One owner for the contract.** The format description and a set of shared test files live in one place, and both apps test against the same files.

## Releases (Sim side; Schema's own numbers are separate)

| Version | What |
| --- | --- |
| 0.9.13 | The contract: `docs/exchange/` (format, units with their basis, provenance), test files, and Sim reading and checking a snapshot (unknown fields refused, hash checked) |
| 0.9.14 | Preview and draft model: the dialog, assumed values marked, Run held while an action is unknown, the snapshot's id remembered |
| 0.9.15 | A new snapshot of the same plant: what changed, shown before anything is replaced |
| 0.9.16 | Proposals back to Schema: the file and its staleness rule |
| Schema | SCH-01 … 04 and the `.dplant` export, in Datum Schema |

## Questions

1. **Where should Schema's changes be made?** (a) In this session: Datum Schema is added here with push access, and its fixes ship as Schema releases following its own CLAUDE.md and MEMORY. (b) In Schema's own chat: I write a hand-off note with the contract and the four fixes. *Recommendation: (b).* Schema's memory and conventions stay in one place, and this session stays on Sim. The contract files are written here first, so (b) has a fixed target.
2. **The snapshot, or keep Schema writing `.dsim`?** *Recommendation: the snapshot.* With it, Schema never needs to know Sim's blocks, and nothing is invented.
3. **A loop whose controller action (direct or reverse) is unknown:** (a) open it as a draft that cannot run until you set the action, or (b) refuse to open it. *Recommendation: (a).*
4. **First scope:** control loops only (what the link covers today), with lines, equipment and branching topology left for the process slice that follows? *Recommendation: yes, loops first.*
5. **Where the contract lives:** in Datum Sim (`docs/exchange/`), with Schema keeping a copy of the test files and a check that they match? *Recommendation: yes.* The importer has to be strictest, and Sim is the importer.
