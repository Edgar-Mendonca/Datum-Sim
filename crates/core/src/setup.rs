//! Setup scripts (0.6.3), one path for every entry point since 0.6.11. A model's setup script runs
//! inside `compile`, so Run, sweeps, analyses, the check, the command line and Python all get the
//! same inputs. The order is: the model's values, then what the setup script sets, then the case's
//! own overrides (a sweep value, a live-tuning slider, `--set`), which win.
//!
//! The script runs in Python (py/setup_runner.py) in one long-lived process, with a time limit.
//! Answers are kept per (script, input values), so compiling the same model again (the view, a
//! check, live tuning) does not run it again.
//!
//! The host (the app, the command line) says which Python and runner to use (`set_python`); when
//! it found none it says why (`set_missing`), and a model with a setup script stops with that.
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// What a setup script did for one run.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Outcome {
    /// The script's name.
    pub name: String,
    /// The model variables it set (only those that changed).
    pub set: BTreeMap<String, f64>,
    /// What it printed (the last 4000 characters).
    pub output: String,
}

/// How long a setup script may run.
pub const LIMIT: Duration = Duration::from_secs(60);

struct Proc {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl Drop for Proc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Default)]
struct Runner {
    python: Option<(PathBuf, PathBuf)>,
    missing: Option<String>,
    proc: Option<Proc>,
    cache: HashMap<String, Result<(BTreeMap<String, f64>, String), String>>,
}

fn runner() -> std::sync::MutexGuard<'static, Runner> {
    static R: OnceLock<Mutex<Runner>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(Runner::default())).lock().unwrap_or_else(|e| e.into_inner())
}

/// The Python interpreter and py/setup_runner.py, set by the host.
pub fn set_python(python: PathBuf, script: PathBuf) {
    let mut r = runner();
    r.python = Some((python, script));
    r.missing = None;
    r.proc = None;
    r.cache.clear();
}

/// No Python was found: why, and what to do (shown when a model with a setup script is compiled).
pub fn set_missing(why: String) {
    let mut r = runner();
    r.python = None;
    r.missing = Some(why);
    r.proc = None;
}

fn start(py: &PathBuf, script: &PathBuf) -> Result<Proc, String> {
    let mut cmd = Command::new(py);
    cmd.arg("-X").arg("utf8").arg(script).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd.spawn().map_err(|e| format!("Python could not start ({}): {e}", py.display()))?;
    let stdin = child.stdin.take().ok_or("no stdin")?;
    let out = BufReader::new(child.stdout.take().ok_or("no stdout")?);
    let (tx, lines) = channel();
    std::thread::spawn(move || {
        for l in out.lines().map_while(Result::ok) {
            if tx.send(l).is_err() {
                break;
            }
        }
    });
    Ok(Proc { child, stdin, lines })
}

/// Run a setup script with the model variables' values; the variables it changed and what it
/// printed. Errors carry the script's own traceback.
pub fn run(code: &str, seeds: &BTreeMap<String, f64>) -> Result<(BTreeMap<String, f64>, String), String> {
    let key = format!("{code}\u{0}{}", seeds.iter().map(|(k, v)| format!("{k}={v:?}")).collect::<Vec<_>>().join(","));
    let mut r = runner();
    if let Some(a) = r.cache.get(&key) {
        return a.clone();
    }
    let Some((py, script)) = r.python.clone() else {
        return Err(r.missing.clone().unwrap_or_else(|| "A setup script needs Python, and none is set.".into()));
    };
    if r.proc.is_none() {
        r.proc = Some(start(&py, &script)?);
    }
    let q = json!({ "setup": code, "vars": seeds });
    let p = r.proc.as_mut().unwrap();
    let sent = writeln!(p.stdin, "{q}").and_then(|_| p.stdin.flush());
    let line = match sent {
        Ok(()) => p.lines.recv_timeout(LIMIT).map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    };
    let ans = match line {
        Ok(l) => {
            let v: Value = serde_json::from_str(&l).map_err(|e| format!("Python answered something unreadable: {e}"))?;
            match v.get("error").and_then(Value::as_str) {
                Some(e) => Err(e.trim_end().to_string()),
                None => {
                    let set = v["overrides"].as_object().map(|o| o.iter().filter_map(|(k, x)| x.as_f64().map(|f| (k.clone(), f))).collect()).unwrap_or_default();
                    Ok((set, v["output"].as_str().unwrap_or("").to_string()))
                }
            }
        }
        Err(_) => {
            // Stopped or too slow: end the process; the next run starts a fresh one.
            r.proc = None;
            return Err(format!("it did not finish within {} s, or Python stopped ({})", LIMIT.as_secs(), py.display()));
        }
    };
    if r.cache.len() > 256 {
        r.cache.clear();
    }
    r.cache.insert(key, ans.clone());
    ans
}

/// For tests: a Python to use, from DATUM_PYTHON or the one on the PATH, when it can run.
#[cfg(test)]
pub fn test_python() -> Option<PathBuf> {
    let py: PathBuf = std::env::var_os("DATUM_PYTHON").map(PathBuf::from).unwrap_or_else(|| (if cfg!(windows) { "python" } else { "python3" }).into());
    Command::new(&py).arg("-c").arg("pass").output().ok().filter(|o| o.status.success()).map(|_| py)
}

#[cfg(test)]
pub fn test_runner() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../py/setup_runner.py")
}
