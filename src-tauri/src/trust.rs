//! Trust (0.8.9, audit SIM-04): a model from elsewhere may carry Python (a setup script, Python
//! blocks). The app runs none of it until the person trusts the model. Trust is kept as the
//! SHA-256 of the file's text, in `trusted.json` beside the options, so a changed file asks
//! again. New models, the examples and models saved while trusted are trusted.

use crate::{options_file, out, Out, St, R};
use datum_core::bundle::sha256_hex;
use std::collections::BTreeSet;
use std::path::PathBuf;
use tauri::{AppHandle, State};

fn store(app: &AppHandle) -> Option<PathBuf> {
    options_file(app).map(|f| f.with_file_name("trusted.json"))
}

fn read(app: &AppHandle) -> BTreeSet<String> {
    store(app).and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Whether this file text was trusted before.
pub fn known(app: &AppHandle, text: &str) -> bool {
    read(app).contains(&sha256_hex(text.as_bytes()))
}

/// Remember a file's text (or its hash) as trusted.
pub fn add_hash(app: &AppHandle, sha: &str) {
    let mut s = read(app);
    if s.insert(sha.to_string()) {
        if let Some(f) = store(app) {
            let _ = std::fs::write(f, serde_json::to_string(&s).unwrap_or_default());
        }
    }
}

pub fn add(app: &AppHandle, text: &str) {
    add_hash(app, &sha256_hex(text.as_bytes()));
}

/// The message when untrusted Python would run.
pub fn refusal(code: &[String]) -> String {
    format!(
        "This model has Python code that has not run: {}. It came from a file you have not trusted, so it runs nothing until you choose Trust This Model (the bar above the diagram). Do that only if you know where the model came from.",
        code.join(", ")
    )
}

/// Trust the open model: its Python may now run. A saved, unchanged file is remembered.
#[tauri::command]
pub fn trust_model(app: AppHandle, st: State<St>) -> R<Out> {
    let mut a = st.lock();
    a.trusted = true;
    if let (Some(p), false) = (a.doc.path.clone(), a.doc.dirty) {
        if let Ok(text) = std::fs::read_to_string(&p) {
            add(&app, &text);
        }
    }
    Ok(out(&a))
}

/// Trust a model by its file's hash (a study's or a bundle's model, 0.8.9).
#[tauri::command]
pub fn trust_hash(app: AppHandle, sha: String) -> R<()> {
    if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Not a SHA-256.".into());
    }
    add_hash(&app, &sha.to_ascii_lowercase());
    Ok(())
}

/// The Python the open model would run, with its text, for Show Code: [{what, code}].
#[tauri::command]
pub fn trust_code(st: State<St>) -> Vec<serde_json::Value> {
    fn walk(d: &datum_core::model::Diagram, path: &str, out: &mut Vec<serde_json::Value>) {
        for b in &d.blocks {
            let p = if path.is_empty() { b.name.clone() } else { format!("{path}/{}", b.name) };
            if b.kind == "PyBlock" {
                out.push(serde_json::json!({ "what": format!("Python block '{p}'"), "code": datum_core::blocks::param(b, "code") }));
            }
            if let Some(sd) = &b.sub {
                walk(sd, &p, out);
            }
        }
    }
    let a = st.lock();
    let m = &a.doc.m;
    let mut out: Vec<serde_json::Value> = m.scripts.iter().filter(|s| s.setup).map(|s| serde_json::json!({ "what": format!("setup script '{}'", s.name), "code": s.code })).collect();
    walk(&m.root, "", &mut out);
    out
}
