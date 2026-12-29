# Proposal (`.dproposal`), version 1

A proposal carries values that a loop drafted in Datum Sim arrived at, sent back to Datum Schema **for review**. Datum Sim writes it, and Datum Schema reads it. Datum Sim owns this contract, together with the plant snapshot ([`dplant.md`](dplant.md)).

## Rules

1. **Review only.** Schema shows a proposal beside the objects it is about. A person accepts or rejects each item, and nothing changes in the drawing by itself.
2. **Tied to a snapshot.** `plant` names the snapshot the draft was made from (project id, revision and hash). Against any other snapshot of that project, the proposal is **stale**. Schema says so, and keeps it out of any automatic step.
3. **Tied to objects.** Each item names the Schema object it is about (`target_uid`) and its tag when proposed. If the object no longer exists, the item cannot be reviewed.
4. **Says what it rests on.** `basis` tells the reviewer which process values in the draft were still typical values, not the plant's.
5. **Strict reading.** A wrong hash or an unknown field means the proposal is refused. The hash and the canonical form are the same as for the snapshot.

## Fields

```text
format        "datum-proposal"
version       1
hash          SHA-256 of the canonical form without "hash" (as in dplant.md)
source        app, app_version, written (RFC 3339, UTC), model (the model's name)
plant         project_uid, revision, hash: the snapshot the draft came from
items[]       loop_uid, key, target_uid, tag, kind, values[], basis
  kind        "tuning": values Kp (controller gain) and Ti (integral time, s)
              "action": value Act, 1 for reverse and -1 for direct (only when the P&ID did not give it)
  values[]    name, value (number), unit
```

## Writing one

- **In the app:** Model › Plant › Propose to Schema, with a draft open.
- **From the command line:** `datum-sim-cli propose MODEL.dsim --out LOOP.dproposal`.
- **From Python:** `Model.propose(path)`.

## The test file

`fixtures/tuning.dproposal`: tuning for 730-LIC-0101, made from revision 3 of `level-prefixed.dplant`. Against `level-prefixed-r4.dplant` it is stale.
