# Plan: a professional look (0.6.6 → 0.6.7)

## The ask (2026-12-10)
Before the rest of scripting, make the UI more professional, taking Datum Mesh, Datum Pipe and Datum Flow as the reference; every icon coloured, not one colour; and a big improvement of the home page, taking Datum Plot's File page as the reference.

## Questions and answers
1. Accent: **keep Sim's orange**.
2. Left rail: **plain** (icons and labels), not numbered steps.
3. A model browser beside the diagram: **yes**.
4. Order: **A (window frame and icons) and B (home page) first**; diagram symbols later.
5. Mock-ups first, then build screen by screen against them: **yes** (Datum Mesh's lesson).

Mock-ups (window, home, icon sheet) were made from real data and shown; answers:
- the layout is good;
- **all** the New tiles, so five new starter models (control loop, motor drive, circuit, mechanism, robot arm) beside Blank, From a script and Open;
- the Inspector appears **only on selection**.

## 0.6.6: the frame (done)
- 96 coloured icons in the family style: ink lines in `currentColor` with one or two palette colours and pale fills; one source, `tools/icons.py`, which writes the sprite into `ui/index.html`.
- The left rail: Diagram, Library, Variables, Scripts · Scopes, Results, Issues · Python; Options at the foot.
- The browser (Model, Library, Results tabs). Model lists the level's blocks and subsystems, the variables, scopes, analysis points, operating points, scripts and runs, with counts and values; a filter; click selects, double-click opens a subsystem; the model's name opens its run settings.
- The bar above the diagram: where you are, MODEL / RUN / SOLVER chips, grid, snap, sample-time colours, find, zoom, fit.
- One panel under the diagram with tabs: Scopes, Console, Scripts, Messages, Results.
- The Inspector only while something is selected; × or Esc closes it.
- The title bar shows the model's facts: blocks, subsystems, solver, time span.

## 0.6.7: the home page (done)
- New: drawn tiles (Blank, Control loop, Motor drive, Circuit, Mechanism, Robot arm, From a script, Open). The five starter models are built in the engine (`examples.rs`-style builders, each with a test that it checks and runs).
- Recent: each model with a small picture of its last result (kept beside the recent list).
- Examples: the count, topic chips, a search box, sub-headings within topics, and a thumbnail of each example's real result (computed when the example list is built; cached).
- The right card: logo, version, updates, links, What's new. (The engine-status line was left out: showing it would start Python on the File page.)
- As built: the starters are `examples::STARTERS` (not listed as examples, with known answers in `verify::starters_run`); the example pictures are made once by `cargo run --release -p datum-core --example thumbs` into `ui/src/thumbs.json` (a test checks every example has one); Recent pictures are kept in the window's storage after each run of a saved model.

## Later
Diagram symbols for physical parts and block glyphs (stage C's look), then the `.m` import (0.6.9) and the scripting milestone (0.7.0).
