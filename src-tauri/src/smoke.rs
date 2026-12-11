//! The smoke test (0.7.0): `datum-sim --smoke report.json` opens the window as usual; the window
//! then drives the real bridge (`ui/src/smoke.ts`: open an example, check, run with its setup
//! script, sweep, the console, the Python engine) and hands its report here. The app writes the
//! report and quits: exit code 0 when every step passed, 1 when one failed, 2 when it timed out.
//! The release workflow runs it on the installed app before publishing.

use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::Duration;
use tauri::AppHandle;

/// How long the whole smoke test may take (the first run unpacks the bundled Python).
const LIMIT: Duration = Duration::from_secs(900);

/// The report file, when the app was started with `--smoke FILE`.
pub fn target() -> Option<PathBuf> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|a| a == "--smoke").and_then(|i| args.get(i + 1)).map(PathBuf::from)
}

/// Quit with a timeout report if the window never finishes.
pub fn watchdog() {
    if let Some(p) = target() {
        std::thread::spawn(move || {
            std::thread::sleep(LIMIT);
            let _ = std::fs::write(&p, json!({ "ok": false, "error": format!("The smoke test did not finish within {} s.", LIMIT.as_secs()) }).to_string());
            std::process::exit(2);
        });
    }
}

#[tauri::command]
pub fn smoke_target() -> Option<String> {
    target().map(|p| p.display().to_string())
}

#[tauri::command]
pub fn smoke_done(app: AppHandle, report: Value) -> Result<(), String> {
    let p = target().ok_or("The app was not started with --smoke.")?;
    let ok = report["ok"].as_bool() == Some(true);
    std::fs::write(&p, serde_json::to_string_pretty(&report).unwrap_or_default()).map_err(|e| format!("{}: {e}", p.display()))?;
    app.exit(if ok { 0 } else { 1 });
    Ok(())
}
