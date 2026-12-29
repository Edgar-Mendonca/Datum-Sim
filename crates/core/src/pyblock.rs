//! The Python block (0.6.5): a block whose output is a Python function of time and its input,
//! `def f(t, u): return …`. Each block runs its code in its own Python process (py/pyblock.py),
//! started on the block's first evaluation (so checking a model never starts Python) and ended
//! when the run ends. Continuous blocks call f at every evaluation and must be pure; with a
//! sample time, f is called once per sample, in order, so it may keep state in globals.
//!
//! The host (the app, the command line) says which Python and script to use (`set_python`);
//! without that, a model with a Python block cannot run, and says so.
use crate::rt::{Ctx, Rate, Rt};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// How long one call of f may take before the block gives up (0.8.9, audit SIM-05). Starting
/// Python and loading the code may take `LOAD_MS`.
pub static CALL_MS: AtomicU64 = AtomicU64::new(10_000);
pub const LOAD_MS: u64 = 60_000;
/// Bumped by `cancel` (the app's Stop): a block waiting for Python gives up at once.
static CANCEL: AtomicU64 = AtomicU64::new(0);

/// Stop every Python block that is waiting for an answer (the run then stops with a note).
pub fn cancel() {
    CANCEL.fetch_add(1, Ordering::Relaxed);
}

static PYTHON: OnceLock<Mutex<Option<(PathBuf, PathBuf)>>> = OnceLock::new();

/// The Python interpreter and py/pyblock.py, set once by the host.
pub fn set_python(python: PathBuf, script: PathBuf) {
    *PYTHON.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|e| e.into_inner()) = Some((python, script));
}

fn python() -> Option<(PathBuf, PathBuf)> {
    PYTHON.get().and_then(|m| m.lock().unwrap_or_else(|e| e.into_inner()).clone())
}

/// The interpreter Python blocks use, if set (for the run manifest, 0.9.9).
pub fn python_path() -> Option<PathBuf> {
    python().map(|p| p.0)
}

/// Whether a Python is set (compile checks this, so the error comes before Run).
pub fn available() -> bool {
    python().is_some()
}

struct Proc {
    child: Child,
    stdin: ChildStdin,
    /// Lines from Python, read on their own thread so a wait can time out.
    lines: Receiver<String>,
    /// The cancel count when this process started.
    gen: u64,
}

impl Proc {
    fn start(code: &str, width: usize) -> Result<Proc, String> {
        let (py, script) = python().ok_or("The Python block needs Python: run the model in the app (or set DATUM_PYTHON for the command line).")?;
        let mut cmd = Command::new(&py);
        cmd.arg("-X").arg("utf8").arg(&script).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut child = cmd.spawn().map_err(|e| format!("Python could not start ({}): {e}", py.display()))?;
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let stdout = BufReader::new(child.stdout.take().ok_or("no stdout")?);
        let (tx, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for l in stdout.lines() {
                match l {
                    Ok(l) => {
                        if tx.send(l).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
        let mut p = Proc { child, stdin, lines, gen: CANCEL.load(Ordering::Relaxed) };
        p.ask(&json!({ "load": code, "width": width }), LOAD_MS)?;
        Ok(p)
    }

    /// Send a request and wait for its answer, at most `ms`, giving up at once on Stop.
    fn ask(&mut self, q: &Value, ms: u64) -> Result<Value, String> {
        writeln!(self.stdin, "{q}").and_then(|_| self.stdin.flush()).map_err(|_| "Python stopped.".to_string())?;
        let end = Instant::now() + Duration::from_millis(ms);
        let line = loop {
            if CANCEL.load(Ordering::Relaxed) != self.gen {
                return Err("stopped while waiting for Python".into());
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(format!("f did not answer within {} s (an endless loop, or a call far too slow for a block)", ms as f64 / 1000.0));
            }
            match self.lines.recv_timeout(left.min(Duration::from_millis(50))) {
                Ok(l) => break l,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => return Err("Python stopped.".into()),
            }
        };
        let v: Value = serde_json::from_str(&line).map_err(|e| format!("Python answered something unreadable: {e}"))?;
        match v.get("error").and_then(Value::as_str) {
            Some(e) => Err(e.to_string()),
            None => Ok(v),
        }
    }
}

impl Drop for Proc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The process and the first error, shared by the block's clones (sweeps, live tuning).
#[derive(Default)]
struct Shared {
    proc: Option<Proc>,
    fault: Option<String>,
    /// The last sample's (t, u, y): out() at a sample and update() at the same time share one
    /// call. Keyed by the input too (0.9.6, audit SIM-14): inside an algebraic loop the input is
    /// still settling at the sample, and an answer for an earlier input would be stale.
    last: Option<(f64, Vec<f64>, Vec<f64>)>,
}

#[derive(Clone)]
pub struct PyFn {
    code: Arc<String>,
    width: usize,
    ts: f64,
    held: Vec<f64>,
    sh: Arc<Mutex<Shared>>,
}

impl PyFn {
    pub fn new(code: &str, width: usize, ts: f64) -> PyFn {
        PyFn { code: Arc::new(code.to_string()), width, ts, held: vec![0.0; width], sh: Arc::default() }
    }

    /// Call f(t, u); on an error, keep the first one (the run stops at the next step) and give NaN.
    fn call(&self, t: f64, u: &[f64]) -> Vec<f64> {
        let mut sh = self.sh.lock().unwrap_or_else(|e| e.into_inner());
        if sh.fault.is_some() {
            return vec![f64::NAN; self.width];
        }
        let r = (|| {
            if sh.proc.is_none() {
                sh.proc = Some(Proc::start(&self.code, self.width)?);
            }
            let a = sh.proc.as_mut().unwrap().ask(&json!({ "t": t, "u": u }), CALL_MS.load(Ordering::Relaxed))?;
            let y: Vec<f64> = a["y"].as_array().ok_or("no y")?.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect();
            if y.len() != self.width {
                return Err(format!("f returned {} values; the block's output width is {}", y.len(), self.width));
            }
            Ok(y)
        })();
        match r {
            Ok(y) => y,
            Err(e) => {
                sh.fault = Some(e);
                sh.proc = None;
                vec![f64::NAN; self.width]
            }
        }
    }

    fn hit(&self, t: f64) -> bool {
        crate::rt::is_hit(t, self.ts)
    }
}

impl Rt for PyFn {
    fn save(&self) -> Vec<f64> {
        crate::rt::Pack::default().v(&self.held).0
    }
    fn load(&mut self, s: &[f64]) -> bool {
        crate::rt::unpack(s, |r| {
            self.held = r.v()?;
            Some(())
        })
    }
    fn rate(&self) -> Rate {
        if self.ts > 0.0 { Rate::Discrete(self.ts) } else { Rate::Continuous }
    }
    fn out(&self, c: &Ctx, _: &[f64], u: &[f64], y: &mut [f64]) {
        if self.ts <= 0.0 {
            y.copy_from_slice(&self.call(c.t, u));
            return;
        }
        if c.major && self.hit(c.t) {
            let cached = self.sh.lock().unwrap_or_else(|e| e.into_inner()).last.as_ref().filter(|l| l.0 == c.t && l.1 == u).map(|l| l.2.clone());
            let v = cached.unwrap_or_else(|| {
                let v = self.call(c.t, u);
                self.sh.lock().unwrap_or_else(|e| e.into_inner()).last = Some((c.t, u.to_vec(), v.clone()));
                v
            });
            y.copy_from_slice(&v);
        } else {
            y.copy_from_slice(&self.held);
        }
    }
    fn update(&mut self, c: &Ctx, _: &mut [f64], _: &[f64]) {
        if self.ts > 0.0 && self.hit(c.t) {
            if let Some((t, _, v)) = self.sh.lock().unwrap_or_else(|e| e.into_inner()).last.clone() {
                if t == c.t {
                    self.held = v;
                }
            }
        }
    }
    fn next_hit(&self, t: f64) -> f64 {
        if self.ts > 0.0 {
            crate::rt::next_sample(t, self.ts)
        } else {
            f64::INFINITY
        }
    }
    fn fault(&self) -> Option<String> {
        self.sh.lock().unwrap_or_else(|e| e.into_inner()).fault.clone()
    }
    fn clone_box(&self) -> Box<dyn Rt> {
        Box::new(self.clone())
    }
}
