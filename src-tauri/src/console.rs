//! The Python console (0.6.2): its own Python process (py/console.py), separate from the analysis
//! engine, started on first use. A command's printed output and figures stream to the window as
//! events; the console's requests on `model` are answered here on the open model (main.rs), so
//! a run of the console's code can change the model like any edit. Stop kills the process: a
//! hung or crashed script never freezes the window, and the next command starts a fresh one.
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{mpsc, Mutex};
use std::time::Duration;
use tauri::AppHandle;

const START: Duration = Duration::from_secs(180);

struct Io {
    stdin: ChildStdin,
    lines: mpsc::Receiver<String>,
}

/// The process's pipes (held while a command runs) and the process itself (kept apart, so Stop
/// can kill it while a command is running).
#[derive(Default)]
pub struct Console {
    io: Mutex<Option<Io>>,
    child: Mutex<Option<Child>>,
    next: Mutex<u64>,
}

/// What a command printed, drew and returned.
pub enum Line {
    Out(Value),
    Plot(Value),
    /// A request on the open model, answered by the caller: (mid, request).
    Model(u64, Value),
}

impl Console {
    fn start(&self, app: &AppHandle) -> Result<Io, String> {
        let (python, script) = crate::py::paths(app, "console.py")?;
        let mut cmd = Command::new(&python);
        cmd.arg("-X").arg("utf8").arg(&script).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut child = cmd.spawn().map_err(|e| format!("The Python console could not start: {e}. Looked for {}.", python.display()))?;
        let (stdin, stdout) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for l in stdout.lines() {
                let Ok(l) = l else { break };
                if tx.send(l).is_err() {
                    break;
                }
            }
        });
        *self.child.lock().unwrap_or_else(|e| e.into_inner()) = Some(child);
        match lines.recv_timeout(START) {
            Ok(l) if serde_json::from_str::<Value>(&l).map(|v| v["ready"] == true).unwrap_or(false) => Ok(Io { stdin, lines }),
            _ => {
                self.stop();
                Err("The Python console did not start (is the Python runtime unpacked? Help › Engine Version shows the analysis engine's state).".into())
            }
        }
    }

    /// Send a request ({"code"} or {"setup", "vars"}), handing each line to `on` (whose answer,
    /// if any, goes back to the console); returns the "done" line.
    pub fn run(&self, app: &AppHandle, req: Value, mut on: impl FnMut(Line) -> Option<Value>) -> Result<Value, String> {
        let mut io = self.io.lock().unwrap_or_else(|e| e.into_inner());
        if io.is_none() {
            *io = Some(self.start(app)?);
        }
        let id = {
            let mut n = self.next.lock().unwrap_or_else(|e| e.into_inner());
            *n += 1;
            *n
        };
        let w = io.as_mut().unwrap();
        let mut req = req;
        req["id"] = json!(id);
        if writeln!(w.stdin, "{req}").and_then(|_| w.stdin.flush()).is_err() {
            *io = None;
            return Err("The console had stopped; run the command again to start a fresh one.".into());
        }
        loop {
            let Ok(line) = io.as_mut().unwrap().lines.recv() else {
                *io = None;
                return Err("Stopped. The console starts afresh with the next command (its variables are gone).".into());
            };
            let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
            if v["id"].as_u64() != Some(id) {
                continue;
            }
            let l = if v.get("out").is_some() {
                Line::Out(v)
            } else if let Some(p) = v.get("plot") {
                Line::Plot(p.clone())
            } else if let Some(q) = v.get("model") {
                Line::Model(v["mid"].as_u64().unwrap_or(0), q.clone())
            } else if v["done"] == true {
                return Ok(v);
            } else {
                continue;
            };
            if let Some(answer) = on(l) {
                let w = io.as_mut().unwrap();
                if writeln!(w.stdin, "{answer}").and_then(|_| w.stdin.flush()).is_err() {
                    *io = None;
                    return Err("The console stopped while the app answered it.".into());
                }
            }
        }
    }

    /// Kill the process (a running command then ends with "Stopped").
    pub fn stop(&self) {
        if let Some(mut c) = self.child.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

impl Drop for Console {
    fn drop(&mut self) {
        self.stop();
    }
}
