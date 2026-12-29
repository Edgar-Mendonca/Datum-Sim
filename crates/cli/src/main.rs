//! datum-sim-cli: Datum Sim without the window. Run, check and sweep models from scripts, batch
//! files and CI; `serve` speaks JSON lines for the Python API (py/datum_sim/api.py).
//! Exit codes: 0 done, 1 the model has errors, 2 the command line is wrong. For `study`: 0 every
//! check passed, 1 a check failed (or a bundle's rerun differs from its recorded verdict), 2 a
//! case or check could not be done or the file is wrong.

use datum_core::api::{self, Session};
use datum_core::compile;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const HELP: &str = "Datum Sim from the command line

USAGE
  datum-sim-cli run MODEL [options]       run a model; write results or print a summary;
                                          --run-report FILE.json writes what the solver
                                          did: steps, events with their blocks, rates;
                                          --manifest FILE.json writes what the run used:
                                          the model's and its files' SHA-256, versions
  datum-sim-cli sweep MODEL --var NAME --values 1,2,3 [options]
                                          run once per value of a model variable
  datum-sim-cli check MODEL               report errors and warnings (exit 1 on errors)
  datum-sim-cli info MODEL                blocks, parameters, variables, signals (JSON)
  datum-sim-cli plant FILE.dplant         check a plant snapshot from Datum Schema: its loops,
                                          what is known and unknown (exit 1 if refused)
  datum-sim-cli propose MODEL --out FILE.dproposal
                                          a proposal back to Datum Schema from a loop drafted
                                          from a snapshot: its tuning, and its action if the
                                          P&ID did not give it
  datum-sim-cli examples                  list the worked examples
  datum-sim-cli example ID --out FILE     save a worked example as a .dsim file
  datum-sim-cli study STUDY [--case NAME] [--out DIR] [--save-baseline] [--bundle FILE]
                    [--report FILE.html]
                                          run a study's cases (a .dstudy file) and their
                                          checks; with --out, one CSV per case and
                                          summary.json. Exit 0 all checks pass, 1 a check
                                          fails, 2 something could not be done.
                                          --save-baseline saves the runs as the study's
                                          baseline; later runs are compared with it.
                                          --bundle FILE.dbundle writes one file with the
                                          model, study, inputs, baseline and results;
                                          study FILE.dbundle reruns it (exit 1 when the
                                          verdict differs from the recorded one).
                                          --report FILE.html saves the report: verdict,
                                          checks, plots with their limits, provenance
  datum-sim-cli serve                     JSON requests on standard input, one per line
  datum-sim-cli --version

MODEL is a .dsim file, or example:ID for a worked example.

OPTIONS
  --set NAME=VALUE          set a model variable (repeat for more)
  --param BLOCK:KEY=VALUE   set a block parameter; BLOCK is its name or path (Motor/Gain)
  --start T  --stop T  --solver rk45|stiff|rk4|heun|euler  --step H  --rtol X  --atol X
  --all                     log every signal (not only those into scopes)
  --signals A,B             the signals to write (names as in the scope legends)
  --points N                reduce the results to about N time points (peaks kept)
  --out FILE                .csv (time first) or .json; for sweep, a folder
  --save FILE               save the model with the changes made by --set and --param

PYTHON
  A model's setup script runs before every run, sweep and check, as in the app. It uses
  DATUM_PYTHON, or the Python that comes with Datum Sim (unpacked the first time the app
  runs Python); without either, such a model stops and says so.

EXAMPLES
  datum-sim-cli run motor.dsim --set Kp=120 --stop 5 --out speed.csv
  datum-sim-cli sweep example:msd --var zeta --values 0.1,0.5,1 --out runs
  datum-sim-cli study motor.dstudy --out results
";

#[derive(Clone)]
struct Args {
    pos: Vec<String>,
    set: Vec<(String, String)>,
    param: Vec<(String, String, String)>,
    sim: serde_json::Map<String, Value>,
    signals: Vec<String>,
    points: usize,
    out: Option<String>,
    save: Option<String>,
    var: Option<String>,
    values: Vec<f64>,
    case: Option<String>,
    save_baseline: bool,
    bundle: Option<String>,
    report: Option<String>,
    run_report: Option<String>,
    manifest: Option<String>,
}

fn parse(argv: &[String]) -> Result<Args, String> {
    let mut a = Args { pos: vec![], set: vec![], param: vec![], sim: Default::default(), signals: vec![], points: 0, out: None, save: None, var: None, values: vec![], case: None, save_baseline: false, bundle: None, report: None, run_report: None, manifest: None };
    let mut i = 0;
    let val = |i: &mut usize, flag: &str| -> Result<String, String> {
        *i += 1;
        argv.get(*i).cloned().ok_or_else(|| format!("{flag} needs a value"))
    };
    while i < argv.len() {
        let f = argv[i].as_str();
        match f {
            "--set" => {
                let v = val(&mut i, f)?;
                let (k, x) = v.split_once('=').ok_or("--set takes NAME=VALUE")?;
                a.set.push((k.trim().into(), x.trim().into()));
            }
            "--param" => {
                let v = val(&mut i, f)?;
                let (bk, x) = v.split_once('=').ok_or("--param takes BLOCK:KEY=VALUE")?;
                let (b, k) = bk.rsplit_once(':').ok_or("--param takes BLOCK:KEY=VALUE")?;
                a.param.push((b.trim().into(), k.trim().into(), x.trim().into()));
            }
            "--start" | "--stop" | "--step" | "--rtol" | "--atol" => {
                let v = val(&mut i, f)?;
                let x: f64 = v.parse().map_err(|_| format!("{f} needs a number, not '{v}'"))?;
                a.sim.insert(f[2..].into(), json!(x));
            }
            "--solver" => {
                let v = val(&mut i, f)?;
                a.sim.insert("solver".into(), json!(v));
            }
            "--all" => {
                a.sim.insert("log_all".into(), json!(true));
            }
            "--signals" => a.signals = val(&mut i, f)?.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
            "--points" => a.points = val(&mut i, f)?.parse().map_err(|_| "--points needs a whole number")?,
            "--out" => a.out = Some(val(&mut i, f)?),
            "--save" => a.save = Some(val(&mut i, f)?),
            "--var" => a.var = Some(val(&mut i, f)?),
            "--case" => a.case = Some(val(&mut i, f)?),
            "--save-baseline" => a.save_baseline = true,
            "--bundle" => a.bundle = Some(val(&mut i, f)?),
            "--report" => a.report = Some(val(&mut i, f)?),
            "--run-report" => a.run_report = Some(val(&mut i, f)?),
            "--manifest" => a.manifest = Some(val(&mut i, f)?),
            "--values" => {
                a.values = datum_core::sweep::values(&val(&mut i, f)?).map_err(|e| format!("--values: {e}"))?;
            }
            "--version" | "--help" | "-h" => a.pos.push(f.to_string()),
            _ if f.starts_with("--") => return Err(format!("Unknown option {f}. Try datum-sim-cli help.")),
            _ => a.pos.push(f.to_string()),
        }
        i += 1;
    }
    Ok(a)
}

/// Open the model and apply --set, --param and the run settings.
fn session(a: &Args) -> Result<Session, (u8, String)> {
    let model = a.pos.get(1).ok_or((2, "Give a model: a .dsim file or example:ID".to_string()))?;
    let mut s = Session::new();
    if let Some(id) = model.strip_prefix("example:") {
        s.handle(&json!({ "cmd": "new", "example": id })).map_err(|e| (2, e))?;
    } else {
        s.open(Path::new(model)).map_err(|e| (2, e))?;
    }
    for (k, v) in &a.set {
        s.set_var(k, v).map_err(|e| (2, e))?;
    }
    for (b, k, v) in &a.param {
        s.set_param(b, k, v).map_err(|e| (2, format!("--param {b}:{k}: {e}")))?;
    }
    if !a.sim.is_empty() {
        s.set_sim(&Value::Object(a.sim.clone())).map_err(|e| (2, e))?;
    }
    if let Some(p) = &a.save {
        s.save(Path::new(p)).map_err(|e| (2, e))?;
    }
    Ok(s)
}

fn write_results(r: &compile::Results, a: &Args, out: &Path) -> Result<(), String> {
    let json_out = out.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("json"));
    let text = if json_out {
        api::results_json(r, &a.signals, a.points)?.to_string()
    } else {
        let cols = api::pick(r, &a.signals)?;
        if a.points > 0 {
            // CSV of the reduced results.
            let v = api::results_json(r, &a.signals, a.points)?;
            let t = v["t"].as_array().cloned().unwrap_or_default();
            let sig = v["signals"].as_array().cloned().unwrap_or_default();
            let mut s = String::from("time");
            for x in &sig {
                s.push(',');
                s.push_str(&csv_field(x["name"].as_str().unwrap_or("")));
            }
            s.push('\n');
            for (i, tt) in t.iter().enumerate() {
                s.push_str(&tt.to_string());
                for x in &sig {
                    s.push(',');
                    s.push_str(&x["y"][i].to_string());
                }
                s.push('\n');
            }
            s
        } else {
            compile::csv(r, &cols)
        }
    };
    std::fs::write(out, text).map_err(|e| format!("Could not write {}: {e}", out.display()))
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
}

fn summary(r: &compile::Results, a: &Args) -> Result<(), String> {
    let cols = api::pick(r, &a.signals)?;
    println!("{} time points, {} steps, {} events, {:.0} ms", r.t.len(), r.stats.steps, r.stats.events, r.stats.ms);
    if let Some(s) = &r.inputs.setup {
        let set: Vec<String> = s.set.iter().map(|(k, v)| format!("{k} = {v}")).collect();
        println!("setup script '{}': {}", s.name, if set.is_empty() { "no model variable changed".to_string() } else { set.join(", ") });
    }
    for c in cols {
        let y = &r.y[c];
        let (lo, hi) = y.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        println!("  {:<40} final {:<14.6} min {:<14.6} max {:.6}", r.chans[c].name, y.last().cloned().unwrap_or(f64::NAN), lo, hi);
    }
    Ok(())
}

fn real_main() -> Result<(), (u8, String)> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let a = parse(&argv).map_err(|e| (2, e))?;
    match a.pos.first().map(String::as_str) {
        None | Some("help") | Some("-h") | Some("--help") => {
            print!("{HELP}");
            Ok(())
        }
        Some("--version") | Some("version") => {
            println!("datum-sim-cli {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("examples") => {
            for e in datum_core::examples::list() {
                println!("{:<12} {}", e.id, e.name);
            }
            Ok(())
        }
        Some("example") => {
            let id = a.pos.get(1).ok_or((2, "Give an example id (see: datum-sim-cli examples)".to_string()))?;
            let out = a.out.as_ref().ok_or((2, "example needs --out FILE.dsim".to_string()))?;
            let mut s = Session::new();
            s.handle(&json!({ "cmd": "new", "example": id })).map_err(|e| (2, e))?;
            s.save(Path::new(out)).map_err(|e| (1, e))
        }
        Some("check") => {
            let mut s = session(&a)?;
            let v = s.handle(&json!({ "cmd": "check" })).map_err(|e| (1, e))?;
            for i in v["issues"].as_array().into_iter().flatten() {
                println!("{} {}", if i["warn"].as_bool() == Some(true) { "warning:" } else { "error:  " }, i["msg"].as_str().unwrap_or(""));
            }
            if v["ok"].as_bool() == Some(true) {
                println!("The model is ready to run.");
                Ok(())
            } else {
                Err((1, "The model has errors.".into()))
            }
        }
        Some("propose") => {
            let out = a.out.as_ref().ok_or((2, "propose needs --out FILE.dproposal".to_string()))?;
            let mut s = session(&a)?;
            let v = s.handle(&json!({ "cmd": "propose" })).map_err(|e| (1, e))?;
            std::fs::write(out, serde_json::to_string_pretty(&v).unwrap_or_default() + "\n").map_err(|e| (1, format!("Could not write {out}: {e}")))?;
            for i in v["items"].as_array().into_iter().flatten() {
                let vals: Vec<String> = i["values"].as_array().into_iter().flatten().map(|x| format!("{} = {}", x["name"].as_str().unwrap_or(""), x["value"])).collect();
                println!("{} {}: {}", i["tag"].as_str().unwrap_or(""), i["kind"].as_str().unwrap_or(""), vals.join(", "));
            }
            Ok(())
        }
        Some("plant") => {
            let f = a.pos.get(1).ok_or((2, "Give a plant snapshot (.dplant)".to_string()))?;
            let text = std::fs::read_to_string(f).map_err(|e| (1, format!("Could not read {f}: {e}")))?;
            match datum_core::plant::read(&text) {
                Ok(p) => {
                    println!("{} {} (project {}, revision {}), {} loop(s):", p.source.app, p.source.app_version, p.source.project_uid, p.source.revision, p.loops.len());
                    for l in &p.loops {
                        let tags: Vec<&str> = l.instruments.iter().map(|i| i.tag.as_str()).collect();
                        let u = l.unknown();
                        println!("  {}: {}; {}", l.key, tags.join(", "), if u.is_empty() { "everything a model needs is known".to_string() } else { format!("unknown: {}", u.join("; ")) });
                    }
                    Ok(())
                }
                Err(e) => {
                    for x in &e {
                        println!("error:   {x}");
                    }
                    Err((1, "The snapshot was refused.".into()))
                }
            }
        }
        Some("info") => {
            let mut s = session(&a)?;
            let v = s.handle(&json!({ "cmd": "info" })).map_err(|e| (1, e))?;
            println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
            Ok(())
        }
        Some("run") => {
            let s = session(&a)?;
            let r = s.run(&Default::default()).map_err(|e| (1, e))?;
            // The run report (0.9.1): what the solver did, the event timeline, the rates.
            if let Some(f) = &a.run_report {
                std::fs::write(f, serde_json::to_string_pretty(&datum_core::compile::RunReport::of(&r)).unwrap_or_default()).map_err(|e| (1, format!("Could not write {f}: {e}")))?;
                eprintln!("Wrote the run report {f} ({} events)", r.events.len() as u64 + r.events_dropped);
            }
            // The run manifest (0.9.9): what the run used, with hashes and versions.
            if let Some(f) = &a.manifest {
                let m = datum_core::manifest::of(&s.doc.m, s.path().as_deref(), &r);
                std::fs::write(f, serde_json::to_string_pretty(&m).unwrap_or_default()).map_err(|e| (1, format!("Could not write {f}: {e}")))?;
                eprintln!("Wrote the manifest {f}");
            }
            match &a.out {
                Some(o) => {
                    write_results(&r, &a, Path::new(o)).map_err(|e| (1, e))?;
                    eprintln!("Wrote {o} ({} time points)", r.t.len());
                    Ok(())
                }
                None => summary(&r, &a).map_err(|e| (1, e)),
            }
        }
        Some("sweep") => {
            let s = session(&a)?;
            let var = a.var.clone().ok_or((2, "sweep needs --var NAME".to_string()))?;
            if a.values.is_empty() {
                return Err((2, "sweep needs --values 1,2,3".into()));
            }
            let runs = datum_core::sweep::sweep(&s.doc.m, s.base().as_deref(), &var, &a.values).map_err(|e| (1, e.iter().map(|i| i.msg.clone()).collect::<Vec<_>>().join("\n")))?;
            for (v, r) in a.values.iter().zip(&runs) {
                println!("{var} = {v}");
                match &a.out {
                    Some(dir) => {
                        std::fs::create_dir_all(dir).map_err(|e| (1, format!("Could not make {dir}: {e}")))?;
                        let f = Path::new(dir).join(format!("{var}={v}.csv"));
                        write_results(r, &a, &f).map_err(|e| (1, e))?;
                        println!("  wrote {}", f.display());
                    }
                    None => summary(r, &a).map_err(|e| (1, e))?,
                }
            }
            Ok(())
        }
        Some("study") => study(&a),
        Some("serve") => {
            let mut s = Session::new();
            let stdin = std::io::stdin();
            let mut out = std::io::stdout().lock();
            for line in stdin.lock().lines() {
                let Ok(line) = line else { break };
                if line.trim().is_empty() {
                    continue;
                }
                let _ = writeln!(out, "{}", s.answer(&line));
                let _ = out.flush();
            }
            Ok(())
        }
        Some(c) => Err((2, format!("Unknown command '{c}'. Try datum-sim-cli help."))),
    }
}

/// Run a study file's cases (0.8.1) and their checks (0.8.2): a line per case and check; with
/// --out, a CSV per case and summary.json. The exit code is the verdict's.
fn study(a: &Args) -> Result<(), (u8, String)> {
    use datum_core::{bundle, study};
    let file = a.pos.get(1).ok_or((2, "Give a study file (.dstudy) or a bundle (.dbundle)".to_string()))?;
    if !a.set.is_empty() || !a.param.is_empty() || !a.sim.is_empty() {
        return Err((2, "A study takes its values and settings from the study file; edit its cases instead of using --set, --param or run settings.".into()));
    }
    let path = Path::new(file);
    // A bundle (0.8.4): unpacked into its own folder with every hash checked, then run from there.
    let opened = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("dbundle")) {
        let o = bundle::open(path).map_err(|e| (2, e))?;
        println!("Bundle '{}', made by Datum Sim {}: every file matches its hash.", o.manifest.study, o.manifest.engine);
        Some(o)
    } else {
        None
    };
    if opened.is_some() && (a.save_baseline || a.bundle.is_some()) {
        return Err((2, "A bundle reruns as it was made; open its study from a folder to change its baseline or make a new bundle.".into()));
    }
    let (mut st, dir) = match &opened {
        Some(o) => (o.study.clone(), o.dir.clone()),
        None => (study::Study::load(path).map_err(|e| (2, e))?, path.parent().map(Path::to_path_buf).unwrap_or_default()),
    };
    // Saving a baseline runs without comparing with the old one.
    let keep = st.clone();
    if a.save_baseline {
        st.baseline.clear();
    }
    let mut b = a.clone();
    if b.signals.is_empty() {
        b.signals = st.signals.clone();
    }
    let runs = study::run(&st, &dir, a.case.as_deref()).map_err(|e| (2, e))?;
    let out = a.out.as_ref().map(PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).map_err(|e| (2, format!("Could not make {}: {e}", o.display())))?;
    }
    let mut files = std::collections::BTreeMap::new();
    let mut failed = 0;
    for c in &runs {
        match &c.results {
            Ok(r) => {
                println!("case '{}': ran from {} to {} s, {} time points, {} steps, {} events", c.name, c.start, r.t.last().cloned().unwrap_or(c.start), r.t.len(), r.stats.steps, r.stats.events);
                if let Some(o) = &out {
                    let f = o.join(format!("{}.csv", study::slug(&c.name)));
                    write_results(r, &b, &f).map_err(|e| (2, format!("Case '{}': {e}", c.name)))?;
                    files.insert(c.name.clone(), f.file_name().unwrap_or_default().to_string_lossy().into_owned());
                }
            }
            Err(e) => {
                failed += 1;
                println!("case '{}': could not run: {e}", c.name);
            }
        }
        for n in &c.notes {
            println!("  {n}");
        }
        for k in &c.checks {
            println!("  {}", k.text);
        }
    }
    if a.save_baseline {
        let f = study::save_baseline(&keep, &dir, &runs).map_err(|e| (2, e))?;
        println!("Saved the baseline of {} case(s) in {}", runs.iter().filter(|r| r.results.is_ok()).count(), f.display());
        if keep.baseline.trim().is_empty() {
            println!("  Add \"baseline\": \"baseline\" to the study file to compare later runs with it.");
        }
    }
    let v = study::Verdict::of(&runs);
    if let Some(o) = &out {
        let f = o.join("summary.json");
        std::fs::write(&f, serde_json::to_string_pretty(&study::summary_json(&st, &runs, &files)).unwrap_or_default()).map_err(|e| (2, format!("Could not write {}: {e}", f.display())))?;
        eprintln!("Wrote {} case file(s) and {}", runs.len() - failed, f.display());
    }
    if let Some(rf) = &a.report {
        std::fs::write(rf, datum_core::report::html(&st, &runs, &dir, &datum_core::report::now())).map_err(|e| (2, format!("Could not write {rf}: {e}")))?;
        println!("Wrote the report {rf}");
    }
    if let Some(bf) = &a.bundle {
        let man = bundle::write(&keep, &dir, &runs, Path::new(bf)).map_err(|e| (2, e))?;
        println!("Wrote the bundle {bf}: {} files, each with its SHA-256.", man.files.len() + 1);
    }
    let mut words = v.words();
    if failed > 0 {
        words += &format!("; {failed} of {} case(s) could not run", runs.len());
    }
    let mut code = v.code();
    if let Some(o) = &opened {
        let (same, w) = bundle::compare_verdict(&o.manifest, &runs);
        println!("{w}");
        if !same {
            code = code.max(1);
        }
    }
    match code {
        0 => {
            println!("{words}");
            Ok(())
        }
        c => Err((c, words)),
    }
}

/// Where the installed app keeps its Python (Windows): the runtime it unpacks into the user's data
/// folder the first time it needs Python (`runtime/N/python.exe`, N from py/runtime.txt).
fn installed_python() -> Option<PathBuf> {
    let n = include_str!("../../../py/runtime.txt").trim();
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(local).join("com.edgarmendonca.datumsim").join("runtime").join(n).join("python.exe"))
}

/// A script from beside this program (the installed app) or from the repository.
fn script(name: &str) -> PathBuf {
    let here = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("py").join(name))).filter(|p| p.exists());
    here.unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../py").join(name))
}

/// Python for the engine (0.6.11): DATUM_PYTHON, else the Python that comes with the installed app.
/// Setup scripts use only these, so a model's inputs here are the app's; without one, a model with
/// a setup script stops and says why. The Python block also falls back to the python on the PATH.
fn set_python() {
    let own = std::env::var_os("DATUM_PYTHON").map(PathBuf::from).or_else(|| installed_python().filter(|p| p.exists()));
    match &own {
        Some(py) => datum_core::setup::set_python(py.clone(), script("setup_runner.py")),
        None => datum_core::setup::set_missing(format!(
            "The command line runs setup scripts with the Python that comes with Datum Sim, and found none{}. Open Datum Sim and run this model once (the app unpacks its Python then), or set DATUM_PYTHON to a Python with numpy.",
            installed_python().map(|p| format!(" at {}", p.display())).unwrap_or_default()
        )),
    }
    let python = own.unwrap_or_else(|| (if cfg!(windows) { "python" } else { "python3" }).into());
    datum_core::pyblock::set_python(python, script("pyblock.py"));
}

fn main() -> ExitCode {
    set_python();
    match real_main() {
        Ok(()) => ExitCode::SUCCESS,
        Err((code, msg)) => {
            eprintln!("{msg}");
            ExitCode::from(code)
        }
    }
}
