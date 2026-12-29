//! Automation (0.2.1): one session API for the command line and for Python. A session holds one
//! model; requests and answers are JSON, so the command line's `serve` mode is a thin loop and
//! every other language can drive the engine the same way.
//!
//! Blocks are named by their path: "PID", or "DC motor/Gain" inside the subsystem "DC motor".
//! Signals are named as in the scope legends ("DC motor/ω", or a wire's signal name).

use crate::compile::{self, Results};
use crate::doc::{Doc, Op};
use crate::model::{self, Block, Diagram, Model, Var};
use crate::{examples, sweep};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Session {
    pub doc: Doc,
    path: Option<PathBuf>,
}

/// The block at a path of names. Names may themselves hold '/' (a gain called "1/L"), so each
/// level takes the block whose whole name matches the rest of the path, else the subsystem whose
/// name is followed by '/'.
pub fn block_at<'a>(m: &'a Model, path: &str) -> Result<&'a Block, String> {
    let mut rest = path.trim().trim_matches('/');
    if rest.is_empty() {
        return Err("Give a block's name, or its path such as \"DC motor/Gain\".".into());
    }
    let mut d: &Diagram = &m.root;
    loop {
        if let Some(b) = d.blocks.iter().find(|b| b.name == rest) {
            return Ok(b);
        }
        let sub = d.blocks.iter().filter(|b| b.sub.is_some() && rest.starts_with(&format!("{}/", b.name))).max_by_key(|b| b.name.len());
        match sub {
            Some(b) => {
                rest = &rest[b.name.len() + 1..];
                d = b.sub.as_ref().unwrap();
            }
            None => {
                let here: Vec<&str> = d.blocks.iter().map(|b| b.name.as_str()).collect();
                return Err(format!("No block called '{rest}' here. Blocks: {}", here.join(", ")));
            }
        }
    }
}

/// Every block with its path, kind and parameter texts (mask parameters for masked subsystems).
fn blocks_list(m: &Model) -> Vec<Value> {
    fn walk(d: &Diagram, prefix: &str, out: &mut Vec<Value>) {
        for b in &d.blocks {
            if b.kind == "Note" {
                continue;
            }
            let path = format!("{prefix}{}", b.name);
            let keys: Vec<String> = match (&b.mask, crate::blocks::def(&b.kind)) {
                (Some(mk), _) => mk.params.iter().map(|p| p.key.clone()).collect(),
                (None, Some(d)) => d.params.iter().map(|p| p.key.to_string()).collect(),
                _ => vec![],
            };
            let params: BTreeMap<String, String> = keys.into_iter().map(|k| (k.clone(), crate::blocks::param(b, &k))).collect();
            out.push(json!({ "path": path, "kind": b.kind, "params": params, "masked": b.mask.is_some() }));
            if let Some(s) = &b.sub {
                walk(s, &format!("{path}/"), out);
            }
        }
    }
    let mut out = vec![];
    walk(&m.root, "", &mut out);
    out
}

/// Results as JSON: time and the chosen signals (all logged ones when none are named),
/// reduced to at most `points` time points with peaks kept (0 = every point).
pub fn results_json(r: &Results, names: &[String], points: usize) -> Result<Value, String> {
    let cols = pick(r, names)?;
    let (t, ys) = if points > 0 && r.t.len() > points {
        let ys: Vec<&[f64]> = cols.iter().map(|c| r.y[*c].as_slice()).collect();
        // Up to four points a bucket for each signal (its first, last, lowest and highest).
        compile::decimate_multi(&r.t, &ys, r.t[0], *r.t.last().unwrap(), (points / (2 + 2 * ys.len())).max(10))
    } else {
        (r.t.clone(), cols.iter().map(|c| r.y[*c].clone()).collect())
    };
    let signals: Vec<Value> = cols.iter().zip(ys).map(|(c, y)| json!({ "name": r.chans[*c].name, "y": y })).collect();
    Ok(json!({ "t": t, "signals": signals, "stats": r.stats, "truncated": r.truncated, "inputs": r.inputs }))
}

/// Channel indices for signal names (each name must match one logged signal).
pub fn pick(r: &Results, names: &[String]) -> Result<Vec<usize>, String> {
    if names.is_empty() {
        return Ok((0..r.chans.len()).filter(|i| !r.chans[*i].probe).collect());
    }
    names.iter().map(|n| {
        r.chans.iter().position(|c| &c.name == n).ok_or_else(|| {
            let all: Vec<&str> = r.chans.iter().map(|c| c.name.as_str()).collect();
            format!("No logged signal called '{n}'. Logged: {}. Set log_all to log every signal.", all.join(", "))
        })
    }).collect()
}

fn issues_text(e: Vec<compile::Issue>) -> String {
    e.iter().filter(|i| !i.warn).map(|i| i.msg.clone()).collect::<Vec<_>>().join("\n")
}

pub(crate) fn num_or_text(v: &Value) -> Result<String, String> {
    match v {
        Value::Number(n) => Ok(n.to_string()),
        Value::String(s) => Ok(s.clone()),
        Value::Bool(b) => Ok(b.to_string()),
        // A list is a vector [1 2 3]; a list of lists a matrix [1 2; 3 4] (0.6.4).
        Value::Array(rows) if rows.iter().all(Value::is_array) && !rows.is_empty() => {
            let r: Result<Vec<String>, String> = rows.iter().map(|r| row(r.as_array().unwrap())).collect();
            Ok(format!("[{}]", r?.join("; ")))
        }
        Value::Array(xs) => Ok(format!("[{}]", row(xs)?)),
        _ => Err("A value must be a number, text, or a list of numbers".into()),
    }
}

fn row(xs: &[Value]) -> Result<String, String> {
    let v: Result<Vec<String>, String> = xs.iter().map(|x| x.as_f64().map(|f| f.to_string()).ok_or_else(|| "A list must hold numbers".to_string())).collect();
    Ok(v?.join(" "))
}

// ---------------------------------------------------------------- building models (0.6.4)

/// The diagram blocks are added to: the top level, or the subsystem at a path.
fn diagram_at(m: &Model, inside: Option<&str>) -> Result<(u32, String), String> {
    match inside.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok((0, String::new())),
        Some(p) => {
            let b = block_at(m, p)?;
            if b.sub.is_none() {
                return Err(format!("{p} is not a subsystem, so blocks cannot go inside it."));
            }
            Ok((b.id, format!("{}/", p.trim_matches('/'))))
        }
    }
}

/// A free place for a new block: a grid of slots, six to a row, skipping taken ones.
fn free_slot(m: &Model, parent: u32, w: f64, h: f64) -> (f64, f64) {
    let blocks = m.diagram(parent).map(|d| d.blocks.clone()).unwrap_or_default();
    let n = blocks.len();
    (n..n + 400)
        .map(|k| (40.0 + (k % 6) as f64 * 150.0, 40.0 + (k / 6) as f64 * 120.0))
        .find(|(x, y)| !blocks.iter().any(|b| x - 20.0 < b.x + b.w && b.x - 20.0 < x + w && y - 20.0 < b.y + b.h && b.y - 20.0 < y + h))
        .unwrap_or((40.0, 40.0 + (n / 6 + 1) as f64 * 120.0))
}

/// A port: "Name" (its first port), "Name:2" (1-based) or "Name:ω" (the port's label), or
/// ["Name", 2]. Returns the block's id and the port index, if given.
fn port_ref(m: &Model, spec: &Value) -> Result<(u32, Option<String>), String> {
    let (name, port) = match spec {
        Value::String(s) => match block_at(m, s) {
            Ok(b) => return Ok((b.id, None)),
            Err(e) => match s.rsplit_once(':') {
                Some((n, p)) => (n.to_string(), Some(p.trim().to_string())),
                None => return Err(e),
            },
        },
        Value::Array(a) if a.len() == 2 => (a[0].as_str().ok_or("A port is [\"Block\", port]")?.to_string(), Some(num_or_text(&a[1])?)),
        _ => return Err("A port is \"Block\", \"Block:2\", \"Block:label\" or [\"Block\", 2]".into()),
    };
    Ok((block_at(m, &name)?.id, port))
}

/// A port's index from its number (1-based) or label.
fn port_index(b: &Block, port: &str, labels: &[String], count: usize, what: &str) -> Result<usize, String> {
    if let Ok(k) = port.parse::<usize>() {
        if k >= 1 && k <= count {
            return Ok(k - 1);
        }
        return Err(format!("{} has {count} {what}{}; there is no {what} {k}.", b.name, if count == 1 { "" } else { "s" }));
    }
    labels.iter().position(|l| l == port).ok_or_else(|| {
        let names = if labels.is_empty() { format!("{count} numbered from 1") } else { labels.join(", ") };
        format!("{} has no {what} '{port}'. Its {what}s: {names}.", b.name)
    })
}

impl Session {
    /// Add a block: {"kind", "name"?, "inside"?, "x"?, "y"?, "params"?}. One edit (one undo).
    fn add(&mut self, q: &Value) -> Result<Value, String> {
        let kind = q.get("kind").and_then(Value::as_str).ok_or("'add' needs \"kind\" (see 'kinds')")?;
        let def = crate::blocks::def(kind).filter(|d| d.planned.is_empty()).ok_or_else(|| format!("'{kind}' is not a block type. 'kinds' lists them (e.g. Gain, Integrator, TransferFcn, PID, Scope)."))?;
        let m = &self.doc.m;
        let (parent, prefix) = diagram_at(m, q.get("inside").and_then(Value::as_str))?;
        let (x0, y0) = free_slot(m, parent, def.w, def.h);
        let (x, y) = (q.get("x").and_then(Value::as_f64).unwrap_or(x0), q.get("y").and_then(Value::as_f64).unwrap_or(y0));
        let id = m.next.max(1);
        let mut ops = vec![Op::Add { parent, kind: kind.into(), x, y }];
        if let Some(n) = q.get("name").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty()) {
            if m.diagram(parent).is_some_and(|d| d.blocks.iter().any(|b| b.name == n)) {
                return Err(format!("There is already a block called '{n}' there."));
            }
            ops.push(Op::Rename { id, name: n.into() });
        }
        if let Some(Value::Object(ps)) = q.get("params") {
            for (k, v) in ps {
                if !def.params.iter().any(|p| p.key == k) {
                    return Err(format!("{} has no parameter '{k}'. Its parameters: {}.", def.name, def.params.iter().map(|p| p.key).collect::<Vec<_>>().join(", ")));
                }
                ops.push(Op::SetParam { id, key: k.clone(), value: num_or_text(v)? });
            }
        }
        self.doc.apply(Op::Batch(ops))?;
        let b = self.doc.m.block(id).ok_or("The block was not added.")?;
        Ok(json!({ "name": format!("{prefix}{}", b.name), "kind": kind }))
    }

    /// Connect two ports: a signal wire (from an output to an input), or with "phys" a physical
    /// connection. Unnamed ports: the first output, and the first free input.
    fn connect(&mut self, q: &Value, phys: bool) -> Result<Value, String> {
        let m = &self.doc.m;
        let (a, pa) = port_ref(m, q.get("from").ok_or("'connect' needs \"from\"")?)?;
        let (b, pb) = port_ref(m, q.get("to").ok_or("'connect' needs \"to\"")?)?;
        if m.parent_of(a) != m.parent_of(b) {
            return Err("Both blocks must be in the same diagram (a wire cannot cross a subsystem's edge; connect to its In and Out ports).".into());
        }
        let (ba, bb) = (m.block(a).unwrap(), m.block(b).unwrap());
        let (fa, fb) = if phys {
            let names = |x: &Block| crate::physical::ports_of(&x.kind).map(|p| p.iter().map(|s| s.0.to_string()).collect::<Vec<_>>()).ok_or_else(|| format!("{} has no physical ports.", x.name));
            let (na, nb) = (names(ba)?, names(bb)?);
            let ia = pa.as_deref().map_or(Ok(0), |p| port_index(ba, p, &na, na.len(), "physical port"))?;
            let ib = pb.as_deref().map_or(Ok(0), |p| port_index(bb, p, &nb, nb.len(), "physical port"))?;
            (ia, ib)
        } else {
            let (la, lb) = (crate::blocks::port_names(ba).1, crate::blocks::port_names(bb).0);
            let (no, ni) = (crate::blocks::ports(ba).1, crate::blocks::ports(bb).0);
            if no == 0 {
                return Err(format!("{} has no outputs.", ba.name));
            }
            if ni == 0 {
                return Err(format!("{} has no inputs.", bb.name));
            }
            let ia = pa.as_deref().map_or(Ok(0), |p| port_index(ba, p, &la, no, "output"))?;
            let ib = match pb.as_deref() {
                Some(p) => port_index(bb, p, &lb, ni, "input")?,
                None => {
                    let d = m.diagram(m.parent_of(b).unwrap_or(0)).ok_or("no diagram")?;
                    (0..ni).find(|k| !d.wires.iter().any(|w| !w.phys && w.to == (b, *k))).ok_or_else(|| format!("Every input of {} is taken; name one (\"{}:2\") to replace its wire.", bb.name, bb.name))?
                }
            };
            (ia, ib)
        };
        self.doc.apply(Op::Connect { from: (a, fa), to: (b, fb), pts: vec![], phys })?;
        Ok(json!(true))
    }
}

/// Variable overrides from {"name": value}: numbers only (as sweeps take them).
fn overrides(v: Option<&Value>) -> Result<BTreeMap<String, f64>, String> {
    let mut o = BTreeMap::new();
    if let Some(Value::Object(m)) = v {
        for (k, x) in m {
            let f = x.as_f64().or_else(|| x.as_str().and_then(|s| s.trim().parse().ok())).ok_or_else(|| format!("{k}: a variable override must be a number"))?;
            o.insert(k.clone(), f);
        }
    }
    Ok(o)
}

impl Session {
    pub fn new() -> Session {
        Session { doc: Doc::new(Model::new()), path: None }
    }

    /// A session on a model already in memory; `path` is where it came from (for relative files).
    pub fn with(m: Model, path: Option<PathBuf>) -> Session {
        Session { doc: Doc::new(m), path }
    }

    pub fn open(&mut self, path: &Path) -> Result<(), String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("Could not open {}: {e}", path.display()))?;
        self.doc = Doc::new(model::from_json(&text)?);
        self.path = Some(path.to_path_buf());
        Ok(())
    }

    /// The model file's folder (relative file names in blocks are read from there).
    pub fn path(&self) -> Option<PathBuf> {
        self.path.clone()
    }

    pub fn base(&self) -> Option<PathBuf> {
        self.path.as_ref().and_then(|p| p.parent().map(Path::to_path_buf))
    }

    pub fn set_var(&mut self, name: &str, value: &str) -> Result<(), String> {
        let mut vars: Vec<Var> = self.doc.m.vars.clone();
        match vars.iter_mut().find(|v| v.name == name) {
            Some(v) => v.expr = value.to_string(),
            None => vars.push(Var { name: name.into(), expr: value.into(), ..Default::default() }),
        }
        self.doc.apply(Op::SetVars { vars })?;
        Ok(())
    }

    /// Read a parameter file's plain assignments into the model's variables, as one edit (0.6.9).
    /// The file is read, never run; the answer lists each variable read (line, value, the formula
    /// the file wrote, the value before, added/changed/same) and each line skipped. With `apply`
    /// false it is a preview and the model is not touched (0.6.10).
    pub fn import_params(&mut self, text: &str, apply: bool) -> Result<Value, String> {
        let mut known = std::collections::BTreeMap::new();
        for v in &self.doc.m.vars {
            if let Ok(x) = crate::expr::eval(&v.expr, &|n| known.get(n).cloned()) {
                known.insert(v.name.clone(), x);
            }
        }
        let r = crate::mfile::read(text, &known);
        let new: Vec<Var> = r.items.iter().map(|i| i.var.clone()).collect();
        let (vars, what) = crate::mfile::merge(&self.doc.m.vars, &new);
        let count = |c: crate::mfile::Change| what.iter().filter(|w| w.1 == c).count();
        let (added, changed) = (count(crate::mfile::Change::Added), count(crate::mfile::Change::Changed));
        if apply && added + changed > 0 {
            self.doc.apply(Op::SetVars { vars })?;
        }
        Ok(json!({
            "applied": apply && added + changed > 0,
            "added": added, "changed": changed, "read": new.iter().map(|v| &v.name).collect::<Vec<_>>(),
            "vars": r.items.iter().zip(&what).map(|(i, (old, c))| json!({
                "line": i.line, "name": i.var.name, "value": i.var.expr, "formula": i.formula, "unit": i.var.unit, "note": i.var.note,
                "old": old.as_ref().map(|o| json!({ "value": o.expr, "unit": o.unit, "note": o.note })), "change": c,
            })).collect::<Vec<_>>(),
            "skipped": r.skipped.iter().map(|(l, t, w)| json!({ "line": l, "text": t, "why": w })).collect::<Vec<_>>(),
        }))
    }

    pub fn set_param(&mut self, block: &str, key: &str, value: &str) -> Result<(), String> {
        let id = block_at(&self.doc.m, block)?.id;
        self.doc.apply(Op::SetParam { id, key: key.into(), value: value.into() })?;
        Ok(())
    }

    /// Change run settings from {"stop": 5, "solver": "rk4", …}.
    pub fn set_sim(&mut self, v: &Value) -> Result<(), String> {
        let mut s = self.doc.m.sim.clone();
        let Value::Object(m) = v else { return Err("Run settings must be an object".into()) };
        for (k, x) in m {
            let f = || x.as_f64().ok_or_else(|| format!("{k} must be a number"));
            match k.as_str() {
                "start" => s.start = f()?,
                "stop" => s.stop = f()?,
                "step" => s.step = f()?,
                "max_step" => s.max_step = f()?,
                "event_res" => s.event_res = f()?,
                "rtol" => s.rtol = f()?,
                "atol" => s.atol = f()?,
                "solver" => s.solver = x.as_str().ok_or("solver must be text")?.to_string(),
                "log_all" => s.log_all = x.as_bool().ok_or("log_all must be true or false")?,
                _ => return Err(format!("Unknown run setting '{k}'. Settings: start, stop, step, max_step, event_res, rtol, atol, solver, log_all")),
            }
        }
        if !crate::model::SOLVERS.iter().any(|x| x.0 == s.solver) {
            let all: Vec<&str> = crate::model::SOLVERS.iter().map(|x| x.0).collect();
            return Err(format!("Unknown solver '{}'. Solvers: {}", s.solver, all.join(", ")));
        }
        self.doc.apply(Op::SetSim { sim: s })?;
        Ok(())
    }

    pub fn run(&self, over: &BTreeMap<String, f64>) -> Result<Results, String> {
        compile::simulate(&self.doc.m, self.base().as_deref(), over).map_err(issues_text)
    }

    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        std::fs::write(path, model::to_json(&self.doc.m)).map_err(|e| format!("Could not save {}: {e}", path.display()))?;
        self.path = Some(path.to_path_buf());
        Ok(())
    }

    /// One JSON request: {"cmd": "...", …}. The answer is the result (the caller wraps errors).
    pub fn handle(&mut self, q: &Value) -> Result<Value, String> {
        let cmd = q.get("cmd").and_then(Value::as_str).ok_or("A request needs a \"cmd\"")?;
        let s = |k: &str| q.get(k).and_then(Value::as_str).ok_or_else(|| format!("'{cmd}' needs \"{k}\""));
        match cmd {
            "version" => Ok(json!({ "version": env!("CARGO_PKG_VERSION"), "format": model::FORMAT })),
            "open" => {
                self.open(Path::new(s("path")?))?;
                Ok(json!({ "name": self.doc.m.name }))
            }
            "propose" => {
                // A proposal back to Datum Schema from a drafted loop (0.9.16).
                let p = crate::proposal::of(&self.doc.m, &crate::proposal::utc_now())?;
                Ok(serde_json::to_value(p).map_err(|e| e.to_string())?)
            }
            "new" if q.get("plant").is_some() => {
                // A draft of one loop of a plant snapshot (0.9.14).
                let text = q["plant"].as_str().ok_or("plant: the snapshot's text")?;
                let key = q.get("loop").and_then(Value::as_str).ok_or("loop: which loop of the snapshot")?;
                let p = crate::plant::read(text).map_err(|e| e.join(" "))?;
                let (m, notes) = crate::plant::draft(&p, key)?;
                self.doc = Doc::new(m);
                self.path = None;
                Ok(json!({ "name": self.doc.m.name, "notes": notes }))
            }
            "new" => {
                let m = match q.get("example").and_then(Value::as_str) {
                    Some(id) => examples::get(id).ok_or_else(|| format!("No example '{id}'. Examples: {}", examples::list().iter().map(|e| e.id).collect::<Vec<_>>().join(", ")))?,
                    None => Model::new(),
                };
                self.doc = Doc::new(m);
                self.path = None;
                Ok(json!({ "name": self.doc.m.name }))
            }
            "examples" => Ok(serde_json::to_value(examples::list()).unwrap_or_default()),
            "info" => {
                let m = &self.doc.m;
                let signals = match compile::compile(m, self.base().as_deref(), &BTreeMap::new()) {
                    Ok(sim) => sim.chans.iter().filter(|c| !c.probe).map(|c| c.name.clone()).collect::<Vec<_>>(),
                    Err(_) => vec![],
                };
                Ok(json!({ "name": m.name, "notes": m.notes, "vars": m.vars, "sim": m.sim, "blocks": blocks_list(m), "signals": signals, "path": self.path }))
            }
            "set_var" => {
                self.set_var(s("name")?, &num_or_text(q.get("value").ok_or("'set_var' needs \"value\"")?)?)?;
                Ok(json!(true))
            }
            "import_params" => {
                let text = match (q.get("text").and_then(Value::as_str), q.get("path").and_then(Value::as_str)) {
                    (Some(t), _) => t.to_string(),
                    (None, Some(p)) => {
                        let b = std::fs::read(p).map_err(|e| format!("Could not read {p}: {e}"))?;
                        String::from_utf8_lossy(&b).into_owned()
                    }
                    _ => return Err("'import_params' needs \"path\" (a parameter file) or \"text\"".into()),
                };
                self.import_params(&text, !q.get("preview").and_then(Value::as_bool).unwrap_or(false))
            }
            "set_param" => {
                self.set_param(s("block")?, s("key")?, &num_or_text(q.get("value").ok_or("'set_param' needs \"value\"")?)?)?;
                Ok(json!(true))
            }
            "set_sim" => {
                self.set_sim(q.get("sim").ok_or("'set_sim' needs \"sim\"")?)?;
                Ok(json!(true))
            }
            "check" => {
                let issues = match compile::compile(&self.doc.m, self.base().as_deref(), &BTreeMap::new()) {
                    Ok(sim) => sim.warnings,
                    Err(e) => e,
                };
                let ok = issues.iter().all(|i| i.warn);
                Ok(json!({ "ok": ok, "issues": issues }))
            }
            "run" => {
                let r = self.run(&overrides(q.get("set"))?)?;
                let names: Vec<String> = q.get("signals").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
                let mut v = results_json(&r, &names, q.get("points").and_then(Value::as_u64).unwrap_or(0) as usize)?;
                v["report"] = serde_json::to_value(compile::RunReport::of(&r)).unwrap_or_default();
                v["manifest"] = serde_json::to_value(crate::manifest::of(&self.doc.m, self.path.as_deref(), &r)).unwrap_or_default();
                Ok(v)
            }
            "sweep" => {
                let var = s("var")?;
                let values: Vec<f64> = q.get("values").and_then(Value::as_array).ok_or("'sweep' needs \"values\"")?.iter().filter_map(Value::as_f64).collect();
                if values.is_empty() {
                    return Err("'sweep' needs at least one value".into());
                }
                let runs = sweep::sweep(&self.doc.m, self.base().as_deref(), var, &values).map_err(issues_text)?;
                let names: Vec<String> = q.get("signals").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
                let points = q.get("points").and_then(Value::as_u64).unwrap_or(0) as usize;
                let out: Result<Vec<Value>, String> = values.iter().zip(runs.iter()).map(|(v, r)| Ok(json!({ "value": v, "results": results_json(r, &names, points)? }))).collect();
                Ok(json!({ "var": var, "runs": out? }))
            }
            // A study file's cases (0.8.1); the study names its own model. A bundle (.dbundle,
            // 0.8.4) is unpacked with its hashes checked, run, and its verdict compared.
            "study" => {
                let path = Path::new(s("path")?);
                let opened = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("dbundle")) { Some(crate::bundle::open(path)?) } else { None };
                let (mut st, dir) = match &opened {
                    Some(o) => (o.study.clone(), o.dir.clone()),
                    None => (crate::study::Study::load(path)?, path.parent().map(Path::to_path_buf).unwrap_or_default()),
                };
                let save = q.get("save_baseline").and_then(Value::as_bool).unwrap_or(false);
                let out = q.get("bundle").and_then(Value::as_str);
                if opened.is_some() && (save || out.is_some()) {
                    return Err("A bundle reruns as it was made; open its study from a folder to change its baseline or make a new bundle.".into());
                }
                let keep = st.clone();
                if save {
                    st.baseline.clear();
                }
                let runs = crate::study::run(&st, &dir, q.get("case").and_then(Value::as_str))?;
                let saved = if save { Some(crate::study::save_baseline(&keep, &dir, &runs)?) } else { None };
                if let Some(o) = out {
                    crate::bundle::write(&keep, &dir, &runs, Path::new(o))?;
                }
                let report = q.get("report").and_then(Value::as_str);
                if let Some(rf) = report {
                    std::fs::write(rf, crate::report::html(&st, &runs, &dir, &crate::report::now())).map_err(|e| format!("Could not write {rf}: {e}"))?;
                }
                let mut names: Vec<String> = q.get("signals").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
                if names.is_empty() {
                    names = st.signals.clone();
                }
                let points = q.get("points").and_then(Value::as_u64).unwrap_or(0) as usize;
                let v = crate::study::Verdict::of(&runs);
                let rerun = opened.as_ref().map(|o| {
                    let (same, words) = crate::bundle::compare_verdict(&o.manifest, &runs);
                    json!({ "recorded": crate::bundle::manifest_json(&o.manifest), "same": same, "words": words })
                });
                Ok(json!({ "study": st.study, "model": st.model, "inputs": st.inputs, "verdict": v, "pass": v.code() == 0, "baseline_saved": saved, "bundle": out, "report": report, "rerun": rerun, "cases": runs.iter().map(|c| crate::study::case_json(c, &names, points)).collect::<Vec<_>>() }))
            }
            "save" => {
                self.save(Path::new(s("path")?))?;
                Ok(json!(true))
            }
            // Building models (0.6.4).
            "add" => self.add(q),
            "connect" => self.connect(q, false),
            "link" => self.connect(q, true),
            "delete" => {
                let id = block_at(&self.doc.m, s("block")?)?.id;
                self.doc.apply(Op::Delete { ids: vec![id] })?;
                Ok(json!(true))
            }
            "rename" => {
                let id = block_at(&self.doc.m, s("block")?)?.id;
                self.doc.apply(Op::Rename { id, name: s("name")?.trim().to_string() })?;
                Ok(json!(true))
            }
            "kinds" => Ok(json!(crate::blocks::library().iter().filter(|d| d.planned.is_empty()).map(|d| json!({
                "kind": d.kind, "name": d.name, "category": d.cat, "what": d.what,
                "params": d.params.iter().map(|p| json!({ "key": p.key, "label": p.label, "default": p.def, "unit": p.unit })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>())),
            _ => Err(format!("Unknown request '{cmd}'. Requests: version, open, new, examples, info, set_var, set_param, set_sim, check, run, sweep, study, save, add, connect, link, delete, rename, kinds")),
        }
    }

    /// The `serve` loop: one JSON request per line in, one answer per line out, with the request's
    /// "id" echoed: {"id": …, "ok": true, "result": …} or {"id": …, "ok": false, "error": "…"}.
    pub fn answer(&mut self, line: &str) -> String {
        let (id, res) = match serde_json::from_str::<Value>(line) {
            Ok(q) => (q.get("id").cloned().unwrap_or(Value::Null), self.handle(&q)),
            Err(e) => (Value::Null, Err(format!("Not a JSON request: {e}"))),
        };
        match res {
            Ok(v) => json!({ "id": id, "ok": true, "result": v }).to_string(),
            Err(e) => json!({ "id": id, "ok": false, "error": e }).to_string(),
        }
    }
}

/// Whether a request changes the model (the app applies it to the open model under its lock;
/// the others may run on a copy, so a long run does not hold the window up).
pub fn changes(q: &Value) -> bool {
    matches!(q.get("cmd").and_then(Value::as_str), Some("set_var" | "set_param" | "set_sim" | "add" | "connect" | "link" | "delete" | "rename"))
        || (q.get("cmd").and_then(Value::as_str) == Some("import_params") && q.get("preview").and_then(Value::as_bool) != Some(true))
}

/// The Python console's requests on the app's open model (0.6.2): the same requests as `serve`,
/// so `model` in the console is the Python API's Model. Changes go through the model's edits, so
/// they show on the diagram and undo like any other. Requests that would replace or save the
/// model belong to the window's File page.
pub fn app_request(doc: &mut Doc, q: &Value) -> Result<Value, String> {
    let cmd = q.get("cmd").and_then(Value::as_str).unwrap_or("");
    if matches!(cmd, "open" | "new" | "save") {
        return Err(format!("In the app, `model` is the model in the window: open, start and save models from the File page ('{cmd}' is for scripts run outside the app)."));
    }
    let path = doc.path.as_ref().map(PathBuf::from);
    let mut s = Session { doc: std::mem::take(doc), path };
    let r = s.handle(q);
    *doc = s.doc;
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a model from (kind, name, params) and wires (from, to, physical?).
    fn built(blocks: &[(&str, &str, Value)], wires: &[(&str, &str, bool)]) -> Session {
        let mut s = Session::new();
        for (k, n, p) in blocks {
            s.handle(&json!({ "cmd": "add", "kind": k, "name": n, "params": p })).unwrap();
        }
        for (a, b, ph) in wires {
            s.handle(&json!({ "cmd": if *ph { "link" } else { "connect" }, "from": a, "to": b })).unwrap();
        }
        s
    }

    /// 0.8.8 (audit SIM-02): a model with no states whose logged signal is not a finite number
    /// ends with an error naming the signal and the time, never a good-looking run.
    #[test]
    fn non_finite_signals_end_the_run() {
        for (expr, v, what) in [("1/u", 0.0, "infinite"), ("sqrt(u)", -1.0, "not a number")] {
            let mut s = built(&[("Constant", "C", json!({ "value": v })), ("Fcn", "F", json!({ "expr": expr })), ("Scope", "S", json!({}))], &[("C", "F", false), ("F", "S", false)]);
            let e = s.handle(&json!({ "cmd": "run", "stop": 1 })).unwrap_err();
            assert!(e.contains("'F'") && e.contains(what) && e.contains("t = 0 s"), "{expr}: {e}");
        }
        // The same signal going bad only later: the time is named.
        let mut s = built(&[("Clock", "T", json!({})), ("Fcn", "F", json!({ "expr": "sqrt(0.5 - u)" })), ("Scope", "S", json!({}))], &[("T", "F", false), ("F", "S", false)]);
        let e = s.handle(&json!({ "cmd": "run", "stop": 1 })).unwrap_err();
        assert!(e.contains("'F'") && e.contains("not a number") && e.contains("t = 0.5"), "{e}");
        // A physical network with no states fed a bad value stops too (audit SIM-01's output path).
        let mut s = built(&[("Clock", "T", json!({})), ("Fcn", "F", json!({ "expr": "sqrt(0.5 - u)" })), ("VoltageSource", "V", json!({})), ("Resistor", "R", json!({})),
            ("Ground", "G", json!({})), ("CurrentSensor", "A", json!({})), ("Scope", "S", json!({}))],
            &[("T", "F", false), ("F", "V", false), ("V:p", "A:p", true), ("A:n", "R:p", true), ("R:n", "G", true), ("V:n", "G", true), ("A", "S", false)]);
        assert!(s.handle(&json!({ "cmd": "run", "stop": 1 })).is_err());
    }

    /// 0.9.3 (audit SIM-07): physical networks say what is wrong. Two inertias joined rigidly
    /// with different set starting speeds are refused, naming both; a start of 0 (the default)
    /// gives way to a set one (J1 at 10 rad/s with J2 at 0 starts at 10 and decays); a node
    /// nothing sets is named.
    #[test]
    fn networks_say_what_is_wrong() {
        let mech = |w2: Value| built(&[("RotInertia", "J1", json!({ "w0": 10 })), ("RotInertia", "J2", json!({ "w0": w2 })), ("RotFixed", "F", json!({})), ("RotDamper", "D", json!({})), ("RotSensor", "S", json!({})), ("Scope", "Sc", json!({}))],
            &[("J1", "J2", true), ("J1", "D:a", true), ("D:b", "F", true), ("S", "J2", true), ("S", "Sc", false)]);
        let e = mech(json!(5)).handle(&json!({ "cmd": "run" })).unwrap_err();
        assert!(e.contains("'J2' starts at 5 rad/s") && e.contains("'J1', which starts at 10 rad/s"), "{e}");
        let s = mech(json!(0));
        let r = s.run(&BTreeMap::new()).unwrap();
        assert!((r.y[0][0] - 10.0).abs() < 1e-9 && r.y[0].last().unwrap() < &10.0, "{:?}", (r.y[0][0], r.y[0].last()));
        let mut s = built(&[("VoltageSensor", "VS", json!({})), ("Ground", "G", json!({})), ("Scope", "Sc", json!({}))], &[("VS:n", "G", true), ("VS", "Sc", false)]);
        let e = s.handle(&json!({ "cmd": "run" })).unwrap_err();
        assert!(e.contains("nothing sets the voltage at VS.p"), "{e}");
    }

    /// 0.9.11: a physical network that loses its solution during a run (its source turns
    /// undefined at 0.5 s; nothing it measures is logged, so the signal check cannot catch it
    /// first) stops the run, naming the time and the equation furthest from met.
    #[test]
    fn a_network_failing_during_a_run_says_where() {
        let mut s = built(&[("Clock", "T", json!({})), ("Fcn", "F", json!({ "expr": "sqrt(0.5 - u)" })), ("VoltageSource", "V", json!({})), ("Resistor", "R", json!({})),
            ("Capacitor", "C", json!({ "C": 1e-3 })), ("Ground", "G", json!({})), ("Scope", "S", json!({}))],
            &[("T", "F", false), ("F", "V", false), ("V:p", "R:p", true), ("R:n", "C:p", true), ("C:n", "G", true), ("V:n", "G", true), ("T", "S", false)]);
        let e = s.handle(&json!({ "cmd": "run", "stop": 1 })).unwrap_err();
        assert!(e.contains("physical network at V") && e.contains("no solution at t = 0.5 s") && e.contains("the equation of 'C'") && e.contains("not a number"), "{e}");
    }

    /// 0.9.14: a draft from a plant snapshot through the request API, as Python and the
    /// command line use it; a refused snapshot says why.
    #[test]
    fn a_plant_loop_opens_as_a_draft() {
        let fx = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/exchange/fixtures");
        let text = std::fs::read_to_string(fx.join("unknowns.dplant")).unwrap();
        let mut s = Session::new();
        let v = s.handle(&json!({ "cmd": "new", "plant": text, "loop": "LIC-201" })).unwrap();
        assert_eq!(v["name"], "LIC-201 (draft)");
        let c = s.handle(&json!({ "cmd": "check" })).unwrap();
        assert_eq!(c["ok"], false);
        assert!(c.to_string().contains("Variable Act has no value yet"), "{c}");
        assert!(s.handle(&json!({ "cmd": "propose" })).unwrap_err().contains("Act has no single value"));
        s.handle(&json!({ "cmd": "set_var", "name": "Act", "value": 1 })).unwrap();
        let pr = s.handle(&json!({ "cmd": "propose" })).unwrap();
        assert_eq!(pr["format"], "datum-proposal");
        assert_eq!(pr["items"][1]["kind"], "action");
        let bad = std::fs::read_to_string(fx.join("bad-hash.dplant")).unwrap();
        let e = s.handle(&json!({ "cmd": "new", "plant": bad, "loop": "FIC-101" })).unwrap_err();
        assert!(e.contains("hash does not match"), "{e}");
    }

    /// 0.9.2: the diagram's rates and sizes: a hold sampling every 1 ms reads "1 ms"; a three-input
    /// Mux's wire carries 3 values; a continuous block has no words.
    #[test]
    fn rates_and_sizes_for_the_diagram() {
        let s = built(&[("Sine", "S", json!({})), ("ZOH", "H", json!({ "ts": 0.001 })), ("Constant", "C", json!({})), ("Mux", "M", json!({ "n": 3 })), ("Scope", "Sc", json!({}))],
            &[("S", "H", false), ("H", "M", false), ("S", "M:2", false), ("C", "M:3", false), ("M", "Sc", false)]);
        let sim = crate::compile::compile(&s.doc.m, None, &BTreeMap::new()).unwrap();
        let v = crate::compile::rate_view(&s.doc.m, &sim);
        let of = |n: &str| { let id = s.doc.m.root.blocks.iter().find(|b| b.name == n).unwrap().id; v.iter().find(|r| r.id == id).unwrap().clone() };
        assert_eq!((of("H").rate, of("H").words.as_str()), ("discrete", "1 ms"));
        assert_eq!((of("S").words.as_str(), of("C").words.as_str()), ("", "const."));
        assert_eq!(of("M").outs, vec![3]);
        assert_eq!(of("S").outs, vec![1]);
    }

    /// 0.8.8 (audit SIM-03): past the log's limit the run still reaches its stop time and says so;
    /// checks on the cut-off log are not judged.
    #[test]
    fn a_full_log_is_not_judged() {
        let m = crate::examples::get("msd").unwrap();
        let mut sim = crate::compile::compile(&m, None, &BTreeMap::new()).unwrap();
        sim.max_points = 10;
        let stop = sim.settings.stop;
        let (r, _) = crate::compile::run_x(sim, None, None).unwrap();
        assert!(r.truncated && r.t.len() == 10 && (r.t_end - stop).abs() < 1e-9 && *r.t.last().unwrap() < stop, "{} points to {}", r.t.len(), r.t_end);
        let c: crate::checks::Check = serde_json::from_value(json!({ "signal": r.chans[0].name, "kind": "peak", "max": 100 })).unwrap();
        let k = &crate::checks::run_checks(&[c], &r)[0];
        assert!(!k.pass && k.error.as_deref().unwrap().contains("not judged"), "{}", k.text);
    }

    /// Building a model from requests (0.6.4): a first-order loop from nothing runs to its exact
    /// answer 1 − e^(−t); each add is one undo; ports by number or label; physical links; and the
    /// mistakes a script makes get plain errors naming what is there.
    /// A parameter file into the variables (0.6.9): one undoable edit; an existing name changes,
    /// new names are added and the run uses them; what cannot be read is listed.
    #[test]
    fn import_a_parameter_file() {
        let mut s = Session::new();
        s.handle(&json!({ "cmd": "new", "example": "msd" })).unwrap();
        let k0 = s.doc.m.vars.len();
        let r = s.handle(&json!({ "cmd": "import_params", "text": "k = 40;  % [N/m] stiffer spring\nwn = sqrt(k/m);\nfor i = 1:3\nend\n" })).unwrap();
        assert_eq!((r["added"].as_u64(), r["changed"].as_u64()), (Some(1), Some(1)), "{r}");
        assert_eq!(r["skipped"].as_array().unwrap().len(), 2, "{r}");
        assert_eq!(s.doc.m.vars.len(), k0 + 1);
        let k = s.doc.m.vars.iter().find(|v| v.name == "k").unwrap();
        assert_eq!((k.expr.as_str(), k.unit.as_str(), k.note.as_str()), ("40", "N/m", "stiffer spring"));
        // The run uses k = 40: x settles at F/k = 10/40.
        let r = s.run(&BTreeMap::new()).unwrap();
        let x = *r.y[0].last().unwrap();
        assert!((x - 0.25).abs() < 0.01, "{x}");
        // One edit: undo puts the model's own variables back.
        s.doc.undo();
        assert_eq!(s.doc.m.vars.len(), k0);
        assert!(changes(&json!({ "cmd": "import_params" })));
        assert!(!changes(&json!({ "cmd": "import_params", "preview": true })));
        // A preview reads and reports but leaves the model as it is.
        let p = s.handle(&json!({ "cmd": "import_params", "preview": true, "text": "k = 50; % [N/m]\nz = 2*k;" })).unwrap();
        assert_eq!((p["applied"].as_bool(), p["added"].as_u64(), p["changed"].as_u64()), (Some(false), Some(1), Some(1)), "{p}");
        assert_eq!(p["vars"][0]["old"]["value"], "10");
        assert_eq!((p["vars"][1]["value"].as_str(), p["vars"][1]["formula"].as_str()), (Some("100"), Some("2*k")));
        assert_eq!(s.doc.m.vars.len(), k0);
    }

    #[test]
    fn build_a_model_from_requests() {
        let mut s = Session::new();
        let add = |s: &mut Session, q: Value| ask(s, json!({ "cmd": "add" }).as_object().unwrap().clone().into_iter().chain(q.as_object().unwrap().clone()).collect::<serde_json::Map<_, _>>().into());
        let st = add(&mut s, json!({ "kind": "Step", "params": { "time": 0, "final": 1 } }))["name"].as_str().unwrap().to_string();
        let sum = add(&mut s, json!({ "kind": "Sum", "name": "Error", "params": { "signs": "+-" } }))["name"].as_str().unwrap().to_string();
        let int = add(&mut s, json!({ "kind": "Integrator", "name": "x" }))["name"].as_str().unwrap().to_string();
        let sc = add(&mut s, json!({ "kind": "Scope" }))["name"].as_str().unwrap().to_string();
        assert_eq!((st.as_str(), sum.as_str(), int.as_str()), ("Step", "Error", "x"));
        ask(&mut s, json!({ "cmd": "connect", "from": st, "to": sum }));
        ask(&mut s, json!({ "cmd": "connect", "from": sum, "to": int }));
        ask(&mut s, json!({ "cmd": "connect", "from": int, "to": sc }));
        ask(&mut s, json!({ "cmd": "connect", "from": int, "to": "Error:2" }));
        ask(&mut s, json!({ "cmd": "set_sim", "sim": { "stop": 3, "rtol": 1e-10, "atol": 1e-12 } }));
        let r = ask(&mut s, json!({ "cmd": "run" }));
        let (t, y) = (r["t"].as_array().unwrap(), r["signals"][0]["y"].as_array().unwrap());
        let e = t.iter().zip(y).map(|(t, y)| (y.as_f64().unwrap() - (1.0 - (-t.as_f64().unwrap()).exp())).abs()).fold(0.0, f64::max);
        assert!(e < 1e-6, "1 − e^(−t): {e}");
        // Blocks do not overlap where they were placed.
        let bs = &s.doc.m.root.blocks;
        for (i, a) in bs.iter().enumerate() {
            for b in &bs[i + 1..] {
                assert!(a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y, "{} overlaps {}", a.name, b.name);
            }
        }
        // A vector parameter from a list; one undo takes back one add with its parameters.
        let tf = add(&mut s, json!({ "kind": "TransferFcn", "params": { "num": [1], "den": [1, 2, 1] } }))["name"].as_str().unwrap().to_string();
        assert_eq!(block_at(&s.doc.m, &tf).unwrap().params.get("den").map(String::as_str), Some("[1 2 1]"));
        s.doc.undo();
        assert!(block_at(&s.doc.m, &tf).is_err());
        // Ports by label, and physical links.
        add(&mut s, json!({ "kind": "RotInertia", "name": "J" }));
        add(&mut s, json!({ "kind": "RotSpring", "name": "K" }));
        ask(&mut s, json!({ "cmd": "link", "from": "J", "to": "K:a" }));
        assert!(s.doc.m.root.wires.iter().any(|w| w.phys));
        // Mistakes.
        for (q, says) in [
            (json!({ "cmd": "add", "kind": "Gian" }), "not a block type"),
            (json!({ "cmd": "add", "kind": "Gain", "params": { "gain": 2 } }), "Its parameters: k"),
            (json!({ "cmd": "add", "kind": "Gain", "name": "x" }), "already a block"),
            (json!({ "cmd": "connect", "from": "x", "to": "Error" }), "Every input"),
            (json!({ "cmd": "connect", "from": "x:ω", "to": "Scope" }), "no output"),
            (json!({ "cmd": "connect", "from": "Scope", "to": "x" }), "no outputs"),
            (json!({ "cmd": "link", "from": "x", "to": "J" }), "no physical ports"),
            (json!({ "cmd": "add", "kind": "Gain", "inside": "x" }), "not a subsystem"),
        ] {
            let a: Value = serde_json::from_str(&s.answer(&q.to_string())).unwrap();
            assert!(!a["ok"].as_bool().unwrap() && a["error"].as_str().unwrap().contains(says), "{q} → {a}");
        }
        // Inside a subsystem.
        add(&mut s, json!({ "kind": "Subsystem", "name": "Plant" }));
        let g = add(&mut s, json!({ "kind": "Gain", "inside": "Plant", "params": { "k": 3 } }))["name"].as_str().unwrap().to_string();
        assert_eq!(g, "Plant/Gain");
        assert!(ask(&mut s, json!({ "cmd": "kinds" })).as_array().unwrap().iter().any(|k| k["kind"] == "PID"));
    }

    /// Scripts (0.6.3) are kept with the model: an undoable edit, saved in the file and read back;
    /// at most one setup script, unique names.
    #[test]
    fn scripts_are_kept_with_the_model() {
        use crate::model::Script;
        let mut doc = Doc::new(examples::get("msd").unwrap());
        let s = |n: &str, setup: bool| Script { name: n.into(), code: "Kp = 2\n".into(), setup };
        doc.apply(Op::SetScripts { scripts: vec![s("setup", true), s("study", false)] }).unwrap();
        assert!(doc.apply(Op::SetScripts { scripts: vec![s("a", true), s("b", true)] }).unwrap_err().contains("Only one"));
        assert!(doc.apply(Op::SetScripts { scripts: vec![s("a", false), s("A", false)] }).unwrap_err().contains("already"));
        assert!(doc.apply(Op::SetScripts { scripts: vec![s(" ", false)] }).is_err());
        let back = model::from_json(&model::to_json(&doc.m)).unwrap();
        assert_eq!(back.scripts, doc.m.scripts);
        assert!(!model::to_json(&examples::get("msd").unwrap()).contains("scripts"), "no scripts, no key in the file");
        doc.undo();
        assert!(doc.m.scripts.is_empty());
    }

    /// Setup parity (0.6.11): the setup script runs on every path through the engine (a run, a
    /// run with overrides, a sweep, the check, a linearisation), and the run records what it used.
    /// The order is the model's values, then the setup script, then the run's own overrides.
    #[test]
    fn setup_runs_on_every_path() {
        use crate::model::Script;
        let Some(py) = crate::setup::test_python() else {
            eprintln!("setup_runs_on_every_path: skipped, no Python");
            return;
        };
        crate::setup::set_python(py, crate::setup::test_runner());
        let mut s = Session::new();
        s.handle(&json!({ "cmd": "new", "example": "msd" })).unwrap();
        s.doc.apply(Op::SetScripts { scripts: vec![Script { name: "stiffer".into(), code: "k = 4 * k   # 10 -> 40\nprint('k is', k)\n".into(), setup: true }] }).unwrap();
        // 0.8.9 (audit SIM-04): the model names its Python, and a check of a model not trusted yet
        // runs none of it: a script that would leave a file behind leaves nothing.
        let mut sm = s.doc.m.clone();
        let flag = std::env::temp_dir().join(format!("datum-trust-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&flag);
        sm.scripts[0].code = format!("open({:?}, 'w').write('ran')\nk = 4 * k\n", flag.display().to_string());
        assert_eq!(crate::compile::code_in(&sm), ["setup script 'stiffer'"]);
        let sim = crate::compile::compile_with(&sm, None, &BTreeMap::new(), false).unwrap();
        assert!(sim.inputs.setup.is_none() && !flag.exists(), "the setup script ran");
        assert!(sim.inputs.vars.iter().any(|v| v.name == "k" && v.value == "10"));
        let sim = crate::compile::compile_with(&sm, None, &BTreeMap::new(), true).unwrap();
        assert!(sim.inputs.setup.is_some() && flag.exists(), "a trusted model's setup script runs");
        let _ = std::fs::remove_file(&flag);
        // A run: x settles at F/k = 10/40.
        let r = s.run(&BTreeMap::new()).unwrap();
        assert!((r.y[0].last().unwrap() - 0.25).abs() < 0.01, "{:?}", r.y[0].last());
        let var = |r: &Results, n: &str| r.inputs.vars.iter().find(|v| v.name == n).cloned().unwrap();
        assert_eq!((var(&r, "k").value.as_str(), var(&r, "k").from), ("40", "setup"));
        assert_eq!(var(&r, "zeta").from, "model");
        let c: f64 = var(&r, "c").value.parse().unwrap();
        assert!((c - 2.0 * 0.2 * 40f64.sqrt()).abs() < 1e-12, "c follows the setup value of k: {c}");
        let su = r.inputs.setup.as_ref().unwrap();
        assert_eq!((su.name.as_str(), su.set.get("k"), su.output.as_str()), ("stiffer", Some(&40.0), "k is 40.0\n"));
        assert_eq!(r.inputs.version, env!("CARGO_PKG_VERSION"));
        // The run's own override wins over the setup script (seeded with it: k = 20 stays 20).
        let r = s.run(&[("k".to_string(), 20.0)].into()).unwrap();
        assert!((r.y[0].last().unwrap() - 0.5).abs() < 0.01);
        assert_eq!((var(&r, "k").value.as_str(), var(&r, "k").from), ("20", "run"));
        // A sweep runs the setup script for each case.
        let w = s.handle(&json!({ "cmd": "sweep", "var": "zeta", "values": [0.3, 0.6] })).unwrap();
        for run in w["runs"].as_array().unwrap() {
            let y = run["results"]["signals"][0]["y"].as_array().unwrap();
            assert!((y.last().unwrap().as_f64().unwrap() - 0.25).abs() < 0.01, "{run}");
        }
        // The check runs it too, and has nothing to warn about.
        let c = s.handle(&json!({ "cmd": "check" })).unwrap();
        assert_eq!((c["ok"].as_bool(), c["issues"].as_array().unwrap().len()), (Some(true), 0), "{c}");
        // The run's JSON carries the inputs.
        let j = s.handle(&json!({ "cmd": "run" })).unwrap();
        assert_eq!(j["inputs"]["setup"]["set"]["k"], 40.0, "{}", j["inputs"]);
        // An error in the script stops the run with its own traceback.
        s.doc.apply(Op::SetScripts { scripts: vec![Script { name: "bad".into(), code: "k = 1 / 0\n".into(), setup: true }] }).unwrap();
        let e = s.run(&BTreeMap::new()).unwrap_err();
        assert!(e.contains("The setup script 'bad' stopped the run") && e.contains("ZeroDivisionError") && e.contains("line 1"), "{e}");
    }

    /// The console's model is the window's: a variable set from it is an undoable edit of the
    /// open model; a run sees it; replacing or saving the model is refused with a reason.
    #[test]
    fn app_requests_work_on_the_open_model() {
        let mut doc = Doc::new(examples::get("msd").unwrap());
        assert!(changes(&json!({ "cmd": "set_var" })) && !changes(&json!({ "cmd": "run" })));
        app_request(&mut doc, &json!({ "cmd": "set_var", "name": "zeta", "value": 1 })).unwrap();
        assert_eq!(doc.m.vars.iter().find(|v| v.name == "zeta").unwrap().expr, "1");
        assert!(doc.can_undo());
        let r = app_request(&mut doc, &json!({ "cmd": "run", "points": 50 })).unwrap();
        assert!(r["t"].as_array().unwrap().len() <= 50 && !r["signals"].as_array().unwrap().is_empty());
        doc.undo();
        assert_ne!(doc.m.vars.iter().find(|v| v.name == "zeta").unwrap().expr, "1");
        for cmd in ["open", "new", "save"] {
            let e = app_request(&mut doc, &json!({ "cmd": cmd, "path": "x.dsim" })).unwrap_err();
            assert!(e.contains("File page"), "{e}");
        }
        assert!(doc.m.root.blocks.len() > 2, "the open model is still there");
    }

    fn ask(s: &mut Session, q: Value) -> Value {
        let a: Value = serde_json::from_str(&s.answer(&q.to_string())).unwrap();
        assert!(a["ok"].as_bool().unwrap(), "{q} → {a}");
        a["result"].clone()
    }

    /// The mass–spring–damper through the session: settings, a variable, a run, a sweep.
    #[test]
    fn session_runs_a_model() {
        let mut s = Session::new();
        ask(&mut s, json!({ "cmd": "new", "example": "msd" }));
        let info = ask(&mut s, json!({ "cmd": "info" }));
        assert!(info["vars"].as_array().unwrap().iter().any(|v| v["name"] == "zeta"));
        let sig = info["signals"][0].as_str().unwrap().to_string();
        ask(&mut s, json!({ "cmd": "set_sim", "sim": { "stop": 20, "rtol": 1e-9, "atol": 1e-11 } }));
        ask(&mut s, json!({ "cmd": "set_var", "name": "zeta", "value": 1 }));
        let r = ask(&mut s, json!({ "cmd": "run", "signals": [sig] }));
        let y = r["signals"][0]["y"].as_array().unwrap();
        let peak = y.iter().filter_map(Value::as_f64).fold(0.0, f64::max);
        assert!(peak <= 1.0 + 1e-6 && (y.last().unwrap().as_f64().unwrap() - 1.0).abs() < 1e-3, "critically damped to 1 (peak {peak})");
        let sw = ask(&mut s, json!({ "cmd": "sweep", "var": "zeta", "values": [0.1, 1.0], "points": 200 }));
        assert_eq!(sw["runs"].as_array().unwrap().len(), 2);
        let n = sw["runs"][0]["results"]["t"].as_array().unwrap().len();
        assert!(n <= 200, "reduced to at most 200 points ({n})");
    }

    /// Blocks by path, inside subsystems; clear errors for unknown names and requests.
    #[test]
    fn paths_and_errors() {
        let mut s = Session::new();
        ask(&mut s, json!({ "cmd": "new", "example": "dcmotor" }));
        let info = ask(&mut s, json!({ "cmd": "info" }));
        let inner = info["blocks"].as_array().unwrap().iter().find(|b| b["path"].as_str().unwrap().contains('/') && b["kind"] == "Gain").unwrap()["path"].as_str().unwrap().to_string();
        ask(&mut s, json!({ "cmd": "set_param", "block": inner, "key": "k", "value": "2" }));
        assert_eq!(block_at(&s.doc.m, &inner).unwrap().params.get("k").map(String::as_str), Some("2"));
        for bad in [json!({ "cmd": "set_param", "block": "Nope", "key": "k", "value": 1 }), json!({ "cmd": "fly" }), json!({ "cmd": "run", "signals": ["nothing"] }), json!({ "cmd": "set_sim", "sim": { "solver": "magic" } })] {
            let a: Value = serde_json::from_str(&s.answer(&bad.to_string())).unwrap();
            assert!(!a["ok"].as_bool().unwrap() && a["error"].as_str().unwrap().len() > 10, "{bad} → {a}");
        }
        let a: Value = serde_json::from_str(&s.answer("not json")).unwrap();
        assert!(!a["ok"].as_bool().unwrap());
    }
}
