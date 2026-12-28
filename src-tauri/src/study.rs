//! Simulate › Studies (0.8.5): the window's side of a study file. The engine (datum_core::study,
//! checks, baseline, bundle) does the work; these commands open, save and run studies, keep the
//! last run's cases so one can be opened in the scopes, and read a baseline's envelope.

use crate::{pick, St, R};
use datum_core::compile::Results;
use datum_core::study::{self, Study};
use datum_core::{baseline, bundle};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

/// The last study run: its folder, the study, each case's results, and the bundle it came from.
#[derive(Default)]
pub struct Last {
    dir: PathBuf,
    st: Study,
    cases: Vec<(String, Arc<Results>)>,
    /// An opened bundle stays unpacked while it is the study shown.
    bundle: Option<Arc<bundle::Opened>>,
    /// The last run's report page (0.8.6), made when the run ends.
    report: String,
}

/// The study's folder: the study file's, else the open model's.
fn folder(path: Option<&str>, model: Option<&str>) -> PathBuf {
    path.or(model).and_then(|p| Path::new(p).parent().map(Path::to_path_buf)).unwrap_or_default()
}

/// A new study for the open model (saved first, so the study can name it).
#[tauri::command]
pub fn study_new(st: State<St>) -> R<Value> {
    let a = st.lock();
    let path = a.doc.path.clone().ok_or("Save the model first: a study names its model file.")?;
    let file = Path::new(&path).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    let s = json!({ "study": a.doc.m.name, "model": file, "inputs": {}, "signals": [],
        "cases": [ { "name": "base", "stop": a.doc.m.sim.stop, "checks": [] } ] });
    Ok(json!({ "text": serde_json::to_string_pretty(&s).unwrap_or_default(), "path": null }))
}

/// The open model's signals, before any run, so a new check can name one.
#[tauri::command]
pub fn study_signals(st: State<St>) -> Vec<String> {
    let a = st.lock();
    datum_core::compile::compile_with(&a.doc.m, crate::base_dir(&a).as_deref(), &std::collections::BTreeMap::new(), a.trusted)
        .map(|s| s.chans.iter().filter(|c| !c.probe).map(|c| c.name.clone()).collect())
        .unwrap_or_default()
}

/// Open a study (.dstudy) or a bundle (.dbundle); a bundle's files are checked against their hashes.
#[tauri::command]
pub async fn study_open(app: AppHandle, st: State<'_, St>, path: Option<String>) -> R<Option<Value>> {
    let Some(p) = path.map(PathBuf::from).or_else(|| pick(&app, "Study or bundle", &["dstudy", "dbundle"])) else { return Ok(None) };
    if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dbundle")) {
        let o = bundle::open(&p)?;
        let text = serde_json::to_string_pretty(&o.study).unwrap_or_default();
        let man = bundle::manifest_json(&o.manifest);
        st.lock().study = Last { dir: o.dir.clone(), st: o.study.clone(), cases: vec![], bundle: Some(Arc::new(o)), report: String::new() };
        return Ok(Some(json!({ "text": text, "path": p.display().to_string(), "bundle": man })));
    }
    let text = study::text_of(&p)?;
    Study::parse(&text)?;
    st.lock().study.bundle = None;
    // An example study has no file of its own: Save asks where.
    let path = (!p.to_string_lossy().starts_with("example:")).then(|| p.display().to_string());
    Ok(Some(json!({ "text": text, "path": path, "bundle": null })))
}

/// The example studies: id, name and notes.
#[tauri::command]
pub fn study_examples() -> Value {
    json!(study::examples().into_iter().map(|(id, name, notes)| json!({ "id": id, "name": name, "notes": notes })).collect::<Vec<_>>())
}

/// Save the study's text (checked first); without a path, ask where.
#[tauri::command]
pub async fn study_save(app: AppHandle, text: String, path: Option<String>, name: String) -> R<Option<String>> {
    let s = Study::parse(&text)?;
    let p = match path.filter(|p| !p.ends_with(".dbundle")) {
        Some(p) => PathBuf::from(p),
        None => match app.dialog().file().add_filter("Datum Sim study", &["dstudy"]).set_file_name(format!("{name}.dstudy")).blocking_save_file() {
            Some(f) => f.into_path().map_err(|e| e.to_string())?,
            None => return Ok(None),
        },
    };
    std::fs::write(&p, serde_json::to_string_pretty(&s).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("Could not save {}: {e}", p.display()))?;
    Ok(Some(p.display().to_string()))
}

/// Check a study's text without running it.
#[tauri::command]
pub fn study_check(text: String) -> R<()> {
    Study::parse(&text).map(|_| ())
}

/// Run a study (every case, or one with those it starts from). When the study's model is the
/// open model, its unsaved edits are used. `then`: "baseline" saves the runs as the baseline,
/// "bundle" writes a bundle (asking where). Returns the summary (verdict, cases, checks, notes,
/// provenance) without the data; `study_show` opens a case's run.
#[tauri::command]
pub async fn study_run(app: AppHandle, st: State<'_, St>, text: String, path: Option<String>, case: Option<String>, then: Option<String>, out: Option<String>) -> R<Value> {
    let mut s = Study::parse(&text)?;
    let (m, mpath, dir, opened, open_trusted) = {
        let a = st.lock();
        if a.run.running {
            return Err("Stop the running simulation first.".into());
        }
        let opened = a.study.bundle.clone().filter(|_| path.as_deref().is_some_and(|p| p.ends_with(".dbundle")));
        let dir = opened.as_ref().map(|o| o.dir.clone()).unwrap_or_else(|| folder(path.as_deref(), a.doc.path.as_deref()));
        (a.doc.m.clone(), a.doc.path.clone(), dir, opened, a.trusted)
    };
    let then = then.unwrap_or_default();
    if opened.is_some() && !then.is_empty() {
        return Err("A bundle reruns as it was made; save its study in a folder to change its baseline or make a new bundle.".into());
    }
    // The open model, when the study names its file.
    let same = |p: &str| std::fs::canonicalize(dir.join(s.model.trim())).ok().zip(std::fs::canonicalize(p).ok()).is_some_and(|(x, y)| x == y);
    let model = mpath.as_deref().filter(|p| opened.is_none() && same(p)).map(|p| (m.clone(), Some(PathBuf::from(p))));
    // Trust (0.8.9): the open model as the window holds it; an example; or a model file (a
    // bundle's too) whose text was trusted. Otherwise the error ends with the file's hash, and
    // the page offers to trust it.
    let (check, trusted, sha) = match &model {
        Some((m, _)) => (m.clone(), open_trusted, None),
        None => {
            let (m, p) = s.model(&dir)?;
            match p {
                None => (m, true, None),
                Some(p) => {
                    let text = std::fs::read_to_string(&p).unwrap_or_default();
                    (m, crate::trust::known(&app, &text), Some(datum_core::bundle::sha256_hex(text.as_bytes())))
                }
            }
        }
    };
    if let Err(e) = crate::py::ensure_for(&app, &check, trusted) {
        return Err(match (&sha, trusted) {
            (Some(h), false) => format!("{} [trust:{h}]", e.replace("Trust This Model (the bar above the diagram)", "Trust on this page")),
            _ => e,
        });
    }
    let keep = s.clone();
    if then == "baseline" {
        s.baseline.clear();
    }
    let runs = study::run_on(&s, &dir, case.as_deref(), model)?;
    let mut extra = json!({});
    match then.as_str() {
        "baseline" => {
            let f = study::save_baseline(&keep, &dir, &runs)?;
            extra["baseline"] = json!(f.display().to_string());
        }
        "bundle" => {
            let name = format!("{}.dbundle", if keep.study.trim().is_empty() { "study" } else { keep.study.trim() });
            // `out` (the smoke test) writes there without asking.
            let to = out.map(PathBuf::from).or_else(|| app.dialog().file().add_filter("Datum Sim bundle", &["dbundle"]).set_file_name(name).blocking_save_file().and_then(|f| f.into_path().ok()));
            if let Some(f) = to {
                let man = bundle::write(&keep, &dir, &runs, &f)?;
                extra["bundle"] = json!({ "path": f.display().to_string(), "files": man.files.len() + 1 });
            }
        }
        _ => {}
    }
    if let Some(o) = &opened {
        let (same, words) = bundle::compare_verdict(&o.manifest, &runs);
        extra["rerun"] = json!({ "same": same, "words": words });
    }
    let mut sum = study::summary_json(&s, &runs, &Default::default());
    sum["then"] = extra;
    sum["model_open"] = json!(mpath.as_deref().is_some_and(|p| opened.is_none() && same(p)));
    let report = datum_core::report::html(&s, &runs, &dir, &datum_core::report::now());
    let cases = runs.into_iter().filter_map(|c| c.results.ok().map(|r| (c.name, Arc::new(r)))).collect();
    let mut a = st.lock();
    a.study.dir = dir;
    a.study.st = s;
    a.study.cases = cases;
    a.study.report = report;
    Ok(sum)
}

/// The last study run's report page; with `save`, written where the person chooses (returns the path).
#[tauri::command]
pub async fn study_report(app: AppHandle, st: State<'_, St>, save: Option<bool>) -> R<Value> {
    let (html, name) = {
        let a = st.lock();
        (a.study.report.clone(), a.study.st.study.trim().to_string())
    };
    if html.is_empty() {
        return Err("Run the study first: the report is made from its last run.".into());
    }
    if save != Some(true) {
        return Ok(json!(html));
    }
    let name = format!("{} report.html", if name.is_empty() { "Study" } else { &name });
    let Some(f) = app.dialog().file().add_filter("Web page", &["html"]).set_file_name(name).blocking_save_file().and_then(|f| f.into_path().ok()) else { return Ok(Value::Null) };
    std::fs::write(&f, html).map_err(|e| format!("Could not write {}: {e}", f.display()))?;
    Ok(json!(f.display().to_string()))
}

/// Open a case of the last study run in the scopes: it becomes the current run (and is kept for
/// comparing, labelled with the case).
#[tauri::command]
pub fn study_show(st: State<St>, case: String) -> R<()> {
    let mut a = st.lock();
    if a.run.running {
        return Err("Stop the running simulation first.".into());
    }
    let r = a.study.cases.iter().find(|c| c.0 == case).map(|c| c.1.clone()).ok_or_else(|| format!("Case '{case}' has no run: run the study first."))?;
    a.run.count += 1;
    let n = a.run.count;
    a.run.history.push((n, format!("Study · {case}"), r.clone()));
    let extra = a.run.history.len().saturating_sub(crate::KEEP_RUNS + 1);
    a.run.history.drain(..extra);
    a.run.sweep = None;
    a.run.results = Some(r);
    Ok(())
}

/// A signal's tolerance envelope from the last study's baseline, reduced for drawing (each bucket
/// keeps its lowest low and highest high).
#[tauri::command]
pub fn study_envelope(st: State<St>, case: String, signal: String, buckets: usize) -> R<Value> {
    let (dir, name) = {
        let a = st.lock();
        (a.study.dir.clone(), a.study.st.baseline.trim().to_string())
    };
    if name.is_empty() {
        return Err("The study has no baseline.".into());
    }
    let bd = dir.join(name);
    let saved = baseline::load(&bd)?;
    let e = baseline::envelope(&bd, &saved, &case, &signal)?;
    let n = e.t.len();
    let k = n.div_ceil(buckets.clamp(50, 5000)).max(1);
    let (mut t, mut lo, mut hi) = (vec![], vec![], vec![]);
    for c in (0..n).step_by(k) {
        let end = (c + k).min(n);
        t.push(e.t[c]);
        lo.push(e.lo[c..end].iter().cloned().fold(f64::INFINITY, f64::min));
        hi.push(e.hi[c..end].iter().cloned().fold(f64::NEG_INFINITY, f64::max));
    }
    if let (Some(l), Some(tl)) = (n.checked_sub(1), t.last()) {
        if *tl < e.t[l] {
            t.push(e.t[l]);
            lo.push(e.lo[l]);
            hi.push(e.hi[l]);
        }
    }
    Ok(json!({ "t": t, "lo": lo, "hi": hi }))
}
