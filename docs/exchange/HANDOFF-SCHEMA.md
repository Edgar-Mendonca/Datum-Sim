# Handover to Datum Schema: write plant snapshots (SCH-01 … SCH-04)

For Datum Schema's own chat. Decided with the owner on 2026-12-29: Schema's changes are made there, against the contract that Datum Sim owns. The contract is `docs/exchange/dplant.md` in Edgar-Mendonca/Datum-Sim, with its test files in `docs/exchange/fixtures/`.

## What to build in Datum Schema

1. **SCH-01: read roles with `tags::loop_of`, not `tags::split`.**
   - `links.rs::to_sim` still uses `split`, so "730-LT-0101" reads as having no letters.
   - Tests:
     - 730-LT-0101, 730-LIC-0101 and 730-LV-0101 form one loop, with the roles transmitter, controller and final element;
     - 740-LT-0101 is another loop;
     - LT-101 and LT-0101 are different loops.
2. **SCH-02: invent nothing.**
   - No made-up tags. If a loop has no transmitter, the snapshot has none.
   - No typical gains, time constants, set points or outflows. Sim builds the model and marks what it assumed.
   - Write the controller's action (direct or reverse), the valve's fail position, and the valve's position (inlet or outlet of the measured vessel) only where the drawing or a data sheet says so. Otherwise write `null`.
   - Tests:
     - an inlet and an outlet level valve export differently;
     - an unknown action exports as `null`;
     - a loop with no transmitter has no transmitter.
3. **SCH-03: export a `.dplant` file** (a new "Send to Datum Sim", or a choice beside the old one), following `dplant.md`:
   - the project id, the revision and the hash;
   - each loop's `uid` and each instrument's object `uid`;
   - ranges with their units, basis and source.
   - Tests:
     - Schema's output for the same loops matches the shared test files once the hash is recomputed;
     - renaming a tag keeps the ids;
     - deleting a loop's object removes it from the next snapshot, and its id is never reused.
4. **SCH-04: a project id, and stable ids.**
   - Add `Project.uid`: created once, kept on save, never changed by Save As. A copy made as a new project gets a new one.
   - Add `revision`: raised on every saved change.
   - Loops need an id that is stable while the loop exists. Derive it from the controller object's `uid`, or store one.
   - Stable ids for lines and connections can wait for the process slice. Loops do not need them.
5. **Keep the old `.dsim` export** until Datum Sim 0.9.14 can open snapshots. Then retire it, pointing users to the snapshot.
6. **Shared test files:** copy `docs/exchange/fixtures/*.dplant` into Schema's tests. Check that a snapshot Schema writes passes the same rules: unknown fields refused, the hash recomputed, ids unique.
   - To check a file by hand: `datum-sim-cli plant FILE.dplant`.
   - `fixtures/make.py` has the canonical form and the hash in a few lines.

7. **Review proposals** (`.dproposal`, see `dproposal.md` beside `dplant.md`).
   - Open one and show each item beside its object (`target_uid`), with its `basis`.
   - The reviewer accepts or rejects each item. Accepting writes the values into the object's data. Nothing is applied without a person.
   - Mark the proposal stale when its `plant.hash` is not the current snapshot's. Refuse it when its hash does not match.
   - Test with `fixtures/tuning.dproposal`: it is current against `level-prefixed.dplant` and stale against `level-prefixed-r4.dplant`.

## What Datum Sim does with it (for context)

| Version | What Datum Sim does |
| --- | --- |
| 0.9.13 | Reads and checks snapshots (done) |
| 0.9.14 | Opens a snapshot as a preview, and builds a draft model that marks every assumed value. A loop whose action is unknown cannot run until the user sets the action (done) |
| 0.9.15 | Shows what changed when a newer snapshot of the same project arrives (done). Loops and instruments are matched by `uid`, so a re-tag must keep the ids; `level-prefixed-r4.dplant` is revision 4 of the same plant |
| 0.9.16 | Writes results back to Schema as a `.dproposal` for review (done; Schema shows it, never applies it by itself) |
