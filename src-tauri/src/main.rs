//! Datum Sim desktop shell: owns the open model, files, options and recovery, runs simulations on
//! a worker thread (streaming to the scopes), and talks to the window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod console;
mod control;
mod py;
mod runtime;
mod smoke;
mod study;
mod trust;
mod update;

use datum_core::compile::{self, Control, Issue, Results};
use datum_core::doc::{Doc, Op};
use datum_core::model::{self, Model, SimSettings, Var};
use datum_core::{blocks, examples, sweep, view};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Options {
    /// Minutes between recovery saves; 0 turns them off.
    autosave: u32,
    beta: bool,
    /// auto, light or dark.
    theme: String,
    open_last: bool,
    /// Defaults for new models.
    solver: String,
    stop: f64,
    /// Snap blocks to the grid while dragging.
    snap: bool,
    grid: bool,
    paper: String,
    landscape: bool,
    company: String,
    /// The My blocks folder ("" = the app's own data folder).
    blocks_dir: String,
}

impl Default for Options {
    fn default() -> Self {
        Self { autosave: 5, beta: false, theme: "auto".into(), open_last: false, solver: "rk45".into(), stop: 10.0, snap: true, grid: true, paper: "A4".into(), landscape: true, company: String::new(), blocks_dir: String::new() }
    }
}

/// The last run, shared with the run thread.
#[derive(Default)]
struct RunState {
    ctl: Arc<Control>,
    running: bool,
    results: Option<Arc<Results>>,
    sweep: Option<(String, Vec<f64>, Vec<Arc<Results>>)>,
    /// Bumped when a run starts, so a late finish of an older run is ignored.
    gen: u64,
    /// The last runs kept for comparing (newest last): (number, label, results).
    history: Vec<(u64, String, Arc<Results>)>,
    count: u64,
    /// Variable values changed live during the present run (live tuning).
    live: BTreeMap<String, f64>,
    /// The model as the last run started (its manifest describes this, not later edits; 0.9.9).
    ran: Option<(Model, Option<String>)>,
}

/// How many earlier runs are kept for comparing.
const KEEP_RUNS: usize = 5;

struct App {
    doc: Doc,
    opts: Options,
    clip: String,
    run: RunState,
    /// The last study run (0.8.5).
    study: study::Last,
    /// The person trusts the open model's Python (0.8.9, `trust.rs`).
    trusted: bool,
}

struct St(Mutex<App>);

impl St {
    /// A command that panicked must not lock every later one out, so a poisoned lock is reused.
    fn lock(&self) -> std::sync::MutexGuard<'_, App> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}
type R<T> = Result<T, String>;

/// What the window needs after every change.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Out {
    name: String,
    notes: String,
    vars: Vec<Var>,
    sim: SimSettings,
    ops: Vec<model::OpPoint>,
    scripts: Vec<model::Script>,
    path: Option<String>,
    dirty: bool,
    undo: bool,
    redo: bool,
    clip: bool,
    running: bool,
    rev: u64,
    created: Vec<u32>,
    /// The Python the model would run, and whether it may (0.8.9).
    code: Vec<String>,
    trusted: bool,
    /// What reading the file repaired, sent once when it opens (0.8.10).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    repaired: Vec<String>,
}

fn out(a: &App) -> Out {
    let m = &a.doc.m;
    Out {
        name: m.name.clone(),
        notes: m.notes.clone(),
        vars: m.vars.clone(),
        sim: m.sim.clone(),
        ops: m.ops.clone(),
        scripts: m.scripts.clone(),
        path: a.doc.path.clone(),
        dirty: a.doc.dirty,
        undo: a.doc.can_undo(),
        redo: a.doc.can_redo(),
        clip: !a.clip.is_empty(),
        running: a.run.running,
        rev: m.next as u64 * 7919 + a.doc.can_undo() as u64,
        created: vec![],
        code: compile::code_in(m),
        trusted: a.trusted,
        repaired: vec![],
    }
}

fn dir(app: &AppHandle, data: bool) -> Option<PathBuf> {
    let d = if data { app.path().app_data_dir() } else { app.path().app_config_dir() }.ok()?;
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}

fn base_dir(a: &App) -> Option<PathBuf> {
    a.doc.path.as_ref().and_then(|p| Path::new(p).parent().map(Path::to_path_buf))
}

fn fresh(a: &App, mut m: Model) -> Model {
    if m.root.blocks.is_empty() {
        m.sim.solver = a.opts.solver.clone();
        if a.opts.stop > 0.0 {
            m.sim.stop = a.opts.stop;
        }
    }
    m
}

// ---------------------------------------------------------------- the model

#[tauri::command]
fn state(st: State<St>) -> Out {
    out(&st.lock())
}

#[derive(Serialize)]
struct Library {
    cats: &'static [&'static str],
    blocks: Vec<blocks::Def>,
    colours: &'static [(&'static str, &'static str)],
}

#[tauri::command]
fn library() -> Library {
    Library { cats: blocks::CATS, blocks: blocks::library(), colours: blocks::COLOURS }
}

#[tauri::command]
fn diagram(st: State<St>, parent: u32) -> R<view::View> {
    view::view(&st.lock().doc.m, parent).ok_or_else(|| "That diagram no longer exists.".into())
}

#[tauri::command]
fn apply(st: State<St>, op: Op) -> R<Out> {
    let mut a = st.lock();
    let created = a.doc.apply(op)?;
    let mut o = out(&a);
    o.created = created;
    Ok(o)
}

#[tauri::command]
fn history(st: State<St>, redo: bool) -> Out {
    let mut a = st.lock();
    if redo {
        a.doc.redo();
    } else {
        a.doc.undo();
    }
    out(&a)
}

#[tauri::command]
fn copy(st: State<St>, ids: Vec<u32>) -> bool {
    let mut a = st.lock();
    let c = a.doc.copy(&ids);
    let ok = !c.is_empty();
    if ok {
        a.clip = c;
    }
    ok
}

#[tauri::command]
fn paste(st: State<St>, parent: u32, dx: f64, dy: f64) -> R<Out> {
    let mut a = st.lock();
    let clip = a.clip.clone();
    if clip.is_empty() {
        return Err("Nothing to paste.".into());
    }
    let created = a.doc.apply(Op::Paste { parent, clip, dx, dy })?;
    let mut o = out(&a);
    o.created = created;
    Ok(o)
}

#[tauri::command]
fn examples_list() -> Vec<examples::Example> {
    examples::list()
}

#[tauri::command]
fn new_model(st: State<St>, example: Option<String>) -> R<Out> {
    let mut a = st.lock();
    if a.run.running {
        return Err("Stop the running simulation first.".into());
    }
    // Model::new (named, ids from 1), not Model::default.
    let m = match example.as_deref().and_then(examples::get) {
        Some(m) => m,
        None => Model::new(),
    };
    let m = fresh(&a, m);
    a.doc = Doc::new(m);
    a.trusted = true;
    a.run.results = None;
    a.run.sweep = None;
    Ok(out(&a))
}

/// Check the model without running it: errors and warnings, each pointing at its block. The setup
/// script runs as it would before a run (0.6.11).
#[tauri::command]
async fn check(app: AppHandle, st: State<'_, St>) -> R<Vec<Issue>> {
    let (m, base, trusted) = {
        let a = st.lock();
        (a.doc.m.clone(), base_dir(&a), a.trusted)
    };
    // A model not trusted yet is checked without running its setup script (0.8.9).
    let code = compile::code_in(&m);
    let setup = trusted || code.is_empty();
    if setup {
        if let Err(e) = py::ensure_for(&app, &m, true) {
            return Ok(vec![Issue { id: 0, msg: e, warn: false }]);
        }
    }
    let mut issues = match compile::compile_with(&m, base.as_deref(), &BTreeMap::new(), setup) {
        Ok(s) => s.warnings,
        Err(e) => e,
    };
    if !setup {
        issues.push(Issue { id: 0, msg: format!("Checked without running the model's Python ({}): trust the model to run it.", code.join(", ")), warn: true });
    }
    Ok(issues)
}

// ---------------------------------------------------------------- My blocks

/// A saved block in the My blocks folder: one `.dsimblock` file (a library clip and a few words).
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct MyBlockFile {
    format: u32,
    name: String,
    what: String,
    clip: String,
}

#[derive(Serialize)]
struct MyBlock {
    file: String,
    name: String,
    what: String,
}

fn blocks_dir(app: &AppHandle, a: &App) -> Result<PathBuf, String> {
    let d = if a.opts.blocks_dir.trim().is_empty() { dir(app, true).ok_or("No data folder.")?.join("blocks") } else { PathBuf::from(a.opts.blocks_dir.trim()) };
    std::fs::create_dir_all(&d).map_err(|e| format!("Could not use the My blocks folder {}: {e}", d.display()))?;
    Ok(d)
}

/// The blocks in the My blocks folder, by name.
#[tauri::command]
fn myblocks(app: AppHandle, st: State<St>) -> R<Vec<MyBlock>> {
    let d = blocks_dir(&app, &st.lock())?;
    let mut out = vec![];
    for e in std::fs::read_dir(&d).map_err(|e| e.to_string())?.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("dsimblock") {
            continue;
        }
        let Ok(f) = std::fs::read_to_string(&p).map_err(|_| ()).and_then(|t| serde_json::from_str::<MyBlockFile>(&t).map_err(|_| ())) else { continue };
        out.push(MyBlock { file: p.display().to_string(), name: f.name, what: f.what });
    }
    out.sort_by_key(|b| b.name.to_lowercase());
    Ok(out)
}

/// Save a subsystem (masked or not) to My blocks under a name.
#[tauri::command]
fn save_myblock(app: AppHandle, st: State<St>, id: u32, name: String) -> R<String> {
    let a = st.lock();
    let name = name.trim().to_string();
    if name.is_empty() || name.len() > 80 || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
        return Err("Give the block a name without / \\ : * ? \" < > |.".into());
    }
    let clip = a.doc.block_clip(id)?;
    let what = a.doc.m.block(id).and_then(|b| b.mask.as_ref().map(|m| m.help.clone())).unwrap_or_default();
    let path = blocks_dir(&app, &a)?.join(format!("{name}.dsimblock"));
    let f = MyBlockFile { format: 1, name: name.clone(), what, clip };
    std::fs::write(&path, serde_json::to_string_pretty(&f).unwrap_or_default()).map_err(|e| format!("Could not save {}: {e}", path.display()))?;
    Ok(path.display().to_string())
}

/// Put a copy of a saved block into the open diagram with its corner at (x, y).
#[tauri::command]
fn add_myblock(st: State<St>, file: String, parent: u32, x: f64, y: f64) -> R<Out> {
    let text = std::fs::read_to_string(&file).map_err(|e| format!("Could not read {file}: {e}"))?;
    let f: MyBlockFile = serde_json::from_str(&text).map_err(|_| format!("{file} is not a saved Datum Sim block."))?;
    let mut a = st.lock();
    if a.run.running {
        return Err("Stop the running simulation first.".into());
    }
    let created = a.doc.apply(Op::Paste { parent, clip: f.clip, dx: x, dy: y })?;
    let mut o = out(&a);
    o.created = created;
    Ok(o)
}

/// Remove a saved block from My blocks (models that use it keep their copy).
#[tauri::command]
fn delete_myblock(app: AppHandle, st: State<St>, file: String) -> R<()> {
    let d = blocks_dir(&app, &st.lock())?;
    let p = PathBuf::from(&file);
    if p.parent() != Some(d.as_path()) || p.extension().and_then(|x| x.to_str()) != Some("dsimblock") {
        return Err("That file is not in the My blocks folder.".into());
    }
    std::fs::remove_file(&p).map_err(|e| format!("Could not remove {}: {e}", p.display()))
}

/// Blocks (and named signals) anywhere in the model, for Find.
#[tauri::command]
fn find(st: State<St>, q: String) -> Vec<view::Hit> {
    view::find(&st.lock().doc.m, &q)
}

/// The last run's report (0.9.1): solver, steps, the event timeline, rates, notes; with its
/// manifest (0.9.9): what the run used, with hashes and versions.
#[tauri::command]
fn run_report(st: State<St>) -> Option<Value> {
    let a = st.lock();
    let r = a.run.results.as_ref()?;
    let mut v = serde_json::to_value(compile::RunReport::of(r)).ok()?;
    let (m, p) = a.run.ran.clone().unwrap_or_else(|| (a.doc.m.clone(), a.doc.path.clone()));
    v["manifest"] = serde_json::to_value(datum_core::manifest::of(&m, p.as_deref().map(Path::new), r)).ok()?;
    Some(v)
}

/// Each block's sample-time rate, for the sample-time colours (empty while the model has errors).
#[tauri::command]
fn rates(st: State<St>) -> Vec<compile::RateView> {
    let a = st.lock();
    compile::compile_with(&a.doc.m, base_dir(&a).as_deref(), &BTreeMap::new(), a.trusted).map(|s| compile::rate_view(&a.doc.m, &s)).unwrap_or_default()
}

// ---------------------------------------------------------------- files

fn pick(app: &AppHandle, name: &str, exts: &[&str]) -> Option<PathBuf> {
    app.dialog().file().add_filter(name, exts).blocking_pick_file().and_then(|f| f.into_path().ok())
}

#[tauri::command]
async fn open(app: AppHandle, st: State<'_, St>, path: Option<String>) -> R<Option<Out>> {
    let Some(path) = path.map(PathBuf::from).or_else(|| pick(&app, "Datum Sim model", &["dsim"])) else { return Ok(None) };
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Could not open {}: {e}", path.display()))?;
    let m = model::from_json(&text)?;
    remember(&app, &path);
    let trusted = compile::code_in(&m).is_empty() || trust::known(&app, &text);
    let mut a = st.lock();
    if a.run.running {
        return Err("Stop the running simulation first.".into());
    }
    a.doc = Doc::new(m);
    a.trusted = trusted;
    a.doc.path = Some(path.display().to_string());
    a.run.results = None;
    a.run.sweep = None;
    let mut o = out(&a);
    o.repaired = a.doc.m.repaired.clone();
    Ok(Some(o))
}

/// Model › Plant Loop (0.9.14): a plant snapshot from Datum Schema. Without `key`, pick the file
/// and answer a preview (its source and loops, each with what is known and unknown); with `key`,
/// replace the model by a draft of that loop (unsaved, so Save asks where).
#[tauri::command]
async fn plant_open(app: AppHandle, st: State<'_, St>, path: Option<String>, key: Option<String>, update: Option<bool>) -> R<Option<Value>> {
    let Some(path) = path.map(PathBuf::from).or_else(|| pick(&app, "Plant snapshot", &["dplant"])) else { return Ok(None) };
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Could not open {}: {e}", path.display()))?;
    let p = datum_core::plant::read(&text).map_err(|e| e.join("\n"))?;
    let file = path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    // A later snapshot of the open draft's plant (0.9.15): the changes, applied as one edit.
    if update == Some(true) {
        let mut a = st.lock();
        if a.run.running {
            return Err("Stop the running simulation first.".into());
        }
        let mut m = a.doc.m.clone();
        let done = datum_core::plant::update(&mut m, &p)?;
        a.doc.replace(m);
        return Ok(Some(json!({ "out": out(&a), "notes": done })));
    }
    let Some(key) = key else {
        let loops: Vec<Value> = p.loops.iter().map(|l| json!({ "key": l.key, "measured": l.measured, "tags": l.instruments.iter().map(|i| &i.tag).collect::<Vec<_>>(), "action": l.action, "unknown": l.unknown() })).collect();
        let a = st.lock();
        let diff = a.doc.m.plant.as_ref().filter(|k| k.project_uid == p.source.project_uid).and_then(|_| datum_core::plant::compare(&a.doc.m, &p).ok());
        let draft = a.doc.m.plant.as_ref().map(|k| k.key.clone());
        return Ok(Some(json!({ "path": path.display().to_string(), "file": file, "source": p.source, "loops": loops, "diff": diff, "draft": draft })));
    };
    let (m, notes) = datum_core::plant::draft(&p, &key)?;
    let mut a = st.lock();
    if a.run.running {
        return Err("Stop the running simulation first.".into());
    }
    let m = fresh(&a, m);
    a.doc = Doc::new(m);
    a.trusted = true;
    a.run.results = None;
    a.run.sweep = None;
    Ok(Some(json!({ "out": out(&a), "notes": notes })))
}

/// Model › Propose to Schema (0.9.16): a proposal from the drafted loop, saved where the user
/// picks. Datum Schema shows it for review; nothing in Schema changes by itself.
#[tauri::command]
async fn plant_propose(app: AppHandle, st: State<'_, St>) -> R<Option<Value>> {
    let p = {
        let mut a = st.lock();
        datum_core::api::app_request(&mut a.doc, &json!({ "cmd": "propose" }))?
    };
    let name = format!("{}.dproposal", p["items"][0]["key"].as_str().unwrap_or("loop").replace(['/', '\\', ':'], "-"));
    let Some(path) = app.dialog().file().add_filter("Proposal for Datum Schema", &["dproposal"]).set_file_name(&name).blocking_save_file().and_then(|f| f.into_path().ok()) else { return Ok(None) };
    std::fs::write(&path, serde_json::to_string_pretty(&p).unwrap_or_default() + "\n").map_err(|e| format!("Could not save {}: {e}", path.display()))?;
    Ok(Some(json!({ "path": path.display().to_string(), "proposal": p })))
}

/// Model › Import Parameters (0.6.9): a parameter file's plain assignments into the model's
/// variables, as one edit. The file is read, never run. With `preview` (0.6.10) nothing changes and
/// the answer is what would be imported; then the window applies it with the same path.
#[tauri::command]
async fn import_params(app: AppHandle, st: State<'_, St>, path: Option<String>, preview: Option<bool>) -> R<Option<Value>> {
    let Some(path) = path.map(PathBuf::from).or_else(|| pick(&app, "Parameter file", &["m", "txt"])) else { return Ok(None) };
    let mut a = st.lock();
    if a.run.running {
        return Err("Stop the running simulation first.".into());
    }
    let mut r = datum_core::api::app_request(&mut a.doc, &json!({ "cmd": "import_params", "path": path.display().to_string(), "preview": preview.unwrap_or(false) }))?;
    r["path"] = json!(path.display().to_string());
    r["file"] = json!(path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default());
    r["out"] = serde_json::to_value(out(&a)).map_err(|e| e.to_string())?;
    Ok(Some(r))
}

#[tauri::command]
async fn save(app: AppHandle, st: State<'_, St>, as_new: bool) -> R<Option<Out>> {
    let (known, name) = {
        let a = st.lock();
        (a.doc.path.clone().filter(|_| !as_new), a.doc.m.name.clone())
    };
    let path = match known {
        Some(p) => PathBuf::from(p),
        None => match app.dialog().file().add_filter("Datum Sim model", &["dsim"]).set_file_name(format!("{name}.dsim")).blocking_save_file() {
            Some(f) => f.into_path().map_err(|e| e.to_string())?,
            None => return Ok(None),
        },
    };
    let mut a = st.lock();
    let text = model::to_json(&a.doc.m);
    std::fs::write(&path, &text).map_err(|e| format!("Could not save {}: {e}", path.display()))?;
    if a.trusted {
        trust::add(&app, &text);
    }
    // The saved file holds the repairs: nothing more to report.
    a.doc.m.repaired.clear();
    a.doc.path = Some(path.display().to_string());
    a.doc.dirty = false;
    remember(&app, &path);
    clear_recovery(&app);
    Ok(Some(out(&a)))
}

/// Where a To File block may write: a relative path inside the model's folder, with no `..`.
fn to_file_path(base: Option<&Path>, file: &str) -> Result<PathBuf, String> {
    let f = Path::new(file.trim());
    let Some(b) = base else { return Err(format!("'{file}' was not written: save the model first (To File writes next to it).")) };
    if file.trim().is_empty() || !f.is_relative() || f.components().any(|c| !matches!(c, std::path::Component::Normal(_) | std::path::Component::CurDir)) {
        return Err(format!("'{file}' was not written: To File writes only inside the model's folder (a plain name, or a subfolder). Use Results › Save as CSV for anywhere else."));
    }
    Ok(b.join(f))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0.8.9 (audit SIM-15): To File stays inside the model's folder.
    #[test]
    fn to_file_stays_in_the_models_folder() {
        let b = Path::new("/home/me/models");
        assert_eq!(to_file_path(Some(b), "out.csv").unwrap(), b.join("out.csv"));
        assert_eq!(to_file_path(Some(b), "runs/out.csv").unwrap(), b.join("runs/out.csv"));
        for bad in ["/etc/passwd", "../out.csv", "runs/../../x.csv", "", "C:\\x.csv"] {
            if bad == "C:\\x.csv" && !cfg!(windows) {
                continue;
            }
            assert!(to_file_path(Some(b), bad).is_err(), "{bad}");
        }
        assert!(to_file_path(None, "out.csv").unwrap_err().contains("save the model first"));
    }
}

/// Saves a picture or a file the window made (SVG text, PNG data URL, CSV text).
#[tauri::command]
async fn save_file(app: AppHandle, name: String, data: String) -> R<Option<String>> {
    let ext = name.rsplit('.').next().unwrap_or("txt").to_string();
    let Some(path) = app.dialog().file().add_filter(ext.to_uppercase(), &[&ext]).set_file_name(&name).blocking_save_file().and_then(|f| f.into_path().ok()) else { return Ok(None) };
    let bytes = match data.strip_prefix("data:").and_then(|d| d.split_once(";base64,")) {
        Some((_, b64)) => base64_decode(b64)?,
        None => data.into_bytes(),
    };
    std::fs::write(&path, bytes).map_err(|e| format!("Could not save {}: {e}", path.display()))?;
    Ok(Some(path.display().to_string()))
}

fn base64_decode(s: &str) -> R<Vec<u8>> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        acc = acc << 6 | val(c).ok_or("The picture data is damaged.")? as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------- running

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Live {
    gen: u64,
    t: Vec<f64>,
    y: Vec<Vec<f64>>,
    progress: f64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Done {
    gen: u64,
    ok: bool,
    error: Option<String>,
    issues: Vec<Issue>,
    stats: Option<compile::RunStats>,
    truncated: bool,
    files: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Started {
    gen: u64,
    chans: Vec<compile::Chan>,
    warnings: Vec<Issue>,
    start: f64,
    stop: f64,
    /// What the setup script did for this run (0.6.11).
    setup: Option<datum_core::setup::Outcome>,
}

/// Compile and start a run on a worker thread. Samples stream to the window as `sim-live`
/// events (about 20 per second); `sim-done` ends it.
#[tauri::command]
fn run(app: AppHandle, st: State<St>, over: Option<BTreeMap<String, f64>>) -> Result<Started, Vec<Issue>> {
    // The setup script runs inside compile (0.6.11), as for sweeps, analyses and the command line.
    let mut a = st.lock();
    if a.run.running {
        return Err(vec![Issue { id: 0, msg: "A simulation is already running.".into(), warn: false }]);
    }
    let base = base_dir(&a);
    py::ensure_for(&app, &a.doc.m, a.trusted).map_err(|e| vec![Issue { id: 0, msg: e, warn: false }])?;
    let sim = compile::compile(&a.doc.m, base.as_deref(), &over.unwrap_or_default())?;
    a.run.ran = Some((a.doc.m.clone(), a.doc.path.clone()));
    a.run.gen += 1;
    let gen = a.run.gen;
    let ctl = Arc::new(Control::default());
    a.run.ctl = ctl.clone();
    a.run.running = true;
    a.run.results = None;
    a.run.live.clear();
    let started = Started { gen, chans: sim.chans.clone(), warnings: sim.warnings.clone(), start: sim.settings.start, stop: sim.settings.stop, setup: sim.inputs.setup.clone() };
    let (t0, t1) = (sim.settings.start, sim.settings.stop);
    let files = sim.files.clone();
    std::thread::spawn(move || {
        let mut sent = 0usize;
        let mut last = Instant::now();
        let app2 = app.clone();
        let mut emit = move |r: &Results| {
            if last.elapsed() < Duration::from_millis(50) {
                return;
            }
            last = Instant::now();
            let n = r.t.len();
            let stride = ((n - sent) / 4000).max(1);
            let idx: Vec<usize> = (sent..n).step_by(stride).collect();
            let live = Live {
                gen,
                t: idx.iter().map(|i| r.t[*i]).collect(),
                y: r.y.iter().map(|ys| idx.iter().map(|i| ys[*i]).collect()).collect(),
                progress: ((if r.t.is_empty() { t0 } else { r.t_end } - t0) / (t1 - t0)).clamp(0.0, 1.0),
            };
            sent = n;
            let _ = app2.emit("sim-live", live);
        };
        let res = compile::run(sim, Some(&ctl), Some(&mut emit));
        let st = app.state::<St>();
        let mut a = st.lock();
        if a.run.gen != gen {
            return;
        }
        a.run.running = false;
        let done = match res {
            Ok(r) => {
                let mut written = vec![];
                let mut issues = vec![];
                for (id, file, cols) in &files {
                    // To File writes only inside the model's folder (0.8.9, audit SIM-15): a model
                    // from elsewhere must not choose where on the computer it writes.
                    let path = match to_file_path(base.as_deref(), file) {
                        Ok(p) => p,
                        Err(e) => {
                            issues.push(Issue { id: *id, msg: e, warn: true });
                            continue;
                        }
                    };
                    match std::fs::write(&path, compile::csv(&r, cols)) {
                        Ok(_) => written.push(path.display().to_string()),
                        Err(e) => issues.push(Issue { id: *id, msg: format!("Could not write {}: {e}", path.display()), warn: true }),
                    }
                }
                let d = Done { gen, ok: true, error: None, issues, stats: Some(r.stats.clone()), truncated: r.truncated, files: written };
                let r = Arc::new(r);
                a.run.count += 1;
                let label = format!("Run {} · {}", a.run.count, chrono::Local::now().format("%H:%M:%S"));
                let n = a.run.count;
                a.run.history.push((n, label, r.clone()));
                let extra = a.run.history.len().saturating_sub(KEEP_RUNS + 1);
                a.run.history.drain(..extra);
                a.run.results = Some(r);
                d
            }
            Err(e) => Done { gen, ok: false, error: Some(e), issues: vec![], stats: None, truncated: false, files: vec![] },
        };
        drop(a);
        let _ = app.emit("sim-done", done);
    });
    Ok(started)
}

/// Stop, pause (true), resume (false) or take one step while paused.
/// Live tuning: change a model variable while the model runs. The blocks that use it are rebuilt
/// and swapped in at the next step; states are kept.
#[tauri::command]
fn live_set(st: State<St>, name: String, value: f64) -> R<()> {
    let mut a = st.lock();
    if !a.run.running {
        return Err("The model is not running.".into());
    }
    let base = base_dir(&a);
    let old = a.run.live.clone();
    let mut new = old.clone();
    new.insert(name, value);
    let ids = compile::changed_blocks(&a.doc.m, base.as_deref(), &old, &new)?;
    let mut sim = compile::compile(&a.doc.m, base.as_deref(), &new).map_err(|e| e.into_iter().map(|i| i.msg).collect::<Vec<_>>().join("; "))?;
    // Only a change that keeps each block's states, rate and outputs meaning the same (0.9.4).
    let before = compile::compile(&a.doc.m, base.as_deref(), &old).map_err(|e| e.into_iter().map(|i| i.msg).collect::<Vec<_>>().join("; "))?;
    let rts = sim.take_rts_checked(&ids, &before)?;
    a.run.ctl.swap_notes.lock().unwrap_or_else(|e| e.into_inner()).extend(new.iter().filter(|(k, v)| old.get(*k) != Some(*v)).map(|(k, v)| (k.clone(), *v)));
    a.run.ctl.swap.lock().unwrap_or_else(|e| e.into_inner()).extend(rts);
    a.run.live = new;
    Ok(())
}

/// Pace the running model against the clock (1 = real time, 0 = as fast as possible).
#[tauri::command]
fn run_pace(st: State<St>, pace: f64) {
    st.lock().run.ctl.set_pace(pace);
}

#[tauri::command]
fn control(st: State<St>, what: String) {
    let a = st.lock();
    let c = &a.run.ctl;
    match what.as_str() {
        "stop" => {
            c.stop.store(true, Ordering::Relaxed);
            // A Python block waiting for an answer gives up at once (0.8.9).
            datum_core::pyblock::cancel();
        }
        "pause" => c.pause.store(1, Ordering::Relaxed),
        "resume" => c.pause.store(0, Ordering::Relaxed),
        "step" => c.pause.store(2, Ordering::Relaxed),
        _ => {}
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Series {
    t: Vec<f64>,
    y: Vec<f64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ResultsInfo {
    chans: Vec<compile::Chan>,
    stats: compile::RunStats,
    n: usize,
    t0: f64,
    t1: f64,
    last: Vec<f64>,
    sweep: Option<(String, Vec<f64>)>,
    /// What the run used (0.6.11).
    inputs: compile::Inputs,
}

#[tauri::command]
fn results(st: State<St>) -> Option<ResultsInfo> {
    let a = st.lock();
    let r = a.run.results.as_ref()?;
    Some(ResultsInfo {
        chans: r.chans.clone(),
        stats: r.stats.clone(),
        n: r.t.len(),
        t0: r.t.first().cloned().unwrap_or(0.0),
        t1: r.t.last().cloned().unwrap_or(0.0),
        last: r.y.iter().map(|y| y.last().cloned().unwrap_or(f64::NAN)).collect(),
        sweep: a.run.sweep.as_ref().map(|s| (s.0.clone(), s.1.clone())),
        inputs: r.inputs.clone(),
    })
}

/// Channels of the last run reduced for drawing (peaks kept) on one shared time axis.
#[tauri::command]
fn series(st: State<St>, chans: Vec<usize>, t0: f64, t1: f64, buckets: usize) -> Multi {
    let a = st.lock();
    let Some(r) = a.run.results.clone() else { return Multi { t: vec![], y: vec![] } };
    drop(a);
    let ys: Vec<&[f64]> = chans.iter().filter(|c| **c < r.y.len()).map(|c| r.y[*c].as_slice()).collect();
    let (t, y) = compile::decimate_multi(&r.t, &ys, t0, t1, buckets.clamp(10, 5000));
    Multi { t, y }
}

/// Signals at one time (the probe and the cursors), interpolated.
#[tauri::command]
fn value_at(st: State<St>, chans: Vec<usize>, t: f64) -> Vec<f64> {
    let Some(r) = st.lock().run.results.clone() else { return vec![] };
    chans.iter().map(|c| r.y.get(*c).map_or(f64::NAN, |y| datum_core::measure::value_at(&r.t, y, t))).collect()
}

/// Step-response marks of one signal of the last run, for drawing on its scope.
#[tauri::command]
fn step_marks(st: State<St>, chan: usize) -> R<datum_core::measure::StepMarks> {
    let r = st.lock().run.results.clone().ok_or("Run the model first.")?;
    let y = r.y.get(chan).ok_or("That signal is not in the results.")?;
    datum_core::measure::step_marks(&r.t, y)
}

/// The 3D view's frames for a RobotView block from the last run (0.4.3).
#[tauri::command]
fn robot_frames(st: State<St>, id: u32) -> R<datum_core::robot::Frames> {
    let a = st.lock();
    let r = a.run.results.clone().ok_or("Run the model first.")?;
    datum_core::robot::frames(&a.doc.m, base_dir(&a).as_deref(), id, &r, 600)
}

/// The aircraft 3D view's frames for an AircraftView block from the last run (0.7.7).
#[tauri::command]
fn aircraft_frames(st: State<St>, id: u32) -> R<datum_core::flight::Frames> {
    let r = st.lock().run.results.clone().ok_or("Run the model first.")?;
    datum_core::flight::frames(id, &r, 1500)
}

/// An induction motor's equivalent circuit from its nameplate (0.3.5).
#[tauri::command]
fn nameplate(plate: datum_core::nameplate::Plate) -> R<datum_core::nameplate::Circuit> {
    datum_core::nameplate::induction(&plate)
}

/// Spectrum and THD of one signal of the last run (0.3.1).
#[tauri::command]
fn spectrum(st: State<St>, chan: usize, f0: f64, cycles: usize, hmax: usize) -> R<datum_core::measure::Spectrum> {
    let r = st.lock().run.results.clone().ok_or("Run the model first.")?;
    let y = r.y.get(chan).ok_or("That signal is not in the results.")?;
    datum_core::measure::spectrum(&r.t, y, f0, cycles, hmax)
}

#[derive(Serialize)]
struct RunInfo {
    id: u64,
    label: String,
}

/// The kept runs, oldest first; the last is the current one.
#[tauri::command]
fn runs(st: State<St>) -> Vec<RunInfo> {
    st.lock().run.history.iter().map(|(id, label, _)| RunInfo { id: *id, label: label.clone() }).collect()
}

/// Signals of a kept run by name (a name that run did not log gives an empty series).
#[tauri::command]
fn run_series(st: State<St>, run: u64, names: Vec<String>, t0: f64, t1: f64, buckets: usize) -> Multi {
    let Some(r) = st.lock().run.history.iter().find(|h| h.0 == run).map(|h| h.2.clone()) else { return Multi { t: vec![], y: vec![] } };
    let empty = vec![f64::NAN; r.t.len()];
    let ys: Vec<&[f64]> = names.iter().map(|n| r.chans.iter().position(|c| &c.name == n && !c.probe).map_or(empty.as_slice(), |i| r.y[i].as_slice())).collect();
    let (t, y) = compile::decimate_multi(&r.t, &ys, t0, t1, buckets.clamp(10, 5000));
    Multi { t, y }
}

#[derive(Serialize)]
struct Multi {
    t: Vec<f64>,
    y: Vec<Vec<f64>>,
}

/// One channel from every run of the last sweep.
#[tauri::command]
fn sweep_series(st: State<St>, chan: usize, buckets: usize) -> Vec<Series> {
    let a = st.lock();
    let Some((_, _, runs)) = a.run.sweep.clone() else { return vec![] };
    drop(a);
    runs.iter().filter(|r| chan < r.y.len()).map(|r| {
        let (t0, t1) = (r.t.first().cloned().unwrap_or(0.0), r.t.last().cloned().unwrap_or(0.0));
        let (t, y) = compile::decimate(&r.t, &r.y[chan], t0, t1, buckets.clamp(10, 5000));
        Series { t, y }
    }).collect()
}

#[tauri::command]
async fn run_sweep(app: AppHandle, st: State<'_, St>, var: String, values: String) -> R<usize> {
    let (m, base, trusted) = {
        let a = st.lock();
        if a.run.running {
            return Err("Stop the running simulation first.".into());
        }
        (a.doc.m.clone(), base_dir(&a), a.trusted)
    };
    let vals = sweep::values(&values)?;
    py::ensure_for(&app, &m, trusted)?;
    let runs = sweep::sweep(&m, base.as_deref(), &var, &vals).map_err(|e| e.into_iter().map(|i| i.msg).collect::<Vec<_>>().join("\n"))?;
    let n = runs.len();
    let mut a = st.lock();
    a.run.results = runs.first().cloned().map(Arc::new);
    a.run.sweep = Some((var, vals, runs.into_iter().map(Arc::new).collect()));
    Ok(n)
}

/// Write the last results as CSV: every channel, or one sink's.
#[tauri::command]
async fn export_csv(app: AppHandle, st: State<'_, St>, sink: Option<u32>) -> R<Option<String>> {
    let (r, name) = {
        let a = st.lock();
        (a.run.results.clone().ok_or("Run the model first.")?, a.doc.m.name.clone())
    };
    let cols: Vec<usize> = (0..r.chans.len()).filter(|i| sink.is_none_or(|s| r.chans[*i].sink == s)).collect();
    let text = compile::csv(&r, &cols);
    save_file(app, format!("{name} results.csv"), text).await
}

// ---------------------------------------------------------------- analysis (Python)

/// The linear system of a block (TF, ZPK, state space, PID, gain, integrator) for analysis.
#[tauri::command]
async fn analyze(app: AppHandle, st: State<'_, St>, id: u32, what: String) -> R<Value> {
    let lin = {
        let a = st.lock();
        compile::linear(&a.doc.m, id)?
    };
    let q = json!({ "cmd": "linear", "what": what, "A": lin.a, "B": lin.b, "C": lin.c, "D": lin.d, "name": lin.name });
    let eng = app.state::<py::Engine>();
    let mut p = eng.0.lock().unwrap_or_else(|e| e.into_inner());
    p.ask(&app, &q, Duration::from_secs(120))
}

/// Step-response specifications of a logged signal (rise time, overshoot, settling time…).
#[tauri::command]
async fn step_info(app: AppHandle, st: State<'_, St>, chan: usize) -> R<Value> {
    let r = st.lock().run.results.clone().ok_or("Run the model first.")?;
    if chan >= r.y.len() {
        return Err("That signal is not in the results.".into());
    }
    let (t, y) = compile::decimate(&r.t, &r.y[chan], r.t[0], *r.t.last().unwrap(), 20_000);
    let q = json!({ "cmd": "stepinfo", "t": t, "y": y, "name": r.chans[chan].name });
    let eng = app.state::<py::Engine>();
    let mut p = eng.0.lock().unwrap_or_else(|e| e.into_inner());
    p.ask(&app, &q, Duration::from_secs(60))
}

#[tauri::command]
async fn engine(app: AppHandle, restart: bool) -> R<Value> {
    let eng = app.state::<py::Engine>();
    let mut p = eng.0.lock().unwrap_or_else(|e| e.into_inner());
    if restart {
        return p.restart(&app);
    }
    p.ask(&app, &json!({ "cmd": "ping" }), Duration::from_secs(60))
}

// ---------------------------------------------------------------- the Python console (0.6.2)

/// Run code in the console. Printed text and figures stream to the window ("console-out",
/// "console-plot"); the console's requests on `model` are answered on the open model: changes
/// under the lock, as undoable edits; runs and reading on a copy, so a long run does not hold the
/// window. The answer says whether the model changed, so the window refreshes.
#[tauri::command]
async fn console_run(app: AppHandle, code: String) -> R<Value> {
    let (done, plots, changed) = console_call(&app, json!({ "code": code }))?;
    Ok(json!({ "result": done["result"], "error": done["error"], "plots": plots, "changed": changed }))
}

/// One request to the console, answering its model requests: (done line, figures, changed).
fn console_call(app: &AppHandle, req: Value) -> R<(Value, Vec<Value>, bool)> {
    let con = app.state::<console::Console>();
    let st = app.state::<St>();
    let mut changed = false;
    let mut plots = vec![];
    let done = con.run(app, req, |l| match l {
        console::Line::Out(v) => {
            let _ = app.emit("console-out", &v);
            None
        }
        console::Line::Plot(p) => {
            let _ = app.emit("console-plot", &p);
            plots.push(p);
            None
        }
        console::Line::Model(mid, q) => {
            let r = if datum_core::api::changes(&q) {
                let mut a = st.lock();
                let r = datum_core::api::app_request(&mut a.doc, &q);
                changed |= r.is_ok();
                r
            } else {
                let mut copy = st.lock().doc.clone();
                datum_core::api::app_request(&mut copy, &q)
            };
            Some(match r {
                Ok(v) => json!({ "mid": mid, "ok": true, "result": v }),
                Err(e) => json!({ "mid": mid, "ok": false, "error": e }),
            })
        }
    })?;
    Ok((done, plots, changed))
}

/// Stop the console's process (a running command ends; the next one starts afresh).
#[tauri::command]
fn console_stop(app: AppHandle) {
    app.state::<console::Console>().stop();
}

// ---------------------------------------------------------------- options, recovery, recent

fn options_file(app: &AppHandle) -> Option<PathBuf> {
    dir(app, false).map(|d| d.join("options.json"))
}

#[tauri::command]
fn options(st: State<St>) -> Options {
    st.lock().opts.clone()
}

#[tauri::command]
fn set_options(app: AppHandle, st: State<St>, opts: Options) -> Out {
    if let Some(f) = options_file(&app) {
        let _ = std::fs::write(f, serde_json::to_string(&opts).unwrap_or_default());
    }
    let mut a = st.lock();
    a.opts = opts;
    out(&a)
}

#[derive(Serialize, Deserialize)]
struct Recovery {
    name: String,
    path: Option<String>,
    saved: String,
}

fn recovery_files(app: &AppHandle) -> Option<(PathBuf, PathBuf)> {
    dir(app, true).map(|d| (d.join("recovery.dsim"), d.join("recovery.json")))
}

fn clear_recovery(app: &AppHandle) {
    if let Some((a, b)) = recovery_files(app) {
        let _ = std::fs::remove_file(a);
        let _ = std::fs::remove_file(b);
    }
}

#[tauri::command]
fn autosave(app: AppHandle, st: State<St>) {
    let a = st.lock();
    if let (true, Some((file, meta))) = (a.doc.dirty, recovery_files(&app)) {
        let info = Recovery { name: a.doc.m.name.clone(), path: a.doc.path.clone(), saved: chrono::Local::now().format("%d-%b-%y %H:%M").to_string() };
        let _ = std::fs::write(file, model::to_json(&a.doc.m));
        let _ = std::fs::write(meta, serde_json::to_string(&info).unwrap_or_default());
    }
}

#[tauri::command]
fn recovery(app: AppHandle) -> Option<Recovery> {
    let (file, meta) = recovery_files(&app)?;
    file.exists().then_some(())?;
    serde_json::from_str(&std::fs::read_to_string(meta).ok()?).ok()
}

#[tauri::command]
fn recover(app: AppHandle, st: State<St>, keep: bool) -> R<Option<Out>> {
    let info = recovery(app.clone());
    let files = recovery_files(&app);
    if !keep {
        clear_recovery(&app);
        return Ok(None);
    }
    let (file, _) = files.ok_or("No recovered model was found.")?;
    let m = model::from_json(&std::fs::read_to_string(file).map_err(|e| e.to_string())?)?;
    let mut a = st.lock();
    a.trusted = compile::code_in(&m).is_empty();
    a.doc = Doc::new(m);
    a.doc.path = info.and_then(|i| i.path);
    a.doc.dirty = true;
    Ok(Some(out(&a)))
}

fn recent_paths(app: &AppHandle) -> Vec<String> {
    options_file(app).map(|f| f.with_file_name("recent.json")).and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn remember(app: &AppHandle, path: &Path) {
    let p = path.display().to_string();
    let mut v = recent_paths(app);
    v.retain(|x| *x != p);
    v.insert(0, p);
    v.truncate(12);
    if let Some(f) = options_file(app).map(|f| f.with_file_name("recent.json")) {
        let _ = std::fs::write(f, serde_json::to_string(&v).unwrap_or_default());
    }
}

#[derive(Serialize)]
struct Recent {
    path: String,
    name: String,
    modified: String,
}

#[tauri::command]
fn recent(app: AppHandle) -> Vec<Recent> {
    recent_paths(&app)
        .into_iter()
        .filter_map(|p| {
            let m = std::fs::metadata(&p).ok()?.modified().ok()?;
            let modified = chrono::DateTime::<chrono::Local>::from(m).format("%d-%b-%y %H:%M").to_string();
            let name = Path::new(&p).file_stem()?.to_string_lossy().into_owned();
            Some(Recent { path: p, name, modified })
        })
        .collect()
}

#[tauri::command]
fn startup_file(app: AppHandle, st: State<St>) -> Option<String> {
    let last = || if st.lock().opts.open_last { recent_paths(&app).into_iter().find(|p| Path::new(p).exists()) } else { None };
    std::env::args().skip(1).find(|a| a.to_lowercase().ends_with(".dsim")).or_else(last)
}

/// Opens one of the project's GitHub pages in the browser (only those).
#[tauri::command]
fn open_url(url: String) -> R<()> {
    if !url.starts_with("https://github.com/Edgar-Mendonca/Datum-Sim") && !url.starts_with("https://github.com/Edgar-Mendonca/Datum-Plot") && !url.starts_with("https://edgar-mendonca.github.io/Datum") {
        return Err("Only the Datum GitHub pages can be opened.".into());
    }
    #[cfg(windows)]
    let r = std::process::Command::new("explorer").arg(&url).spawn();
    #[cfg(not(windows))]
    let r = std::process::Command::new("xdg-open").arg(&url).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

/// Where the command line and the Python package are, and the open model's file, for Help ›
/// Automation.
#[tauri::command]
fn automation(app: AppHandle, st: State<St>) -> Value {
    let res = app.path().resource_dir().ok();
    let exe = if cfg!(windows) { "datum-sim-cli.exe" } else { "datum-sim-cli" };
    let cli = res.as_ref().map(|r| r.join(exe)).filter(|p| p.exists()).map(|p| p.display().to_string());
    let py = res.as_ref().map(|r| r.join("py")).filter(|p| p.join("datum_sim").exists()).map(|p| p.display().to_string());
    json!({ "cli": cli, "py": py, "model": st.lock().doc.path })
}

#[tauri::command]
fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
fn quit(app: AppHandle) {
    clear_recovery(&app);
    app.exit(0);
}

#[tauri::command]
async fn check_update(st: State<'_, St>) -> R<update::Info> {
    let beta = st.lock().opts.beta;
    tauri::async_runtime::spawn_blocking(move || update::check(beta)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn install_update(app: AppHandle, url: String, sums: Option<String>) -> R<()> {
    tauri::async_runtime::spawn_blocking(move || update::install(&app, &url, sums.as_deref())).await.map_err(|e| e.to_string())?
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let opts = options_file(app.handle()).and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            let a = App { doc: Doc::new(Model::new()), opts, clip: String::new(), run: RunState::default(), study: Default::default(), trusted: true };
            let m = fresh(&a, Model::new());
            app.manage(St(Mutex::new(App { doc: Doc::new(m), ..a })));
            app.manage(py::Engine(Mutex::new(py::Py::default())));
            app.manage(console::Console::default());
            let (python, script) = py::pyblock_paths(app.handle());
            datum_core::pyblock::set_python(python, script);
            let (python, script) = py::setup_paths(app.handle());
            datum_core::setup::set_python(python, script);
            smoke::watchdog();
            Ok(())
        })
        .on_window_event(|w, e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                if w.state::<St>().lock().doc.dirty {
                    api.prevent_close();
                    let _ = w.emit("close-requested", ());
                } else {
                    clear_recovery(w.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            study::study_new,
            study::study_signals,
            study::study_report,
            study::study_examples,
            trust::trust_model,
            run_report,
            trust::trust_hash,
            trust::trust_code,
            study::study_open,
            study::study_save,
            study::study_check,
            study::study_run,
            study::study_show,
            study::study_envelope,
            control::lin_analysis,
            control::trim_info,
            control::pid_plant,
            control::pid_design,
            control::drive_tune,
            live_set,
            spectrum,
            nameplate,
            robot_frames,
            aircraft_frames,
            run_pace,
            control::trim,
            control::flight_trim,
            state, library, diagram, apply, history, copy, paste, examples_list, new_model, check, rates, find, myblocks, save_myblock, add_myblock, delete_myblock, open, import_params,
            plant_open, plant_propose, save, save_file,
            run, control, results, series, value_at, step_marks, runs, run_series, sweep_series, run_sweep, export_csv, analyze, step_info, engine, console_run, console_stop,
            options, set_options, autosave, recovery, recover, recent, startup_file, open_url, automation, version, quit, check_update, install_update,
            smoke::smoke_target, smoke::smoke_done
        ])
        .run(tauri::generate_context!())
        .expect("Datum Sim failed to start");
}
