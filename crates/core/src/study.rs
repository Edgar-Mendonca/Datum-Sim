//! Studies (0.8.1): a JSON file (`.dstudy`) of cases to run on one model. Each case has its own
//! stop time, run settings, variable overrides, block parameters, input files, and may start
//! where another case ended (or at a saved operating point). The same file runs the same way from
//! the command line (`datum-sim-cli study`), Python (`ds.Study`) and the window.
//!
//! ```json
//! { "study": "Step and release", "model": "msd.dsim",
//!   "inputs": { "k": { "value": 10, "unit": "N/m", "source": "specified", "ref": "spring data" } },
//!   "cases": [
//!     { "name": "step", "stop": 10 },
//!     { "name": "stiff", "stop": 10, "set": { "k": 40 } },
//!     { "name": "release", "stop": 20, "from": "step", "params": { "Force": { "final": 0 } } } ] }
//! ```

use crate::api::{self, Session};
use crate::checks::{self, Check, CheckResult};
use crate::compile::{self, Results};
use crate::model::{self, Model};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Study {
    /// The study's name.
    pub study: String,
    pub notes: String,
    /// The model file, relative to the study file, or "example:ID" for a built-in example.
    pub model: String,
    /// Model variables this study sets, each with where its value comes from.
    pub inputs: BTreeMap<String, Input>,
    /// Signals to keep (empty: every logged one); also the signals a baseline saves.
    pub signals: Vec<String>,
    pub cases: Vec<Case>,
    /// The baseline folder, relative to the study (0.8.3): when set, every case is compared with
    /// its saved run. `datum-sim-cli study --save-baseline` writes it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub baseline: String,
    /// The comparison's tolerances, saved with the baseline when it is made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compare: Option<crate::baseline::Policy>,
}

/// One input: its value (a number or an expression; none keeps the model's), unit, source
/// ("measured", "specified", "fitted", "assumed" or "default") and a reference.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Input {
    #[serde(skip_serializing_if = "Value::is_null")]
    pub value: Value,
    pub unit: String,
    pub source: String,
    #[serde(rename = "ref")]
    pub reference: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Case {
    pub name: String,
    pub notes: String,
    /// Stop time (s); none keeps the model's.
    pub stop: Option<f64>,
    /// Other run settings ({"solver": "stiff", "max_step": 1e-4, …}).
    pub sim: Option<Value>,
    /// Variables: a number overrides for this case only; text is a new expression.
    pub set: BTreeMap<String, Value>,
    /// Block parameters by block path: {"Load": {"final": 10}}.
    pub params: BTreeMap<String, BTreeMap<String, Value>>,
    /// Input files by block path (a From file block), relative to the study file; with a SHA-256
    /// the file must still be the one the study was made with (0.8.4).
    pub files: BTreeMap<String, FileRef>,
    /// Start where this case ended ("start"), or at a saved operating point ("op:Cruise").
    pub from: String,
    /// Checks on the results (0.8.2).
    pub checks: Vec<Check>,
}

/// An input file: its path, or {"file": path, "sha256": "…"}.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum FileRef {
    Path(String),
    Hashed { file: String, sha256: String },
}

impl FileRef {
    pub fn path(&self) -> &str {
        match self {
            FileRef::Path(p) | FileRef::Hashed { file: p, .. } => p,
        }
    }
}

/// Where one value a run used came from (0.8.4): the study's source and reference for it
/// ("default" for the model's own values not listed among the study's inputs), and who set it
/// for this run ("model", "setup" or "run": the case's own override).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Prov {
    pub name: String,
    pub value: String,
    pub unit: String,
    pub source: String,
    #[serde(rename = "ref")]
    pub reference: String,
    pub set_by: String,
}

/// An input file a case read, with its hash.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct UsedFile {
    pub block: String,
    pub file: String,
    pub sha256: String,
}

/// What running one case gave.
pub struct CaseRun {
    pub name: String,
    /// The time the case started (its own start, or where it took over).
    pub start: f64,
    pub results: Result<Results, String>,
    /// What the run should be read with (where it started, what carried over).
    pub notes: Vec<String>,
    /// Its checks, measured on its results (none when it could not run).
    pub checks: Vec<CheckResult>,
    /// Every value the run used, with its source (0.8.4).
    pub provenance: Vec<Prov>,
    /// The input files it read, hashed.
    pub files: Vec<UsedFile>,
    /// What the run used, as an ordinary run records it (0.9.9).
    pub manifest: Option<crate::manifest::Manifest>,
    end: Option<(f64, Vec<f64>, Option<compile::Snapshot>)>,
}

/// A study's verdict: how many checks passed and failed, and how many things could not be done
/// (a case that did not run, a check that could not be measured).
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Verdict {
    pub passed: usize,
    pub failed: usize,
    pub errors: usize,
}

impl Verdict {
    pub fn of(runs: &[CaseRun]) -> Verdict {
        let mut v = Verdict::default();
        for r in runs {
            if r.results.is_err() {
                v.errors += 1;
            }
            for c in &r.checks {
                match (c.error.is_some(), c.pass) {
                    (true, _) => v.errors += 1,
                    (false, true) => v.passed += 1,
                    (false, false) => v.failed += 1,
                }
            }
        }
        v
    }

    /// The command line's exit code: 0 every check passed, 1 a check failed, 2 an error.
    pub fn code(&self) -> u8 {
        if self.errors > 0 { 2 } else if self.failed > 0 { 1 } else { 0 }
    }

    pub fn words(&self) -> String {
        let mut s = format!("{} check(s) passed, {} failed", self.passed, self.failed);
        if self.errors > 0 {
            s += &format!(", {} could not be done", self.errors);
        }
        s
    }
}

/// The example studies (0.8.6): id and text, each running a built-in example model.
pub const EXAMPLES: [(&str, &str); 3] = [
    ("pmsm-shaft", include_str!("../studies/pmsm-shaft.dstudy")),
    ("induction-start", include_str!("../studies/induction-start.dstudy")),
    ("inverter-heating", include_str!("../studies/inverter-heating.dstudy")),
];

/// A study file's text: from disk, or a built-in example ("example:ID").
pub fn text_of(path: &Path) -> Result<String, String> {
    let p = path.to_string_lossy();
    if let Some(id) = p.strip_prefix("example:") {
        let ids: Vec<&str> = EXAMPLES.iter().map(|e| e.0).collect();
        return EXAMPLES.iter().find(|e| e.0 == id.trim()).map(|e| e.1.to_string()).ok_or_else(|| format!("No example study '{}'. Examples: {}", id.trim(), ids.join(", ")));
    }
    std::fs::read_to_string(path).map_err(|e| format!("Could not open {}: {e}", path.display()))
}

/// The example studies for a list: id, name, notes.
pub fn examples() -> Vec<(String, String, String)> {
    EXAMPLES.iter().filter_map(|(id, t)| Study::parse(t).ok().map(|s| (id.to_string(), s.study, s.notes))).collect()
}

impl Study {
    /// Read a study from its text, checking what can be checked without the model.
    pub fn parse(text: &str) -> Result<Study, String> {
        let st: Study = serde_json::from_str(text).map_err(|e| format!("The study file is not valid: {e}"))?;
        if st.model.trim().is_empty() {
            return Err("The study needs a \"model\": the model file next to it, or \"example:ID\".".into());
        }
        if st.cases.is_empty() {
            return Err("The study has no cases.".into());
        }
        let mut seen: Vec<&str> = vec![];
        for c in &st.cases {
            let n = c.name.trim();
            if n.is_empty() {
                return Err("Every case needs a \"name\".".into());
            }
            if seen.contains(&n) {
                return Err(format!("Two cases are called '{n}'."));
            }
            if let Some(s) = c.stop {
                if !(s.is_finite() && s > 0.0) {
                    return Err(format!("Case '{n}': the stop time must be a positive number."));
                }
            }
            let f = c.from.trim();
            if !f.is_empty() && !f.starts_with("op:") && !seen.contains(&f) {
                return Err(format!("Case '{n}' starts from '{f}', which is not a case before it. Name an earlier case, or a saved operating point as \"op:NAME\"."));
            }
            for k in &c.checks {
                k.validate().map_err(|e| format!("Case '{n}': {e}"))?;
            }
            seen.push(n);
        }
        if let Some(p) = &st.compare {
            p.validate()?;
        }
        for (k, i) in &st.inputs {
            if !i.source.is_empty() && !SOURCES.contains(&i.source.as_str()) {
                return Err(format!("Input '{k}': the source '{}' is not one of {}.", i.source, SOURCES.join(", ")));
            }
        }
        Ok(st)
    }

    /// Read a study file, or a built-in example study ("example:ID", 0.8.6).
    pub fn load(path: &Path) -> Result<Study, String> {
        Study::parse(&text_of(path)?)
    }

    /// The study's model and the path it came from (none for an example).
    pub fn model(&self, dir: &Path) -> Result<(Model, Option<PathBuf>), String> {
        let m = self.model.trim();
        if let Some(id) = m.strip_prefix("example:") {
            return crate::examples::get(id.trim()).map(|m| (m, None)).ok_or_else(|| format!("No example '{}'.", id.trim()));
        }
        let p = dir.join(m);
        let text = std::fs::read_to_string(&p).map_err(|e| format!("Could not open the study's model {}: {e}", p.display()))?;
        Ok((model::from_json(&text)?, Some(p)))
    }

    /// The cases a run of `only` needs: it and the cases it starts from, in file order.
    pub fn plan(&self, only: Option<&str>) -> Result<Vec<usize>, String> {
        let Some(name) = only else { return Ok((0..self.cases.len()).collect()) };
        let idx = |n: &str| self.cases.iter().position(|c| c.name.trim() == n.trim());
        let mut i = idx(name).ok_or_else(|| format!("No case called '{name}'. Cases: {}", self.names().join(", ")))?;
        let mut need = vec![i];
        while let Some(j) = idx(&self.cases[i].from).filter(|_| !self.cases[i].from.starts_with("op:")) {
            need.push(j);
            i = j;
        }
        need.sort_unstable();
        Ok(need)
    }

    pub fn names(&self) -> Vec<&str> {
        self.cases.iter().map(|c| c.name.as_str()).collect()
    }
}

/// The sources an input may name (0.8.4 records them with the results).
pub const SOURCES: [&str; 5] = ["measured", "specified", "fitted", "assumed", "default"];

/// Run a study's cases (all, or one and those it starts from). `dir` is the study file's folder.
/// An error in one case is that case's result; the others still run.
pub fn run(st: &Study, dir: &Path, only: Option<&str>) -> Result<Vec<CaseRun>, String> {
    run_on(st, dir, only, None)
}

/// As `run`, on a model given here (the window's open model, with its unsaved edits) instead of
/// the one the study names.
pub fn run_on(st: &Study, dir: &Path, only: Option<&str>, model: Option<(Model, Option<PathBuf>)>) -> Result<Vec<CaseRun>, String> {
    let (base_model, path) = match model {
        Some(m) => m,
        None => st.model(dir)?,
    };
    let mut base = Session::with(base_model, path);
    for (name, i) in &st.inputs {
        if i.value.is_null() {
            continue;
        }
        if !base.doc.m.vars.iter().any(|v| v.name == *name) {
            return Err(format!("Input '{name}' is not a variable of the model."));
        }
        base.set_var(name, &api::num_or_text(&i.value).map_err(|e| format!("Input '{name}': {e}"))?)?;
    }
    let saved = if st.baseline.trim().is_empty() { None } else { Some(crate::baseline::load(&dir.join(st.baseline.trim()))) };
    let mut out: Vec<CaseRun> = vec![];
    for i in st.plan(only)? {
        let c = &st.cases[i];
        let mut done = run_case(&base, c, dir, &out, &st.inputs);
        if let (Some(saved), Ok(r)) = (&saved, &done.results) {
            match saved {
                Ok(s) => {
                    if st.compare.as_ref().is_some_and(|p| *p != s.policy) {
                        done.notes.push("The study's tolerances differ from those saved with the baseline; the baseline's are used (save the baseline again to change them).".into());
                    }
                    done.checks.extend(crate::baseline::compare(&dir.join(st.baseline.trim()), s, &done.name, r));
                }
                Err(e) => done.checks.push(CheckResult { kind: "baseline".into(), text: format!("baseline: {e}"), error: Some(e.clone()), ..Default::default() }),
            }
        }
        out.push(done);
    }
    Ok(out)
}

/// Save the runs that worked as the study's baseline (in its "baseline" folder, else "baseline"),
/// with the study's tolerances. Returns the folder.
pub fn save_baseline(st: &Study, dir: &Path, runs: &[CaseRun]) -> Result<PathBuf, String> {
    let folder = dir.join(if st.baseline.trim().is_empty() { "baseline" } else { st.baseline.trim() });
    let ok: Vec<(&str, &Results)> = runs.iter().filter_map(|r| r.results.as_ref().ok().map(|x| (r.name.as_str(), x))).collect();
    if ok.is_empty() {
        return Err("No case ran, so there is nothing to save as the baseline.".into());
    }
    crate::baseline::save(&folder, &st.study, &st.compare.clone().unwrap_or_default(), &ok, &st.signals)?;
    Ok(folder)
}

fn run_case(base: &Session, c: &Case, dir: &Path, before: &[CaseRun], inputs: &BTreeMap<String, Input>) -> CaseRun {
    let name = c.name.trim().to_string();
    let mut notes = vec![];
    let mut used = vec![];
    let mut units: BTreeMap<String, String> = BTreeMap::new();
    let mut manifest = None;
    let r = (|| -> Result<(f64, Results, Vec<f64>, compile::Snapshot), String> {
        let mut s = Session::with(base.doc.m.clone(), base.path());
        let mut over = BTreeMap::new();
        for (k, v) in &c.set {
            match v {
                Value::Number(n) => {
                    if !s.doc.m.vars.iter().any(|x| x.name == *k) {
                        return Err(format!("'{k}' is not a variable of the model."));
                    }
                    over.insert(k.clone(), n.as_f64().unwrap_or(f64::NAN));
                }
                _ => s.set_var(k, &api::num_or_text(v).map_err(|e| format!("{k}: {e}"))?)?,
            }
        }
        for (b, kv) in &c.params {
            for (k, v) in kv {
                s.set_param(b, k, &api::num_or_text(v).map_err(|e| format!("{b}, {k}: {e}"))?)?;
            }
        }
        for (b, f) in &c.files {
            let p = dir.join(f.path());
            let bytes = std::fs::read(&p).map_err(|e| format!("{b}: the input file {} could not be read: {e}", p.display()))?;
            let h = crate::bundle::sha256_hex(&bytes);
            if let FileRef::Hashed { sha256, .. } = f {
                if !sha256.eq_ignore_ascii_case(&h) {
                    return Err(format!("{b}: the input file {} has changed since the study was made (its SHA-256 is {h}, the study expects {sha256}).", f.path()));
                }
            }
            used.push(UsedFile { block: b.clone(), file: f.path().to_string(), sha256: h });
            s.set_param(b, "file", &p.to_string_lossy())?;
        }
        for v in &s.doc.m.vars {
            units.insert(v.name.clone(), v.unit.clone());
        }
        if let Some(v) = &c.sim {
            s.set_sim(v)?;
        }
        if let Some(stop) = c.stop {
            s.set_sim(&json!({ "stop": stop }))?;
        }
        // Where it starts.
        let from = c.from.trim();
        let mut start: Option<(f64, Vec<f64>, Option<compile::Snapshot>)> = None;
        if let Some(op) = from.strip_prefix("op:") {
            let op = op.trim();
            let p = s.doc.m.ops.iter().find(|o| o.name == op).ok_or_else(|| {
                let all: Vec<&str> = s.doc.m.ops.iter().map(|o| o.name.as_str()).collect();
                format!("The model has no operating point '{op}'. Saved: {}", if all.is_empty() { "none".into() } else { all.join(", ") })
            })?;
            for (k, v) in &p.vars {
                over.entry(k.clone()).or_insert(*v);
            }
            start = Some((p.t, p.x.clone(), None));
            notes.push(format!("Started at the operating point '{op}' (t = {} s).", p.t));
        } else if !from.is_empty() {
            let prev = before.iter().find(|b| b.name == from).ok_or_else(|| format!("Case '{from}' has not run."))?;
            let end = prev.end.clone().ok_or_else(|| format!("Case '{from}' did not finish, so this case has nowhere to start."))?;
            notes.push(format!("Started where case '{from}' ended (t = {} s).", end.0));
            start = Some(end);
        }
        let mut sim = compile::compile(&s.doc.m, s.base().as_deref(), &over).map_err(|e| e.iter().filter(|i| !i.warn).map(|i| i.msg.clone()).collect::<Vec<_>>().join("\n"))?;
        if let Some((t0, x, snap)) = start {
            if x.len() != sim.x0.len() {
                return Err(format!("The start has {} states but this case's model has {}: the cases must share one structure.", x.len(), sim.x0.len()));
            }
            if !(sim.settings.stop > t0) {
                return Err(format!("The stop time ({} s) must be after the start ({t0} s): a case that continues another runs on to its own stop time.", sim.settings.stop));
            }
            sim.x0 = x;
            sim.settings.start = t0;
            // Every block's own state carries over too (0.9.8, audit SIM-10): discrete states,
            // held outputs, delays, PID memory, switch modes. If it cannot, the case says why.
            match snap.map(|s| sim.restore(&s)) {
                Some(Ok(())) => {
                    for b in sim.python_sampled() {
                        notes.push(format!("The Python block '{b}' keeps its output, but its own variables start again (they live in Python)."));
                    }
                }
                Some(Err(why)) => notes.push(format!("Continuous states carry over; discrete blocks start again from their initial values, because {why}.")),
                None if sim.has_discrete() => notes.push("Continuous states carry over; discrete blocks start again from their initial values (an operating point holds only the continuous states).".into()),
                None => {}
            }
        }
        let t0 = sim.settings.start;
        let (res, x, snap) = compile::run_xs(sim, None, None)?;
        manifest = Some(crate::manifest::of(&s.doc.m, s.path().as_deref(), &res));
        Ok((t0, res, x, snap))
    })();
    match r {
        Ok((t0, res, x, snap)) => {
            // The state goes with the time the run reached, not the last logged one (0.8.8).
            let end = (!res.t.is_empty()).then_some((res.t_end, x, Some(snap)));
            let checks = checks::run_checks(&c.checks, &res);
            let provenance = res.inputs.vars.iter().map(|v| {
                let i = inputs.get(&v.name);
                Prov {
                    name: v.name.clone(),
                    value: v.value.clone(),
                    unit: units.get(&v.name).cloned().unwrap_or_default(),
                    source: i.map(|i| i.source.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| "default".into()),
                    reference: i.map(|i| i.reference.clone()).unwrap_or_default(),
                    set_by: v.from.to_string(),
                }
            }).collect();
            CaseRun { name, start: t0, results: Ok(res), notes, checks, provenance, files: used, end, manifest }
        }
        Err(e) => CaseRun { name, start: 0.0, results: Err(e), notes, checks: vec![], provenance: vec![], files: used, end: None, manifest: None },
    }
}

/// One case's outcome as JSON, with its signals (reduced to `points`, 0 = all).
pub fn case_json(c: &CaseRun, signals: &[String], points: usize) -> Value {
    match &c.results {
        Ok(r) => match api::results_json(r, signals, points) {
            Ok(v) => json!({ "name": c.name, "ok": true, "start": c.start, "notes": c.notes, "checks": c.checks, "provenance": c.provenance, "files": c.files, "manifest": c.manifest, "results": v }),
            Err(e) => json!({ "name": c.name, "ok": false, "start": c.start, "notes": c.notes, "error": e }),
        },
        Err(e) => json!({ "name": c.name, "ok": false, "start": c.start, "notes": c.notes, "error": e }),
    }
}

/// The study's summary (what `summary.json` holds): the verdict, the inputs, and per case what it
/// used, its checks and provenance, without its data.
pub fn summary_json(st: &Study, runs: &[CaseRun], files: &BTreeMap<String, String>) -> Value {
    let v = Verdict::of(runs);
    let cases: Vec<Value> = runs.iter().map(|c| {
        let mut j = case_json(c, &[], 1);
        if let Some(o) = j.as_object_mut() {
            if let Some(r) = o.remove("results") {
                o.insert("stats".into(), r["stats"].clone());
                o.insert("inputs".into(), r["inputs"].clone());
            }
            if let Ok(r) = &c.results {
                o.insert("stop".into(), json!(r.t.last()));
                o.insert("points".into(), json!(r.t.len()));
            }
            o.insert("file".into(), json!(files.get(&c.name)));
        }
        j
    }).collect();
    json!({ "study": st.study, "model": st.model, "engine": env!("CARGO_PKG_VERSION"), "verdict": v, "pass": v.code() == 0, "inputs": st.inputs, "cases": cases })
}

/// A file name for a case ("load step" → "load-step").
pub fn slug(name: &str) -> String {
    let s: String = name.trim().chars().map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() { "case".into() } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whole-state snapshots (0.9.8, audit SIM-10): the digital DC motor (a discrete PID every
    /// 5 ms) run to 1.3 s and continued to 2.6 s gives exactly what one run to 2.6 s gives, the
    /// PID's integrator and filter carried over; changing the PID's sample time in the second case
    /// cannot carry its state, and the case says why.
    #[test]
    fn snapshots_carry_every_state() {
        let mk = |second: &str| Study::parse(&format!(r#"{{ "model": "example:dcdigital", "cases": [
            {{ "name": "first", "stop": 1.3, "sim": {{ "solver": "rk4", "step": 0.0005 }} }},
            {{ "name": "rest", "stop": 2.6, "from": "first", "sim": {{ "solver": "rk4", "step": 0.0005 }} {second} }},
            {{ "name": "whole", "stop": 2.6, "sim": {{ "solver": "rk4", "step": 0.0005 }} }} ] }}"#)).unwrap();
        let runs = run(&mk(""), Path::new("."), None).unwrap();
        let (rest, whole) = (runs[1].results.as_ref().unwrap(), runs[2].results.as_ref().unwrap());
        let k = rest.chans.iter().position(|c| c.name == "Motor (digital).ω").unwrap();
        let (a, b) = (*rest.y[k].last().unwrap(), *whole.y[k].last().unwrap());
        assert!((a - b).abs() <= 1e-9 * b.abs(), "split {a} against whole {b}");
        let pid = rest.chans.iter().position(|c| c.name == "Discrete PID").unwrap();
        let at = |r: &crate::compile::Results, t: f64| r.y[pid][r.t.iter().position(|x| (*x - t).abs() < 1e-9).unwrap()];
        assert!((at(rest, 2.0) - at(whole, 2.0)).abs() <= 1e-9 * at(whole, 2.0).abs().max(1.0), "the PID at 2 s: split {} against whole {}", at(rest, 2.0), at(whole, 2.0));
        assert!(!runs[1].notes.iter().any(|n| n.contains("start again")), "{:?}", runs[1].notes);
        // Before 0.9.8 the discrete PID restarted from zero, and the split run differed.
        let runs = run(&mk(r#", "set": { "Ts": 0.01 }"#), Path::new("."), None).unwrap();
        assert!(runs[1].notes.iter().any(|n| n.contains("discrete blocks start again") && n.contains("sample time changed")), "{:?}", runs[1].notes);
    }

    /// The published reference cases (0.9.7, docs/reference): each case's checks are closed-form
    /// answers with their tolerances, and every one passes.
    #[test]
    fn reference_cases_pass() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference");
        let mut n = 0;
        for e in std::fs::read_dir(&root).unwrap().flatten() {
            let f = e.path().join("case.dstudy");
            if !f.exists() {
                continue;
            }
            let st = Study::load(&f).unwrap();
            let runs = run(&st, &e.path(), None).unwrap();
            let v = Verdict::of(&runs);
            assert!(v.failed == 0 && v.errors == 0 && v.passed > 0, "{}: {}: {:?}", e.path().display(), v.words(), runs.iter().flat_map(|r| r.checks.iter().map(|c| c.text.clone())).collect::<Vec<_>>());
            n += 1;
        }
        assert!(n >= 6, "only {n} reference cases found in {}", root.display());
    }

    /// The example studies (0.8.6) parse, run and pass every check; the switched inverter's start
    /// agrees with the average model's within 1 %, and the junction settles at the ambient plus
    /// R_th·P (0.4 K/W).
    #[test]
    fn example_studies_pass() {
        assert_eq!(examples().len(), EXAMPLES.len());
        let mut all = BTreeMap::new();
        for (id, _) in EXAMPLES {
            let st = Study::load(Path::new(&format!("example:{id}"))).unwrap();
            let runs = run(&st, Path::new("."), None).unwrap();
            let v = Verdict::of(&runs);
            assert_eq!((v.failed, v.errors), (0, 0), "{id}: {}: {:?}", v.words(), runs.iter().flat_map(|r| r.checks.iter().filter(|c| !c.pass).map(|c| c.text.clone())).collect::<Vec<_>>());
            assert!(v.passed >= 7, "{id}");
            for r in runs {
                for c in r.checks {
                    all.insert(format!("{id}/{}/{}/{}", r.name, c.signal, c.kind), c.value.unwrap_or(f64::NAN));
                }
            }
        }
        let pair = |k: &str| (all[&format!("pmsm-shaft/start/{k}")], all[&format!("pmsm-shaft/start, switched inverter/{k}")]);
        for k in ["Load speed/settling", "Motor.T_e/peak", "Shaft torque/peak"] {
            let (a, b) = pair(k);
            assert!((a - b).abs() <= 0.01 * a.abs(), "{k}: average {a}, switched {b}");
        }
        let (p, t) = (all["inverter-heating/rated load, 40 °C/Inverter losses.P_loss/mean"], all["inverter-heating/rated load, 40 °C/Junction temperature.T/final"]);
        assert!((t - (40.0 + 0.4 * p)).abs() < 0.5, "T_j {t} against 40 + 0.4·{p}");
        assert!(Study::load(Path::new("example:nope")).unwrap_err().contains("pmsm-shaft"));
    }

    fn study(cases: &str) -> Study {
        Study::parse(&format!(r#"{{ "study": "msd", "model": "example:msd", "inputs": {{ "zeta": {{ "value": 0.2, "source": "specified", "ref": "test" }} }}, "cases": {cases} }}"#)).unwrap()
    }

    fn get<'a>(r: &'a Results, n: &str) -> &'a [f64] {
        &r.y[r.chans.iter().position(|c| c.name == n).unwrap()]
    }

    /// The mass–spring–damper (m = 1, k = 10, ζ = 0.2, a 10 N step at 0.5 s) against closed
    /// forms: final values, the peak and its time; a stiffer spring; and a free release from where
    /// the first case ended.
    #[test]
    fn three_cases_against_closed_forms() {
        let st = study(r#"[
            { "name": "step", "stop": 10, "sim": { "max_step": 0.002 } },
            { "name": "stiff spring", "stop": 10, "set": { "k": 40 }, "sim": { "max_step": 0.002 } },
            { "name": "release", "stop": 14, "from": "step", "params": { "Force": { "final": 0 } }, "sim": { "max_step": 0.002 } } ]"#);
        let runs = run(&st, Path::new("."), None).unwrap();
        assert_eq!(runs.len(), 3);
        let z: f64 = 0.2;
        let mp = (-std::f64::consts::PI * z / (1.0 - z * z).sqrt()).exp();
        for (i, k) in [(0, 10.0), (1, 40.0)] {
            let r = runs[i].results.as_ref().unwrap();
            let x = get(r, "Position");
            let (xs, wn): (f64, f64) = (10.0 / k, k.sqrt());
            let (imax, peak) = x.iter().enumerate().fold((0, f64::MIN), |a, (j, v)| if *v > a.1 { (j, *v) } else { a });
            assert!((peak / xs - (1.0 + mp)).abs() < 2e-3, "case {i}: peak {peak} against {}", xs * (1.0 + mp));
            let tp = 0.5 + std::f64::consts::PI / (wn * (1.0 - z * z).sqrt());
            assert!((r.t[imax] - tp).abs() < 5e-3, "case {i}: peak at {} against {tp}", r.t[imax]);
            assert!((x.last().unwrap() - xs).abs() < 2e-3 * xs, "case {i}: final");
        }
        // The release starts at 10 s from the first case's end and decays freely.
        let (a, r) = (runs[0].results.as_ref().unwrap(), runs[2].results.as_ref().unwrap());
        assert_eq!(runs[2].start, 10.0);
        assert!(runs[2].notes[0].contains("'step'"));
        let (x0, v0) = (*get(a, "Position").last().unwrap(), *get(a, "Velocity").last().unwrap());
        assert_eq!(r.t[0], 10.0);
        assert!((get(r, "Position")[0] - x0).abs() < 1e-12);
        let wn = 10f64.sqrt();
        let wd = wn * (1.0 - z * z).sqrt();
        for (j, t) in r.t.iter().enumerate().step_by(97) {
            let tau = t - 10.0;
            let want = (-z * wn * tau).exp() * (x0 * (wd * tau).cos() + (v0 + z * wn * x0) / wd * (wd * tau).sin());
            assert!((get(r, "Position")[j] - want).abs() < 1e-4, "release at {t}: {} against {want}", get(r, "Position")[j]);
        }
        // The study's checks were measured on each case.
        assert!(runs.iter().all(|r| r.checks.is_empty()));
        // The effective inputs say where each value came from.
        assert!(runs[1].results.as_ref().unwrap().inputs.vars.iter().any(|v| v.name == "k" && v.value == "40" && v.from == "run"));
    }

    #[test]
    fn one_case_runs_with_the_cases_it_starts_from() {
        let st = study(r#"[ { "name": "a", "stop": 1 }, { "name": "b", "stop": 1 }, { "name": "c", "stop": 2, "from": "a" } ]"#);
        assert_eq!(st.plan(Some("c")).unwrap(), vec![0, 2]);
        let runs = run(&st, Path::new("."), Some("c")).unwrap();
        assert_eq!(runs.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["a", "c"]);
        assert!(runs.iter().all(|r| r.results.is_ok()));
        // A text value is a new expression for the variable.
        let st = study(r#"[ { "name": "heavy", "stop": 1, "set": { "m": "2*1.5" } } ]"#);
        let r = run(&st, Path::new("."), None).unwrap();
        assert!(r[0].results.as_ref().unwrap().inputs.vars.iter().any(|v| v.name == "m" && v.value == "3"));
    }

    #[test]
    fn mistakes_are_named() {
        let bad = |t: &str| Study::parse(t).unwrap_err();
        assert!(bad(r#"{ "model": "example:msd", "cases": [] }"#).contains("no cases"));
        assert!(bad(r#"{ "cases": [ { "name": "a" } ] }"#).contains("\"model\""));
        assert!(bad(r#"{ "model": "example:msd", "cases": [ { "name": "a" }, { "name": "a" } ] }"#).contains("Two cases"));
        assert!(bad(r#"{ "model": "example:msd", "cases": [ { "name": "b", "from": "a" }, { "name": "a" } ] }"#).contains("not a case before it"));
        assert!(bad(r#"{ "model": "example:msd", "cases": [ { "name": "a", "stop": -1 } ] }"#).contains("positive"));
        assert!(bad(r#"{ "model": "example:msd", "inputs": { "k": { "source": "guessed" } }, "cases": [ { "name": "a" } ] }"#).contains("guessed"));
        assert!(bad("{ nope").contains("not valid"));
        let st = Study::parse(r#"{ "model": "example:msd", "inputs": { "kk": { "value": 3 } }, "cases": [ { "name": "a" } ] }"#).unwrap();
        assert!(run(&st, Path::new("."), None).err().unwrap().contains("'kk'"));
        assert!(st.plan(Some("zz")).unwrap_err().contains("No case called 'zz'"));
        // Errors inside a case are that case's result; the rest still run.
        let st = study(r#"[ { "name": "a", "stop": 1, "set": { "kk": 2 } }, { "name": "b", "stop": 1, "params": { "Nope": { "k": 1 } } },
                         { "name": "c", "stop": 1, "from": "op:Trim" }, { "name": "d", "stop": 1 }, { "name": "e", "stop": 0.5, "from": "d" } ]"#);
        let r = run(&st, Path::new("."), None).unwrap();
        assert!(r[0].results.as_ref().err().unwrap().contains("'kk'"));
        assert!(r[1].results.as_ref().err().unwrap().contains("Nope"));
        assert!(r[2].results.as_ref().err().unwrap().contains("no operating point 'Trim'"));
        assert!(r[3].results.is_ok());
        assert!(r[4].results.as_ref().err().unwrap().contains("must be after the start"));
        assert_eq!(slug(" Load step #2 "), "load-step-2");
    }

    /// Checks in a study: measured on each case, a deliberate failure named, the verdict and the
    /// exit code.
    #[test]
    fn checks_give_the_verdict() {
        let st = study(r#"[
            { "name": "step", "stop": 10, "sim": { "max_step": 0.002 }, "checks": [
                { "signal": "Position", "kind": "overshoot", "max": 55, "target": 1, "interval": [0.5, 10] },
                { "signal": "Position", "kind": "final", "min": 0.99, "max": 1.01, "unit": "m" },
                { "signal": "Position", "kind": "peak", "max": 1.5, "unit": "m" } ] },
            { "name": "missing", "stop": 1, "checks": [ { "signal": "Speed", "kind": "peak", "max": 1 } ] } ]"#);
        let runs = run(&st, Path::new("."), None).unwrap();
        let c = &runs[0].checks;
        // Overshoot from the step at 0.5 s: 100·e^(−πζ/√(1−ζ²)) = 52.66 %.
        assert!(c[0].pass && (c[0].value.unwrap() - 52.662).abs() < 0.2, "{}", c[0].text);
        assert!(c[1].pass, "{}", c[1].text);
        assert!(!c[2].pass && c[2].text.starts_with("Position peak: 1.52") && c[2].text.ends_with("limit ≤ 1.5 m: FAIL"), "{}", c[2].text);
        assert!(runs[1].checks[0].error.as_deref().unwrap().contains("no logged signal 'Speed'"));
        let v = Verdict::of(&runs);
        assert_eq!((v.passed, v.failed, v.errors, v.code()), (2, 1, 1, 2));
        assert_eq!(Verdict::of(&runs[..1]).code(), 1);
        assert!(Study::parse(r#"{ "model": "example:msd", "cases": [ { "name": "a", "checks": [ { "signal": "x", "kind": "peak" } ] } ] }"#).unwrap_err().starts_with("Case 'a': "));
    }
}
