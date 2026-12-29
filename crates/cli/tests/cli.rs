//! The command line as a user runs it: the real binary, real files, exit codes.

use std::process::Command;

fn cli(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_datum-sim-cli")).args(args).output().expect("the binary runs");
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into(), String::from_utf8_lossy(&o.stderr).into())
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("datum-sim-cli-test-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

/// Save an example, run it with a variable set, and read the CSV: the mass–spring–damper,
/// critically damped, settles at 1 without overshoot.
#[test]
fn run_writes_csv() {
    let model = tmp("msd.dsim");
    let (c, _, e) = cli(&["example", "msd", "--out", model.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let out = tmp("msd.csv");
    let (c, _, e) = cli(&["run", model.to_str().unwrap(), "--set", "zeta=1", "--stop", "20", "--rtol", "1e-9", "--out", out.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let text = std::fs::read_to_string(&out).unwrap();
    let rows: Vec<Vec<f64>> = text.lines().skip(1).map(|l| l.split(',').map(|x| x.parse().unwrap()).collect()).collect();
    assert!(text.lines().next().unwrap().starts_with("time"));
    let peak = rows.iter().map(|r| r[1]).fold(0.0, f64::max);
    assert!(peak <= 1.0 + 1e-6 && (rows.last().unwrap()[1] - 1.0).abs() < 1e-3, "peak {peak}");
}

/// Reduced JSON output, a summary to the terminal, and a sweep into a folder.
#[test]
fn json_summary_and_sweep() {
    let out = tmp("dc.json");
    let (c, _, e) = cli(&["run", "example:dcmotor", "--points", "100", "--out", out.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert!(v["t"].as_array().unwrap().len() <= 100 && !v["signals"].as_array().unwrap().is_empty());
    let (c, so, e) = cli(&["run", "example:dcmotor"]);
    assert_eq!(c, 0, "{e}");
    assert!(so.contains("final") && so.contains("time points"), "{so}");
    let dir = tmp("sweep");
    let (c, so, e) = cli(&["sweep", "example:msd", "--var", "zeta", "--values", "0.2,1", "--out", dir.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    assert!(dir.join("zeta=0.2.csv").exists() && dir.join("zeta=1.csv").exists(), "{so}");
}

/// Exit codes: 2 for a wrong command line, 1 for a model with errors; check and info.
#[test]
fn errors_and_exit_codes() {
    assert_eq!(cli(&["fly"]).0, 2);
    assert_eq!(cli(&["run"]).0, 2);
    assert_eq!(cli(&["run", "example:msd", "--bogus"]).0, 2);
    assert_eq!(cli(&["run", "example:nope"]).0, 2);
    let (c, _, e) = cli(&["run", "example:dcmotor", "--param", "PID:P=Kq"]);
    assert_eq!(c, 1, "an unknown name in a parameter is a model error: {e}");
    assert!(e.contains("Kq"), "{e}");
    let (c, so, _) = cli(&["check", "example:dcmotor"]);
    assert_eq!(c, 0);
    assert!(so.contains("ready to run"));
    let (c, so, _) = cli(&["info", "example:dcmotor"]);
    assert_eq!(c, 0);
    let v: serde_json::Value = serde_json::from_str(&so).unwrap();
    assert!(v["blocks"].as_array().unwrap().iter().any(|b| b["path"] == "PID"));
    let (c, so, _) = cli(&["--version"]);
    assert!(c == 0 && so.starts_with("datum-sim-cli "));
}

/// The JSON session Python uses: requests in, answers with ids out, errors as answers.
#[test]
fn serve_answers_each_line() {
    use std::io::Write;
    let mut p = Command::new(env!("CARGO_BIN_EXE_datum-sim-cli")).arg("serve").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    {
        let i = p.stdin.as_mut().unwrap();
        writeln!(i, r#"{{"id": 1, "cmd": "new", "example": "msd"}}"#).unwrap();
        writeln!(i, r#"{{"id": 2, "cmd": "run", "points": 50}}"#).unwrap();
        writeln!(i, r#"{{"id": 3, "cmd": "fly"}}"#).unwrap();
    }
    drop(p.stdin.take());
    let out = p.wait_with_output().unwrap();
    let lines: Vec<serde_json::Value> = String::from_utf8_lossy(&out.stdout).lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines.len(), 3);
    assert_eq!((lines[0]["id"].as_i64(), lines[0]["ok"].as_bool()), (Some(1), Some(true)));
    assert!(lines[1]["result"]["t"].as_array().unwrap().len() <= 50);
    assert_eq!((lines[2]["id"].as_i64(), lines[2]["ok"].as_bool()), (Some(3), Some(false)));
}

/// A study file (0.8.1) next to its model: every case runs, one CSV each and study.json; the
/// numbers are the engine's own; a missing case or a broken file exits 2.
#[test]
fn study_runs_its_cases() {
    let dir = tmp("study");
    std::fs::create_dir_all(&dir).unwrap();
    let model = dir.join("msd.dsim");
    assert_eq!(cli(&["example", "msd", "--out", model.to_str().unwrap()]).0, 0);
    let text = r#"{ "study": "Step and release", "model": "msd.dsim", "signals": ["Position"],
      "inputs": { "zeta": { "value": 0.2, "source": "specified", "ref": "test" } },
      "cases": [ { "name": "step", "stop": 10 }, { "name": "stiff spring", "stop": 10, "set": { "k": 40 } },
                 { "name": "release", "stop": 14, "from": "step", "params": { "Force": { "final": 0 } } } ] }"#;
    let file = dir.join("msd.dstudy");
    std::fs::write(&file, text).unwrap();
    let out = dir.join("out");
    let (c, so, e) = cli(&["study", file.to_str().unwrap(), "--out", out.to_str().unwrap()]);
    assert_eq!(c, 0, "{so}{e}");
    assert!(so.contains("case 'release': ran from 10 to 14 s") && so.contains("Started where case 'step' ended"), "{so}");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("summary.json")).unwrap()).unwrap();
    assert_eq!(v["cases"].as_array().unwrap().len(), 3);
    assert_eq!(v["cases"][1]["file"], "stiff-spring.csv");
    assert_eq!(v["inputs"]["zeta"]["source"], "specified");
    assert_eq!(v["pass"], true);
    // The same numbers as the engine's study run.
    let st = datum_core::study::Study::load(&file).unwrap();
    let runs = datum_core::study::run(&st, &dir, None).unwrap();
    for (c, f) in runs.iter().zip(["step.csv", "stiff-spring.csv", "release.csv"]) {
        let r = c.results.as_ref().unwrap();
        let csv = std::fs::read_to_string(out.join(f)).unwrap();
        let last: f64 = csv.lines().last().unwrap().split(',').nth(1).unwrap().parse().unwrap();
        let want = *r.y[r.chans.iter().position(|ch| ch.name == "Position").unwrap()].last().unwrap();
        assert_eq!(last, want, "{f}");
    }
    let (c, _, e) = cli(&["study", file.to_str().unwrap(), "--case", "release"]);
    assert_eq!(c, 0, "{e}");
    let (c, _, e) = cli(&["study", file.to_str().unwrap(), "--case", "nope"]);
    assert!(c == 2 && e.contains("No case called 'nope'"), "{e}");
    assert_eq!(cli(&["study", file.to_str().unwrap(), "--set", "k=1"]).0, 2);
    std::fs::write(dir.join("bad.dstudy"), r#"{ "model": "msd.dsim", "cases": [ { "name": "a", "set": { "nope": 1 } } ] }"#).unwrap();
    let (c, so, _) = cli(&["study", dir.join("bad.dstudy").to_str().unwrap()]);
    assert!(c == 2 && so.contains("'nope' is not a variable"), "{so}");
}

/// Checks (0.8.2): each printed with its value and limit; exit 0 when all pass, 1 when one fails,
/// 2 when one cannot be measured; summary.json holds every result.
#[test]
fn study_checks_set_the_exit_code() {
    let dir = tmp("checks");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, checks: &str| {
        let f = dir.join(name);
        std::fs::write(&f, format!(r#"{{ "model": "example:msd", "cases": [ {{ "name": "step", "stop": 10, "sim": {{ "max_step": 0.002 }}, "checks": {checks} }} ] }}"#)).unwrap();
        f
    };
    let good = write("good.dstudy", r#"[ { "signal": "Position", "kind": "final", "min": 0.99, "max": 1.01, "unit": "m" }, { "signal": "Position", "kind": "overshoot", "max": 55, "target": 1, "interval": [0.5, 10] } ]"#);
    let (c, so, e) = cli(&["study", good.to_str().unwrap()]);
    assert_eq!(c, 0, "{so}{e}");
    assert!(so.contains("Position final: 1") && so.contains(": pass") && so.contains("2 check(s) passed, 0 failed"), "{so}");
    let bad = write("bad.dstudy", r#"[ { "signal": "Position", "kind": "peak", "max": 1.5, "unit": "m" } ]"#);
    let out = dir.join("out");
    let (c, so, e) = cli(&["study", bad.to_str().unwrap(), "--out", out.to_str().unwrap()]);
    assert_eq!(c, 1, "{so}{e}");
    assert!(so.contains("Position peak: 1.52") && so.contains("limit ≤ 1.5 m: FAIL") && e.contains("0 check(s) passed, 1 failed"), "{so}{e}");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("summary.json")).unwrap()).unwrap();
    assert_eq!(v["pass"], false);
    assert_eq!(v["verdict"]["failed"], 1);
    let k = &v["cases"][0]["checks"][0];
    assert!(k["pass"] == false && k["limit"] == "≤ 1.5 m" && k["unit"] == "m" && (k["value"].as_f64().unwrap() - 1.5266).abs() < 2e-3 && k["at"].as_f64().is_some(), "{k}");
    let missing = write("missing.dstudy", r#"[ { "signal": "Speed", "kind": "peak", "max": 1 } ]"#);
    let (c, _, e) = cli(&["study", missing.to_str().unwrap()]);
    assert!(c == 2 && e.contains("could not be done"), "{e}");
    let wrong = write("wrong.dstudy", r#"[ { "signal": "Position", "kind": "wobble", "max": 1 } ]"#);
    let (c, _, e) = cli(&["study", wrong.to_str().unwrap()]);
    assert!(c == 2 && e.contains("Unknown check kind"), "{e}");
}

/// Baselines (0.8.3): save, compare with the same run (exit 0), then a changed gain fails at its
/// first point out of tolerance (exit 1).
#[test]
fn study_baseline_save_and_compare() {
    let dir = tmp("baseline");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("b.dstudy");
    let write = |gain: &str| std::fs::write(&f, format!(r#"{{ "model": "example:msd", "signals": ["Position"], "baseline": "base", "compare": {{ "rel": 0.001, "range": 0.001 }},
        "cases": [ {{ "name": "step", "stop": 5, "params": {{ "1/m": {{ "k": "{gain}" }} }} }} ] }}"#)).unwrap();
    write("1/m");
    let (c, so, e) = cli(&["study", f.to_str().unwrap(), "--save-baseline"]);
    assert_eq!(c, 0, "{so}{e}");
    assert!(so.contains("Saved the baseline of 1 case(s)") && dir.join("base").join("baseline.json").exists() && dir.join("base").join("step.csv").exists(), "{so}");
    let (c, so, e) = cli(&["study", f.to_str().unwrap()]);
    assert_eq!(c, 0, "{so}{e}");
    assert!(so.contains("Position baseline: largest difference 0") && so.contains(": pass"), "{so}");
    write("1.02/m");
    let (c, so, e) = cli(&["study", f.to_str().unwrap()]);
    assert_eq!(c, 1, "{so}{e}");
    assert!(so.contains("Position baseline: first out of tolerance at 0.") && so.contains("FAIL"), "{so}");
    // The report (0.8.6): the verdict, the failing comparison, and the signal drawn in the baseline's band.
    let rf = dir.join("report.html");
    let (c, so, e) = cli(&["study", f.to_str().unwrap(), "--report", rf.to_str().unwrap()]);
    assert_eq!(c, 1, "{so}{e}");
    let h = std::fs::read_to_string(&rf).unwrap();
    assert!(so.contains("Wrote the report") && h.contains(">FAIL</span>") && h.contains("Position · baseline") && h.contains("class=\"env\"") && h.contains("Compared with the baseline in 'base'"), "{so}");
}

/// Bundles (0.8.4): written with --bundle, rerun from the file alone elsewhere to the same verdict;
/// a bundle cannot save a baseline.
#[test]
fn study_bundle_reruns_elsewhere() {
    let dir = tmp("bundle");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("b.dstudy");
    std::fs::write(&f, r#"{ "study": "Spring", "model": "example:msd", "signals": ["Position"],
        "inputs": { "k": { "value": 10, "unit": "N/m", "source": "measured", "ref": "bench test 3" } },
        "cases": [ { "name": "step", "stop": 5, "checks": [ { "signal": "Position", "kind": "peak", "max": 1.4, "unit": "m" } ] } ] }"#).unwrap();
    let bf = dir.join("b.dbundle");
    let out = dir.join("out");
    let (c, so, e) = cli(&["study", f.to_str().unwrap(), "--bundle", bf.to_str().unwrap(), "--out", out.to_str().unwrap()]);
    assert_eq!(c, 1, "the peak check fails on purpose: {so}{e}");
    assert!(so.contains("Wrote the bundle") && bf.exists(), "{so}");
    // Provenance in the summary: k measured, with its reference; the others default.
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("summary.json")).unwrap()).unwrap();
    let prov = v["cases"][0]["provenance"].as_array().unwrap();
    assert!(prov.iter().any(|p| p["name"] == "k" && p["source"] == "measured" && p["ref"] == "bench test 3" && p["unit"] == "N/m"), "{prov:?}");
    assert!(prov.iter().any(|p| p["name"] == "zeta" && p["source"] == "default"));
    let away = tmp("bundle-away");
    let _ = std::fs::remove_dir_all(&away);
    std::fs::create_dir_all(&away).unwrap();
    std::fs::copy(&bf, away.join("b.dbundle")).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let (c, so, e) = cli(&["study", away.join("b.dbundle").to_str().unwrap()]);
    assert_eq!(c, 1, "{so}{e}");
    assert!(so.contains("every file matches its hash") && so.contains("The rerun gives the recorded verdict (0 check(s) passed, 1 failed)"), "{so}");
    let (c, _, e) = cli(&["study", away.join("b.dbundle").to_str().unwrap(), "--save-baseline"]);
    assert!(c == 2 && e.contains("reruns as it was made"), "{e}");
}

/// The run report (0.9.1): the thermostat's relay switches; each event names the relay and its
/// time, in order, and the counts agree with the solver's.
#[test]
fn run_report_lists_the_events() {
    let dir = tmp("runreport");
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("r.json");
    let (c, _, e) = cli(&["run", "example:thermostat", "--run-report", f.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    let ev = v["events"].as_array().unwrap();
    assert!(!ev.is_empty() && ev.len() as u64 == v["stats"]["events"].as_u64().unwrap(), "{v}");
    assert!(ev.iter().all(|x| x["kind"] == "Relay"), "{ev:?}");
    assert!(ev.windows(2).all(|w| w[0]["t"].as_f64() < w[1]["t"].as_f64()));
    assert!(e.contains("Wrote the run report") && v["solver"] == "rk45" && !v["rates"].as_array().unwrap().is_empty());
}

/// The run manifest (0.9.9): `--manifest` writes the model's SHA-256 and the engine's version.
#[test]
fn run_writes_a_manifest() {
    let dir = tmp("manifest");
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("m.json");
    let (c, _, e) = cli(&["run", "example:msd", "--manifest", f.to_str().unwrap()]);
    assert_eq!(c, 0, "{e}");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    assert!(v["model_sha256"].as_str().unwrap().len() == 64 && v["engine"] == env!("CARGO_PKG_VERSION") && v["settings"]["solver"] == "rk45" && e.contains("Wrote the manifest"), "{v}");
}

/// 0.9.13: a plant snapshot is checked: the good one lists its loops and unknowns, a changed one
/// is refused by its hash.
#[test]
fn plant_snapshots_are_checked() {
    let fx = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/exchange/fixtures");
    let (code, out, _) = cli(&["plant", fx.join("unknowns.dplant").to_str().unwrap()]);
    assert!(code == 0 && out.contains("LIC-201") && out.contains("unknown: ") && out.contains("action"), "{out}");
    let (code, out, _) = cli(&["plant", fx.join("bad-hash.dplant").to_str().unwrap()]);
    assert!(code == 1 && out.contains("hash does not match"), "{out}");
    // 0.9.16: a model not drafted from a plant has nothing to propose.
    let model = tmp("msd-p.dsim");
    assert_eq!(cli(&["example", "msd", "--out", model.to_str().unwrap()]).0, 0);
    let (code, _, err) = cli(&["propose", model.to_str().unwrap(), "--out", tmp("p.dproposal").to_str().unwrap()]);
    assert!(code == 1 && err.contains("not drafted from a plant snapshot"), "{err}");
}
