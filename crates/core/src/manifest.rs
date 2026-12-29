//! The run manifest (0.9.9, audit SIM-16): what a run used, so it can be repeated and checked.
//! The model's SHA-256 as it ran, every input file a block read with its SHA-256, the engine's
//! version, the resolved settings and variable values, the setup script's hash, the Python and
//! its packages' versions when Python ran, and every live change with its time.

use crate::bundle::sha256_hex;
use crate::compile::{code_in, Results};
use crate::model::{Diagram, Model};
use serde::Serialize;
use std::path::Path;
use std::sync::OnceLock;

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct FileHash {
    pub block: String,
    pub file: String,
    /// Empty when the file could not be read.
    pub sha256: String,
}

/// A variable moved while the model ran (live tuning), at simulated time `t`.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct LiveChange {
    pub t: f64,
    pub name: String,
    pub value: f64,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Manifest {
    pub engine: String,
    pub created: String,
    /// The model as it ran (its saved form), and its file on disk if it has one.
    pub model_sha256: String,
    pub model_file: Option<String>,
    pub file_sha256: Option<String>,
    /// True when the run used changes not saved in the file.
    pub unsaved: bool,
    pub files: Vec<FileHash>,
    pub settings: crate::model::SimSettings,
    pub vars: Vec<(String, String, String)>,
    pub setup: Option<(String, String)>,
    pub python: Option<String>,
    pub live: Vec<LiveChange>,
    pub t_end: f64,
    pub steps: u64,
    pub events: u64,
    pub truncated: bool,
}

/// Every block parameter that names a file the run reads (To File writes, so it is left out).
fn files_read(d: &Diagram, path: &str, out: &mut Vec<(String, String)>) {
    for b in &d.blocks {
        let p = if path.is_empty() { b.name.clone() } else { format!("{path}/{}", b.name) };
        if b.kind != "ToFile" {
            if let Some(f) = b.params.get("file").filter(|f| !f.trim().is_empty()) {
                out.push((p.clone(), f.clone()));
            }
        }
        if let Some(s) = &b.sub {
            files_read(s, &p, out);
        }
    }
}

/// The Python that runs Python blocks and setup scripts, with its packages' versions; asked once
/// per process (a second at most), and only for models with Python.
pub fn python_info() -> Option<String> {
    static INFO: OnceLock<Option<String>> = OnceLock::new();
    INFO.get_or_init(|| {
        let py = crate::pyblock::python_path()?;
        let mut cmd = std::process::Command::new(&py);
        cmd.args(["-c", "import sys, importlib\nv=[]\nfor m in ('numpy','scipy','control'):\n    try: v.append(m+' '+importlib.import_module(m).__version__)\n    except Exception: pass\nprint('Python '+sys.version.split()[0]+(', ' if v else '')+', '.join(v))"]);
        cmd.stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd.spawn().ok()?;
        let t0 = std::time::Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if t0.elapsed().as_secs() < 20 => std::thread::sleep(std::time::Duration::from_millis(20)),
                _ => {
                    let _ = child.kill();
                    return None;
                }
            }
        }
        let out = child.wait_with_output().ok()?;
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|s| !s.is_empty())
    })
    .clone()
}

/// The manifest of a run of `m` (read from `path` if it has a file) that gave `r`.
pub fn of(m: &Model, path: Option<&Path>, r: &Results) -> Manifest {
    let text = crate::model::to_json(m);
    let model_sha256 = sha256_hex(text.as_bytes());
    let file_sha256 = path.and_then(|p| std::fs::read(p).ok()).map(|b| sha256_hex(&b));
    let base = path.and_then(|p| p.parent());
    let mut fs = vec![];
    files_read(&m.root, "", &mut fs);
    let files = fs.into_iter().map(|(block, file)| {
        let p = match base {
            Some(b) if Path::new(&file).is_relative() => b.join(&file),
            _ => Path::new(&file).to_path_buf(),
        };
        FileHash { block, file, sha256: std::fs::read(p).map(|b| sha256_hex(&b)).unwrap_or_default() }
    }).collect();
    let setup = m.scripts.iter().find(|s| s.setup).map(|s| (s.name.clone(), sha256_hex(s.code.as_bytes())));
    Manifest {
        engine: env!("CARGO_PKG_VERSION").into(),
        created: crate::report::now(),
        unsaved: file_sha256.as_ref().is_some_and(|f| *f != model_sha256),
        model_sha256,
        model_file: path.map(|p| p.display().to_string()),
        file_sha256,
        files,
        settings: r.inputs.settings.clone(),
        vars: r.inputs.vars.iter().map(|v| (v.name.clone(), v.value.clone(), v.from.to_string())).collect(),
        setup,
        python: if code_in(m).is_empty() { None } else { python_info() },
        live: r.live.clone(),
        t_end: r.t_end,
        steps: r.stats.steps,
        events: r.stats.events,
        truncated: r.truncated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// The manifest (0.9.9): the model's SHA-256 is its file's when saved and unchanged; a change
    /// not saved is flagged; a file a block reads is listed with its SHA-256; a model without
    /// Python asks for no Python version; a live change is recorded at the time it took effect.
    #[test]
    fn a_run_records_what_it_used() {
        let dir = std::env::temp_dir().join(format!("datum-manifest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut m = crate::examples::get("msd").unwrap();
        let f = dir.join("m.dsim");
        std::fs::write(&f, crate::model::to_json(&m)).unwrap();
        let r = crate::compile::simulate(&m, Some(&dir), &BTreeMap::new()).unwrap();
        let a = of(&m, Some(&f), &r);
        assert!(a.file_sha256.as_deref() == Some(a.model_sha256.as_str()) && !a.unsaved && a.python.is_none() && a.engine == env!("CARGO_PKG_VERSION"), "{a:?}");
        assert!(a.vars.iter().any(|v| v.0 == "k" && v.1 == "10" && v.2 == "model") && a.t_end == r.t_end);
        m.vars.iter_mut().find(|v| v.name == "k").unwrap().expr = "20".into();
        assert!(of(&m, Some(&f), &r).unsaved);
        // A file a block reads.
        std::fs::write(dir.join("u.csv"), "time,u\n0,0\n1,1\n").unwrap();
        let mut s = crate::api::Session::new();
        for q in [serde_json::json!({ "cmd": "add", "kind": "FromFile", "name": "Data", "params": { "file": "u.csv" } }), serde_json::json!({ "cmd": "add", "kind": "Scope", "name": "S" }), serde_json::json!({ "cmd": "connect", "from": "Data", "to": "S" })] {
            s.handle(&q).unwrap();
        }
        let r = crate::compile::simulate(&s.doc.m, Some(&dir), &BTreeMap::new()).unwrap();
        let g = dir.join("g.dsim");
        std::fs::write(&g, crate::model::to_json(&s.doc.m)).unwrap();
        let b = of(&s.doc.m, Some(&g), &r);
        assert_eq!(b.files, vec![FileHash { block: "Data".into(), file: "u.csv".into(), sha256: sha256_hex(b"time,u\n0,0\n1,1\n") }]);
        // A live change, as the window's slider makes it: recorded with its time.
        let m = crate::examples::get("msd").unwrap();
        let sim = crate::compile::compile(&m, None, &BTreeMap::new()).unwrap();
        let ctl = crate::compile::Control::default();
        let ids = crate::compile::changed_blocks(&m, None, &BTreeMap::new(), &BTreeMap::from([("k".to_string(), 20.0)])).unwrap();
        let mut s2 = crate::compile::compile(&m, None, &BTreeMap::from([("k".to_string(), 20.0)])).unwrap();
        ctl.swap.lock().unwrap().extend(s2.take_rts(&ids));
        ctl.swap_notes.lock().unwrap().push(("k".into(), 20.0));
        let r = crate::compile::run(sim, Some(&ctl), None).unwrap();
        assert_eq!(r.live, vec![LiveChange { t: 0.0, name: "k".into(), value: 20.0 }]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
