//! Prints engine output for the DC motor example (and the induction motor start's diagram) as JSON fixtures for the UI tests
//! (cargo run -p datum-core --example dump > tests_ui/fixture.json).
use datum_core::{blocks, compile, examples, linearise, view};
use std::collections::BTreeMap;

fn main() {
    let m = examples::get("dcmotor").unwrap();
    let sub = m.root.blocks.iter().find(|b| b.kind == "Subsystem").unwrap().id;
    // The loop opened at the PID's output (Control › Loop Analysis).
    let mut ml = m.clone();
    let pid = ml.root.blocks.iter().find(|b| b.kind == "PID").unwrap().id;
    ml.root.wires.iter_mut().filter(|w| w.from.0 == pid).for_each(|w| w.point = "open".into());
    let lin = linearise::report(&linearise::linearise(&ml, None, &BTreeMap::new(), &linearise::At::Initial).unwrap(), 0, 0, Some(0.01)).unwrap();
    let sim = compile::compile(&m, None, &BTreeMap::new()).unwrap();
    let chans = sim.chans.clone();
    let r = compile::run(sim, None, None).unwrap();
    let all: Vec<&[f64]> = r.y.iter().map(|y| y.as_slice()).collect();
    let (t, y) = compile::decimate_multi(&r.t, &all, r.t[0], *r.t.last().unwrap(), 400);
    // The 6-joint arm swinging (the 3D view's check).
    let m6 = examples::get("arm6swing").unwrap();
    let r6 = compile::simulate(&m6, None, &BTreeMap::new()).unwrap();
    let v6 = m6.root.blocks.iter().find(|b| b.kind == "RobotView").unwrap().id;
    let frames6 = serde_json::to_value(datum_core::robot::frames(&m6, None, v6, &r6, 40).unwrap()).unwrap();
    // Aircraft trim of the Trainer's cruise (0.7.4).
    let tc = examples::get("trainercruise").unwrap();
    let ts = datum_core::flight::TrimSpec { v: 55.0, h: 1500.0, gamma: 0.0, turn: 0.0, free: ["thr", "de", "da", "dr"].map(String::from).to_vec() };
    let flighttrim = serde_json::to_value(datum_core::flight::trim(&tc, None, &ts).unwrap()).unwrap();
    // The aircraft 3D view's frames: the Autopilot example (0.7.7).
    let ma = examples::get("autopilot").unwrap();
    let ra = compile::simulate(&ma, None, &BTreeMap::new()).unwrap();
    let va = ma.root.blocks.iter().find(|b| b.kind == "AircraftView").unwrap().id;
    let aircraftframes = serde_json::to_value(datum_core::flight::frames(va, &ra, 60).unwrap()).unwrap();
    // A study on this model (0.8.5): two cases, a check that passes and one that fails on purpose,
    // a baseline and its envelope.
    let study = datum_core::study::Study::parse(r#"{ "study": "DC motor speed", "model": "example:dcmotor", "signals": ["DC motor/ω", "DC motor/i"],
        "inputs": { "R": { "value": 1, "unit": "Ω", "source": "measured", "ref": "bench test" }, "J": { "source": "assumed", "ref": "estimate" } },
        "cases": [ { "name": "base", "checks": [ { "signal": "DC motor/ω", "kind": "final", "min": 0.99, "max": 1.01, "unit": "rad/s" }, { "signal": "DC motor/i", "kind": "peak", "max": 5, "unit": "A" } ] },
                   { "name": "heavy load", "set": { "J": 0.03 }, "checks": [ { "signal": "DC motor/ω", "kind": "settling", "max": 1 } ] } ] }"#).unwrap();
    let bdir = std::env::temp_dir().join(format!("datum-dump-{}", std::process::id()));
    let runs = datum_core::study::run(&study, &bdir, None).unwrap();
    let summary = datum_core::study::summary_json(&study, &runs, &Default::default());
    let report = datum_core::report::html(&study, &runs, &bdir, "2026-12-13 12:00 UTC");
    let rb = runs[0].results.as_ref().unwrap();
    let saved = datum_core::baseline::save(&bdir, "s", &datum_core::baseline::Policy { abs: 0.02, ..Default::default() }, &[("base", rb)], &study.signals).unwrap();
    let env = datum_core::baseline::envelope(&bdir, &saved, "base", "DC motor/ω").unwrap();
    let _ = std::fs::remove_dir_all(&bdir);
    let k = (env.t.len() / 200).max(1);
    let pick = |v: &[f64]| v.iter().step_by(k).cloned().collect::<Vec<_>>();
    let envelope = serde_json::json!({ "t": pick(&env.t), "lo": pick(&env.lo), "hi": pick(&env.hi) });
    // The run report (0.9.1) of the thermostat, with its manifest (0.9.9).
    let runreport = {
        let m = datum_core::examples::get("thermostat").unwrap();
        let r = datum_core::compile::simulate(&m, None, &Default::default()).unwrap();
        let mut v = serde_json::to_value(datum_core::compile::RunReport::of(&r)).unwrap();
        v["manifest"] = serde_json::to_value(datum_core::manifest::of(&m, None, &r)).unwrap();
        v
    };
    println!("{}", serde_json::json!({
        "study": summary,
        "envelope": envelope,
        "report": report,
        // The run report (0.9.1) of the thermostat: relay events with times.
        "runreport": runreport,
        "state": { "name": m.name, "notes": m.notes, "vars": m.vars, "sim": m.sim, "path": null, "dirty": false, "undo": false, "redo": false, "clip": false, "running": false, "rev": 1, "created": [] },
        "library": { "cats": blocks::CATS, "blocks": blocks::library(), "colours": blocks::COLOURS },
        "examples_list": examples::list(),
        "diagram": view::view(&m, 0).unwrap(),
        "subdiagram": view::view(&m, sub).unwrap(),
        "motor": view::view(&examples::get("imdol").unwrap(), 0).unwrap(),
        "started": { "gen": 1, "chans": chans, "warnings": [], "start": m.sim.start, "stop": m.sim.stop },
        "rates": compile::rate_view(&m, &compile::compile(&m, None, &BTreeMap::new()).unwrap()),
        "results": { "chans": r.chans, "stats": r.stats, "n": r.t.len(), "t0": r.t[0], "t1": r.t.last(), "last": r.y.iter().map(|y| y.last().cloned().unwrap_or(0.0)).collect::<Vec<_>>(), "sweep": null, "inputs": r.inputs },
        "series": { "t": t, "y": y },
        "sub": sub,
        "lin": lin,
        "frames6": frames6,
        "flighttrim": flighttrim,
        "aircraftframes": aircraftframes,
        "physview": view::view(&examples::get("gearbox").unwrap(), 0).unwrap(),
    }));
}
