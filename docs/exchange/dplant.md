# Plant snapshot (`.dplant`), version 1

A plant snapshot is what a P&ID says about its control loops. Datum Schema writes it and Datum Sim reads it. This page is the contract, and Datum Sim owns it (decided 2026-12-29). The shared test files are in [`fixtures/`](fixtures); both apps test against them.

## Rules

1. **Only what the drawing says.** A value that is not on the drawing or its data sheets is written as `null`, or left out. It is never a typical value or a guess. Sim shows every unknown and asks for it.
2. **Stable ids.**
   - `source.project_uid` stays the same for every snapshot of the same project.
   - A loop's `uid` and an instrument's `uid` stay the same while that loop or object exists: renaming, re-tagging or moving it does not change them.
   - An id is never reused for something else.
3. **Strict reading.** Sim refuses a snapshot that has:
   - a field it does not know;
   - a hash that does not match;
   - an id that is empty or used twice;
   - a range whose low end is not below its high end;
   - a unit it does not read;
   - more than one controller in a loop.
4. **Newer is higher.** `source.revision` rises whenever the project changes. Of two snapshots of the same project, the one with the higher revision is newer.
5. **Nothing comes back as an edit.** Results from Sim go to Schema only as a proposal for review (a separate format, 0.9.16). Schema never changes the drawing by itself.

## Fields

```text
format        "datum-plant"
version       1
hash          SHA-256 (lower-case hex) of the canonical form (below)
source        app, app_version, project_uid, project_name, revision (integer), written (RFC 3339, UTC)
loops[]       uid, key, measured, instruments[], action, valve
  key         the loop as people name it, e.g. "FIC-101", "730-L-0101"
  measured    flow | level | pressure | temperature | other
  action      direct | reverse | null   (direct: the output rises as the measurement rises)
  valve       null, or { fail: open | closed | last | null, position: inlet | outlet | null, from }
  instruments[]  uid, tag, letters, role, range
    letters   the ISA letters as read from the tag: "LT", "LIC", "LV"
    role      transmitter | controller | final_element | indicator | switch | other
    range     null, or { lo, hi, unit, basis, from }
      unit    as Datum Sim reads units: "m", "kPa", "m³/h", "°C", "%", ...
      basis   gauge | absolute (pressure); mass | volumetric | standard (flow); or null
from          where a value came from: drawing | datasheet | user
```

Reading tags (Datum Schema's `tags::loop_of`): the loop is the letters' first letter plus the number as written, with any unit or area prefix kept. So:
- "730-LT-0101" is in loop "730-L-0101";
- "740-LT-0101" is in another loop;
- "LT-101" and "LT-0101" are in different loops.

The role comes from the letters: `…T` is a transmitter, `…C` or `…IC` a controller, and `…V`, `…Y` or a control symbol a final element.

## The hash

The hash is the SHA-256 of the snapshot's **canonical form**: compact JSON (no spaces or line breaks), with every object's keys in sorted order, and the top-level `"hash"` field left out. Strings and numbers are written as in JSON: write integers as integers, and avoid exponents. Spacing and key order in the file do not change the hash.

`fixtures/make.py` contains a working implementation (`canonical`, `seal`).

## Checking a snapshot

```
datum-sim-cli plant FILE.dplant
```

This prints the loops, with what is known and unknown for each, or why the snapshot was refused (exit code 1).

## The test files

| File | What it tests |
| --- | --- |
| `flow-loop.dplant` | One flow loop with everything known |
| `level-prefixed.dplant` | Unit-prefixed tags with a leading zero (730-LT-0101), and the same number in unit 740 as a separate loop; an outlet valve and an inlet valve |
| `level-prefixed-r4.dplant` | Revision 4 of the same plant, with the same ids: the 730 valve moved to the inlet with reverse action, the controller re-tagged 730-LIC-0101A, the transmitter re-ranged to 0–3 m, and an indicator added |
| `unknowns.dplant` | No action, no range, no valve: read, with every unknown listed |
| `bad-hash.dplant` | A value changed after writing: refused |
| `bad-field.dplant` | A field the format does not have (`gain`): refused |
| `bad-ids.dplant` | Two objects with one id: refused |
| `bad-range.dplant` | A range from 50 down to 0: refused |
