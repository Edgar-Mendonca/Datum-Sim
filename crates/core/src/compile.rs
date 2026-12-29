//! Compile a model into a runnable system: flatten subsystems, evaluate parameters with the model
//! variables, infer signal widths, sort blocks by direct feedthrough (an algebraic loop is an
//! error), and lay out signals and states. Then run it with any solver and collect results.

use crate::blocks::{self, Pk};
use crate::expr::{self, Mat};
use crate::model::{Block, Diagram, Model};
use crate::rt::{self, Ctx, Pv, Rate, Rt};
use crate::solve::{self, Hooks, Method, Ode, Opts, Stats};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Mutex;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Issue {
    /// The block (0 = the model); the window selects it.
    pub id: u32,
    pub msg: String,
    pub warn: bool,
}

fn err(id: u32, msg: impl Into<String>) -> Issue {
    Issue { id, msg: msg.into(), warn: false }
}

/// A block after flattening.
struct Flat {
    id: u32,
    name: String,
    kind: String,
    block: Block,
    inputs: Vec<Option<(usize, usize)>>,
    nout: usize,
    out_names: Vec<String>,
    /// The diagram it sits in ("" for the top level, "Motor/" inside a subsystem named Motor).
    parent: String,
    /// The names its parameters can use: 0 = the model's variables, else a masked subsystem's.
    scope: usize,
}

pub struct Node {
    pub id: u32,
    pub name: String,
    pub kind: String,
    rt: Box<dyn Rt>,
    /// (signal offset, width) of each input; a missing wire reads the zero slot.
    ins: Vec<(usize, usize)>,
    pub out_off: usize,
    pub out_w: Vec<usize>,
    xo: usize,
    nx: usize,
    zo: usize,
    nz: usize,
}

impl Clone for Node {
    fn clone(&self) -> Node {
        Node {
            id: self.id,
            name: self.name.clone(),
            kind: self.kind.clone(),
            rt: self.rt.clone_box(),
            ins: self.ins.clone(),
            out_off: self.out_off,
            out_w: self.out_w.clone(),
            xo: self.xo,
            nx: self.nx,
            zo: self.zo,
            nz: self.nz,
        }
    }
}

/// One logged scalar: a sink's input element.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Chan {
    /// The sink block (top-level or inside a subsystem).
    pub sink: u32,
    pub port: usize,
    pub elem: usize,
    /// The signal's name: source block (and port) and element.
    pub name: String,
    /// Logged for the signal probe ("log all signals"): `sink` and `port` are then the block
    /// output the wire starts from, not a sink.
    pub probe: bool,
    #[serde(skip)]
    slot: usize,
}

/// The inputs a run used (0.6.11): every model variable's value and where it came from, what the
/// setup script did, the run settings and the engine's version. Kept with the results, so a run
/// can be explained and repeated.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Inputs {
    pub version: String,
    pub vars: Vec<InputVar>,
    pub setup: Option<crate::setup::Outcome>,
    pub settings: crate::model::SimSettings,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct InputVar {
    pub name: String,
    pub value: String,
    /// "model" (its own value or expression), "setup" (set by the setup script) or "run" (this
    /// run's own override: a sweep value, a live-tuning slider, `--set`).
    pub from: &'static str,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Results {
    /// What this run used (0.6.11).
    pub inputs: Inputs,
    pub t: Vec<f64>,
    pub chans: Vec<Chan>,
    /// One series per channel, sampled at `t`.
    pub y: Vec<Vec<f64>>,
    pub stats: RunStats,
    /// The log stopped at `max_points` points while the run went on (0.8.8: checks on such a
    /// run are not judged).
    pub truncated: bool,
    /// The time the run reached, logged or not (0.8.8).
    pub t_end: f64,
    /// The event timeline (0.9.1): the first `MAX_EVENTS` events, in order.
    pub events: Vec<Event>,
    /// Events after the first `MAX_EVENTS`, counted but not kept.
    pub events_dropped: u64,
    /// Each block's rate in words (0.9.1): (block, "every 1 ms" / "continuous" / …).
    pub rates: Vec<(String, String)>,
    /// Variables moved while the model ran, at the simulated time they took effect (0.9.9).
    pub live: Vec<crate::manifest::LiveChange>,
}

/// A rate in words, for the run report and the diagram (0.9.1).
pub fn rate_words(r: &Rate) -> String {
    match r {
        Rate::Continuous => "continuous".into(),
        Rate::Constant => "constant".into(),
        Rate::Inherit => "inherited".into(),
        Rate::Mixed => "several rates".into(),
        Rate::Discrete(ts) => format!("every {}", time_words(*ts)),
    }
}

/// A time in words with a fitting unit: 1 ms, 50 µs, 0.25 s.
pub fn time_words(t: f64) -> String {
    let (v, u) = if t >= 1.0 || t == 0.0 { (t, "s") } else if t >= 1e-3 { (t * 1e3, "ms") } else if t >= 1e-6 { (t * 1e6, "µs") } else { (t * 1e9, "ns") };
    format!("{} {u}", crate::checks::num(v))
}

/// One located event (0.9.1): when, which block, and what happened.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Event {
    pub t: f64,
    /// The block's id and name (its path inside subsystems) and kind.
    pub id: u32,
    pub block: String,
    pub kind: String,
    /// "rising" or "falling": the direction its switching function crossed zero.
    pub dir: &'static str,
}

/// How many events a run keeps for its timeline.
pub const MAX_EVENTS: usize = 10_000;

/// The run report (0.9.1): what the solver did and why, for the window, the command line and
/// Python. Built from a run's results; one owner for the words.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct RunReport {
    pub solver: String,
    pub what: String,
    pub start: f64,
    pub stop: f64,
    pub t_end: f64,
    pub rtol: f64,
    pub atol: f64,
    pub step: f64,
    pub max_step: f64,
    pub event_res: f64,
    pub stats: RunStats,
    pub points: usize,
    pub truncated: bool,
    /// Each block's rate in words, slowest last: (block, rate).
    pub rates: Vec<(String, String)>,
    /// Events per block: (block, kind, count), most first.
    pub by_block: Vec<(String, String, u64)>,
    pub events: Vec<Event>,
    pub events_dropped: u64,
    /// How events were searched for and what could be missed (0.9.4).
    pub event_search: String,
    /// Plain sentences on what to look at (many rejected steps, a chattering switch…).
    pub notes: Vec<String>,
}

impl RunReport {
    pub fn of(r: &Results) -> RunReport {
        let s = &r.inputs.settings;
        let what = crate::model::SOLVERS.iter().find(|x| x.0 == s.solver).map(|x| x.1.to_string()).unwrap_or_default();
        let mut by: BTreeMap<(String, String), u64> = BTreeMap::new();
        for e in &r.events {
            *by.entry((e.block.clone(), e.kind.clone())).or_default() += 1;
        }
        let mut by_block: Vec<(String, String, u64)> = by.into_iter().map(|((b, k), n)| (b, k, n)).collect();
        by_block.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
        let st = &r.stats;
        let mut notes = vec![];
        let tried = st.steps + st.rejected;
        if tried > 100 && st.rejected * 4 > tried {
            notes.push(format!("{} of {} steps were rejected ({} %): the model may be stiff (try the stiff solver) or switch often.", st.rejected, tried, st.rejected * 100 / tried));
        }
        let span = (r.t_end - s.start).max(1e-300);
        if let Some((b, k, n)) = by_block.first() {
            if *n >= 1000 || (*n as f64) / span > 1e4 {
                notes.push(format!("{k} '{b}' switched {n} times ({:.3e} per second): it may be chattering; a hysteresis or a deadband would calm it.", *n as f64 / span));
            }
        }
        // What the event search can miss (0.9.4, audit SIM-08): a switching function is checked
        // at each step's end (and inside it with an event resolution), so a pulse shorter than a
        // step passes unseen; a function that only touches zero and turns back is no crossing.
        let event_search = if st.nzc == 0 {
            "No block has a switching function: there are no events to find.".to_string()
        } else if s.event_res > 0.0 {
            format!("{} switching function(s), checked at least every {} inside steps: a pulse longer than that is found, and each event is placed to about 1e-12 of the run's length.", st.nzc, time_words(s.event_res))
        } else {
            format!("{} switching function(s), checked at each step's end; the longest step was {}, so a pulse shorter than that could pass unseen (set Event resolution in the run settings to look inside steps). A function that only touches zero and turns back is not an event.", st.nzc, time_words(st.max_h))
        };
        if r.events_dropped > 0 {
            notes.push(format!("The timeline keeps the first {} events; {} more were counted.", r.events.len(), r.events_dropped));
        }
        if r.truncated {
            notes.push(format!("The log stopped at {} points while the run went on to {} s.", r.t.len(), r.t_end));
        }
        if st.stopped && r.t_end < s.stop - 1e-9 * s.stop.abs().max(1.0) {
            notes.push(format!("The run was stopped at {} s, before its stop time {} s.", r.t_end, s.stop));
        }
        RunReport {
            solver: s.solver.clone(),
            what,
            start: s.start,
            stop: s.stop,
            t_end: r.t_end,
            rtol: s.rtol,
            atol: s.atol,
            step: s.step,
            max_step: s.max_step,
            event_res: s.event_res,
            stats: st.clone(),
            points: r.t.len(),
            truncated: r.truncated,
            rates: r.rates.clone(),
            by_block,
            events: r.events.clone(),
            events_dropped: r.events_dropped,
            event_search,
            notes,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct RunStats {
    pub steps: u64,
    pub rejected: u64,
    pub fevals: u64,
    /// Switching-function checks inside steps (the event resolution, 0.7.9).
    pub zc_checks: u64,
    pub events: u64,
    pub stopped: bool,
    pub ms: f64,
    /// The longest accepted step and the number of switching functions (0.9.4).
    pub max_h: f64,
    pub nzc: usize,
}

/// Run control shared with the window: stop, pause, single step, live parameter changes and
/// pacing against the clock.
#[derive(Default)]
pub struct Control {
    pub stop: AtomicBool,
    /// 0 run, 1 paused, 2 take one step then pause
    pub pause: AtomicU8,
    /// Blocks rebuilt with new parameters (live tuning): swapped in at the next accepted step.
    pub swap: Mutex<Vec<(u32, Box<dyn Rt>)>>,
    /// The variable changes behind those swaps (name, value), for the run's manifest (0.9.9).
    pub swap_notes: Mutex<Vec<(String, f64)>>,
    /// Pace as f64 bits (0 = as fast as possible; 1 = real time); NaN bits = take the model's.
    pub pace: AtomicU64,
}

impl Control {
    /// Pace a running model: 1 = real time; 0 or less = as fast as possible.
    pub fn set_pace(&self, p: f64) {
        self.pace.store(if p > 0.0 { p } else { -1.0f64 }.to_bits(), Ordering::Relaxed);
    }
}

/// The blocks whose evaluated parameters differ between two sets of variable values: the ones a
/// live change must rebuild.
pub fn changed_blocks(m: &Model, base: Option<&Path>, a: &BTreeMap<String, f64>, b: &BTreeMap<String, f64>) -> Result<Vec<u32>, String> {
    let e = |e: Vec<Issue>| e.into_iter().map(|i| i.msg).collect::<Vec<_>>().join("; ");
    // The setup script's values too: a slider it depends on changes what it sets (0.6.11).
    let (a, b) = (prepare(m, a).map_err(e)?.0, prepare(m, b).map_err(e)?.0);
    let (va, vb) = (eval_vars(m, &a).map_err(e)?, eval_vars(m, &b).map_err(e)?);
    let (flat, _, scopes) = flatten(m, &mut vec![]);
    let (sa, sb) = (scope_vars(&va, &scopes, &mut vec![]), scope_vars(&vb, &scopes, &mut vec![]));
    Ok(flat
        .iter()
        .filter(|f| match (params(f, &sa[f.scope], base), params(f, &sb[f.scope], base)) {
            (Ok(x), Ok(y)) => x.m != y.m || x.t != y.t,
            _ => true,
        })
        .map(|f| f.id)
        .collect())
}

pub const MAX_POINTS: usize = 2_000_000;

#[derive(Clone)]
pub struct Sim {
    /// Each block's rate (by block id), for the sample-time colours.
    pub rates: Vec<(u32, Rate)>,
    pub nodes: Vec<Node>,
    order: Vec<usize>,
    sig: Vec<f64>,
    ubuf: Vec<f64>,
    pub x0: Vec<f64>,
    nz: usize,
    pub chans: Vec<Chan>,
    pub settings: crate::model::SimSettings,
    pub warnings: Vec<Issue>,
    /// What this compile used (0.6.11).
    pub inputs: Inputs,
    /// Sinks writing CSV files at the end: (block, file, channel range).
    pub files: Vec<(u32, String, Vec<usize>)>,
    tseg: f64,
    /// Torn blocks of algebraic loops (node indices), the last solution of their outputs, and the
    /// time a solve failed.
    tears: Vec<usize>,
    guess: Vec<f64>,
    alg_fail: Option<f64>,
    /// The most time points a run logs (`MAX_POINTS`; tests set it lower).
    pub max_points: usize,
    /// The first logged signal that was not a finite number, and when (0.8.8).
    bad: Option<(String, f64, f64)>,
    /// Restored from a snapshot (0.9.8): the start instant's discrete updates were done in the
    /// run it came from, so the first accepted step does not do them again.
    resumed: bool,
}

fn eval_vars(m: &Model, over: &BTreeMap<String, f64>) -> Result<BTreeMap<String, Mat>, Vec<Issue>> {
    let mut vars: BTreeMap<String, Mat> = BTreeMap::new();
    let mut issues = vec![];
    for v in &m.vars {
        let name = v.name.trim();
        if name.is_empty() {
            continue;
        }
        if !name.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            issues.push(err(0, format!("Variable name '{name}' must start with a letter and use only letters, digits and _")));
            continue;
        }
        if let Some(o) = over.get(name) {
            vars.insert(name.to_string(), Mat::scalar(*o));
            continue;
        }
        match expr::eval(&v.expr, &|n| vars.get(n).cloned()) {
            Ok(x) => {
                vars.insert(name.to_string(), x);
            }
            // An empty variable with a note says what it is for (a draft's unknown action, 0.9.14).
            Err(_) if v.expr.trim().is_empty() && !v.note.trim().is_empty() => issues.push(err(0, format!("Variable {name} has no value yet: {}.", v.note.trim()))),
            Err(e) => issues.push(err(0, format!("Variable {name}: {e}"))),
        }
    }
    if issues.is_empty() {
        Ok(vars)
    } else {
        Err(issues)
    }
}

/// Flatten the diagram tree into a list of blocks with resolved input sources.
/// Flattened blocks, and each subsystem's (in, out) pass-through nodes.
type Subs = BTreeMap<u32, (Vec<usize>, Vec<usize>)>;
/// Masked subsystems in the order they nest: (the scope they sit in, the subsystem). Scope k + 1
/// is the inside of entry k.
type Scopes = Vec<(usize, Block)>;

fn flatten(m: &Model, issues: &mut Vec<Issue>) -> (Vec<Flat>, Subs, Scopes) {
    let mut flat: Vec<Flat> = Vec::new();
    // block id → flat index; subsystem id → (in pass nodes, out pass nodes)
    let mut at: BTreeMap<u32, usize> = BTreeMap::new();
    let mut subs: BTreeMap<u32, (Vec<usize>, Vec<usize>)> = BTreeMap::new();
    let mut scopes: Scopes = vec![];

    #[allow(clippy::too_many_arguments)]
    fn nodes(d: &Diagram, prefix: &str, flat: &mut Vec<Flat>, at: &mut BTreeMap<u32, usize>, subs: &mut BTreeMap<u32, (Vec<usize>, Vec<usize>)>, inside: bool, scopes: &mut Scopes, scope: usize) {
        for b in &d.blocks {
            let name = format!("{prefix}{}", b.name);
            // Notes are only for reading.
            if b.kind == "Note" {
                continue;
            }
            if b.kind == "Subsystem" {
                let sd = b.sub.clone().unwrap_or_default();
                // A mask opens a scope: its parameters, for the blocks inside.
                let inner = if b.mask.is_some() {
                    scopes.push((scope, b.clone()));
                    scopes.len()
                } else {
                    scope
                };
                nodes(&sd, &format!("{name}/"), flat, at, subs, true, scopes, inner);
                let (ins, outs) = blocks::sub_ports(&sd);
                let map = |ids: Vec<u32>| ids.iter().filter_map(|i| at.get(i).cloned()).collect::<Vec<_>>();
                subs.insert(b.id, (map(ins), map(outs)));
                continue;
            }
            let (ni, no) = blocks::ports(b);
            // Ports of subsystems become pass-throughs; at the top level, In is a source of zero
            // and Out a plain sink.
            let (kind, ni, no) = match b.kind.as_str() {
                "Inport" if inside => ("Inport", 1, 1),
                "Outport" if inside => ("Pass", 1, 1),
                "Inport" => ("Constant", 0, 1),
                k => (k, ni, no),
            };
            let (_, onames) = blocks::port_names(b);
            let out_names = (0..no).map(|i| match onames.get(i) {
                Some(n) if !n.is_empty() => format!("{name}.{n}"),
                _ if no > 1 => format!("{name}.{}", i + 1),
                _ => name.clone(),
            }).collect();
            let mut block = b.clone();
            if b.kind == "Inport" && !inside {
                block.kind = "Constant".into();
                block.params.insert("value".into(), "0".into());
            }
            at.insert(b.id, flat.len());
            flat.push(Flat { id: b.id, name, kind: kind.into(), block, inputs: vec![None; ni], nout: no, out_names, parent: prefix.to_string(), scope });
        }
    }
    nodes(&m.root, "", &mut flat, &mut at, &mut subs, false, &mut scopes, 0);

    fn wires(d: &Diagram, flat: &mut [Flat], at: &BTreeMap<u32, usize>, subs: &BTreeMap<u32, (Vec<usize>, Vec<usize>)>, issues: &mut Vec<Issue>) {
        for w in d.wires.iter().filter(|w| !w.phys) {
            let src = match subs.get(&w.from.0) {
                Some((_, outs)) => outs.get(w.from.1).map(|i| (*i, 0)),
                None => at.get(&w.from.0).map(|i| (*i, w.from.1)),
            };
            let dst = match subs.get(&w.to.0) {
                Some((ins, _)) => ins.get(w.to.1).map(|i| (*i, 0)),
                None => at.get(&w.to.0).map(|i| (*i, w.to.1)),
            };
            match (src, dst) {
                (Some(s), Some((di, dp))) if s.1 < flat[s.0].nout && dp < flat[di].inputs.len() => {
                    flat[di].inputs[dp] = Some(s);
                    // A named wire names its signal (in legends and results).
                    if !w.name.is_empty() {
                        flat[s.0].out_names[s.1] = w.name.clone();
                    }
                }
                _ => issues.push(Issue { id: w.to.0, msg: "A wire points to a port that no longer exists; it is ignored.".into(), warn: true }),
            }
        }
        for b in &d.blocks {
            if let Some(s) = &b.sub {
                wires(s, flat, at, subs, issues);
            }
        }
    }
    wires(&m.root, &mut flat, &at, &subs, issues);
    goto_from(&mut flat, issues);
    (flat, subs, scopes)
}

/// The names each scope offers: the model's variables, then each mask's parameters evaluated in
/// the scope around it (an inner mask's names hide the outer ones and the model's).
fn scope_vars(vars: &BTreeMap<String, Mat>, scopes: &Scopes, issues: &mut Vec<Issue>) -> Vec<BTreeMap<String, Mat>> {
    let mut out = vec![vars.clone()];
    for (parent, b) in scopes {
        let mut v = out[*parent].clone();
        for p in b.mask.as_ref().map_or(&[][..], |m| &m.params[..]) {
            if !p.choices.is_empty() {
                continue;
            }
            let text = blocks::param(b, &p.key);
            let outer = &out[*parent];
            match expr::eval(&text, &|n| outer.get(n).cloned()) {
                Ok(x) if x.d.iter().all(|y| !y.is_nan()) => {
                    v.insert(p.key.clone(), x);
                }
                Ok(_) => issues.push(err(b.id, format!("{}: {}: the value is not a number", b.name, if p.label.is_empty() { &p.key } else { &p.label }))),
                Err(e) => issues.push(err(b.id, format!("{}: {}: {e}", b.name, if p.label.is_empty() { &p.key } else { &p.label }))),
            }
        }
        out.push(v);
    }
    out
}

/// Each From becomes a pass-through fed by the signal into the Goto with its tag.
fn goto_from(flat: &mut [Flat], issues: &mut Vec<Issue>) {
    let gotos: Vec<(usize, String, bool, String)> = flat.iter().enumerate().filter(|(_, f)| f.kind == "Goto")
        .map(|(i, f)| (i, blocks::param(&f.block, "tag").trim().to_string(), blocks::param(&f.block, "scope") == "global", f.parent.clone())).collect();
    // Two Gotos may not send the same tag to the same From.
    for (k, (i, tag, glob, par)) in gotos.iter().enumerate() {
        if gotos[..k].iter().any(|(_, t, g, p)| t == tag && (*g || *glob || p == par)) {
            issues.push(err(flat[*i].id, format!("{}: another Goto already sends the tag '{tag}' here", flat[*i].name)));
        }
    }
    for i in 0..flat.len() {
        if flat[i].kind != "From" {
            continue;
        }
        let tag = blocks::param(&flat[i].block, "tag").trim().to_string();
        let found = gotos.iter().find(|(_, t, g, p)| *t == tag && (*g || *p == flat[i].parent));
        match found {
            Some((g, ..)) => {
                let src = flat[*g].inputs.first().cloned().flatten();
                flat[i].kind = "Pass".into();
                flat[i].inputs = vec![src];
            }
            None => issues.push(err(flat[i].id, format!("{}: no Goto sends the tag '{tag}' (a local Goto must be in the same diagram)", flat[i].name))),
        }
    }
}

fn params<'a>(f: &Flat, vars: &'a BTreeMap<String, Mat>, base: Option<&'a Path>) -> Result<Pv<'a>, String> {
    let def_kind = if f.kind == "Pass" { "Outport" } else if f.kind == "PhysTap" || f.kind == "PhysNet" { f.block.kind.as_str() } else { f.kind.as_str() };
    let mut pv = Pv { m: BTreeMap::new(), t: BTreeMap::new(), vars, base };
    let Some(def) = blocks::def(def_kind).or_else(|| blocks::def(&f.block.kind)) else {
        return Err(format!("unknown block type '{}'", f.block.kind));
    };
    for p in &def.params {
        let text = f.block.params.get(p.key).cloned().unwrap_or_else(|| p.def.to_string());
        if p.kind == Pk::Num {
            let v = expr::eval(&text, &|n| vars.get(n).cloned()).map_err(|e| format!("{}: {e}", p.label))?;
            if v.d.iter().any(|x| x.is_nan()) {
                return Err(format!("{}: the value is not a number", p.label));
            }
            pv.m.insert(p.key.into(), v);
        } else {
            pv.t.insert(p.key.into(), text);
        }
    }
    Ok(pv)
}

/// The overrides a compile uses (0.6.11): what the model's setup script sets, then this run's own
/// overrides, which win. The setup script sees the model's values with this run's overrides.
pub fn prepare(m: &Model, over: &BTreeMap<String, f64>) -> Result<(BTreeMap<String, f64>, Option<crate::setup::Outcome>), Vec<Issue>> {
    let Some(s) = m.scripts.iter().find(|s| s.setup) else { return Ok((over.clone(), None)) };
    let seeds: BTreeMap<String, f64> = eval_vars(m, over)?.into_iter().filter_map(|(k, v)| v.s().ok().map(|x| (k, x))).collect();
    let (set, output) = crate::setup::run(&s.code, &seeds).map_err(|e| vec![err(0, format!("The setup script '{}' stopped the run:\n{e}", s.name))])?;
    let set: BTreeMap<String, f64> = set.into_iter().filter(|(k, _)| !over.contains_key(k)).collect();
    let mut all = set.clone();
    all.extend(over.iter().map(|(k, v)| (k.clone(), *v)));
    Ok((all, Some(crate::setup::Outcome { name: s.name.clone(), set, output })))
}

/// Compile with optional variable overrides (sweeps, live tuning, `--set`). The model's setup
/// script runs first (`prepare`).
pub fn compile(m: &Model, base: Option<&Path>, over: &BTreeMap<String, f64>) -> Result<Sim, Vec<Issue>> {
    compile_with(m, base, over, true)
}

/// The Python a model would run (0.8.9): its setup script and its Python blocks, each named.
/// A model from elsewhere runs none of it until the person trusts it (the app's rule).
pub fn code_in(m: &Model) -> Vec<String> {
    fn walk(d: &crate::model::Diagram, path: &str, out: &mut Vec<String>) {
        for b in &d.blocks {
            let p = if path.is_empty() { b.name.clone() } else { format!("{path}/{}", b.name) };
            if b.kind == "PyBlock" {
                out.push(format!("Python block '{p}'"));
            }
            if let Some(sd) = &b.sub {
                walk(sd, &p, out);
            }
        }
    }
    let mut out: Vec<String> = m.scripts.iter().filter(|s| s.setup).map(|s| format!("setup script '{}'", s.name)).collect();
    walk(&m.root, "", &mut out);
    out
}

/// Compile; with `setup` false the model's setup script does not run (checking a model that is
/// not trusted yet: its own values are used, 0.8.9).
pub fn compile_with(m: &Model, base: Option<&Path>, over: &BTreeMap<String, f64>, setup: bool) -> Result<Sim, Vec<Issue>> {
    // An unknown solver is an error, never quietly the default (0.8.10, audit SIM-12).
    if !crate::model::SOLVERS.iter().any(|x| x.0 == m.sim.solver) {
        let all: Vec<&str> = crate::model::SOLVERS.iter().map(|x| x.0).collect();
        return Err(vec![err(0, format!("Unknown solver '{}'. Solvers: {}.", m.sim.solver, all.join(", ")))]);
    }
    let case = over;
    let (over, setup) = if setup { prepare(m, case)? } else { (case.clone(), None) };
    let vars = eval_vars(m, &over)?;
    let inputs = Inputs {
        version: env!("CARGO_PKG_VERSION").into(),
        vars: m.vars.iter().filter_map(|v| {
            let name = v.name.trim();
            let from = if case.contains_key(name) { "run" } else if setup.as_ref().is_some_and(|s| s.set.contains_key(name)) { "setup" } else { "model" };
            vars.get(name).map(|x| InputVar { name: name.to_string(), value: crate::mfile::literal(x), from })
        }).collect(),
        setup,
        settings: m.sim.clone(),
    };
    let mut issues = vec![];
    let (mut flat, subs, scopes) = flatten(m, &mut issues);
    let nets = lift_physical(m, &mut flat);
    let svars = scope_vars(&vars, &scopes, &mut issues);
    let n = flat.len();
    // Parameters
    let mut pvs = Vec::with_capacity(n);
    for f in &flat {
        match params(f, &svars[f.scope], base) {
            Ok(p) => pvs.push(Some(p)),
            Err(e) => {
                issues.push(err(f.id, format!("{}: {e}", f.name)));
                pvs.push(None);
            }
        }
    }
    // Blocks that work on a robot arm (inverse kinematics, controllers) take its description from
    // the Robot arm block named in their "arm" parameter.
    for i in 0..n {
        if !crate::robot::USES_ARM.contains(&flat[i].kind.as_str()) || pvs[i].is_none() {
            continue;
        }
        let want = pvs[i].as_ref().unwrap().t.get("arm").cloned().unwrap_or_default();
        let want = want.trim();
        let j = flat.iter().position(|x| x.kind == "RobotArm" && (x.name == format!("{}{want}", flat[i].parent) || x.name == want));
        match j.and_then(|j| pvs[j].as_ref().map(|p| (p.m.clone(), p.t.clone()))) {
            Some((m2, t2)) => {
                let p = pvs[i].as_mut().unwrap();
                for (k, v) in m2 {
                    p.m.entry(k).or_insert(v);
                }
                for (k, v) in t2 {
                    p.t.entry(k).or_insert(v);
                }
            }
            None => issues.push(err(flat[i].id, format!("{}: no Robot arm (any joints) block named '{want}'", flat[i].name))),
        }
    }
    if issues.iter().any(|i| !i.warn) {
        return Err(issues);
    }
    // Widths: iterate to a fixed point (loops through integrators settle in a few passes).
    let mut ow: Vec<Vec<usize>> = flat.iter().map(|f| vec![1; f.nout]).collect();
    let mut built: Vec<Option<Box<dyn Rt>>> = (0..n).map(|_| None).collect();
    let mut last_iw: Vec<Option<Vec<usize>>> = vec![None; n];
    let mut errs: Vec<Option<String>> = vec![None; n];
    let mut settled = false;
    for _pass in 0..50 {
        let mut changed = false;
        for i in 0..n {
            let iw: Vec<usize> = flat[i].inputs.iter().map(|s| s.map_or(1, |(b, p)| ow[b].get(p).cloned().unwrap_or(1))).collect();
            if last_iw[i].as_ref() == Some(&iw) {
                continue;
            }
            last_iw[i] = Some(iw.clone());
            let built_rt = if flat[i].kind == "PhysNet" {
                let plan = &nets[&i];
                let kinds: Vec<&str> = plan.members.iter().map(|(k, _)| flat[*k].block.kind.as_str()).collect();
                let names: Vec<&str> = plan.members.iter().map(|(k, _)| flat[*k].name.as_str()).collect();
                let ps: Option<Vec<&Pv>> = plan.members.iter().map(|(k, _)| pvs[*k].as_ref()).collect();
                match ps {
                    None => Err("a part's parameters are wrong".into()),
                    Some(ps) => crate::physical::build(plan, &kinds, &names, &ps).map(|(r, w)| (Box::new(r) as Box<dyn Rt>, w)).map_err(|(k, e)| {
                        let who = &flat[plan.members[k.min(plan.members.len() - 1)].0].name;
                        if k == 0 && plan.members.len() > 1 { format!("the network with {who}: {e}") } else { format!("{who}: {e}") }
                    }),
                }
            } else if flat[i].kind == "PhysTap" {
                let w = flat[i].nout;
                Ok((Box::new(rt::Route((0..w).collect())) as Box<dyn Rt>, vec![1; w]))
            } else if flat[i].kind == "BusSelector" {
                bus_pick(&flat, &ow, i).map(|(idx, ws)| (Box::new(rt::Route(idx)) as Box<dyn Rt>, ws))
            } else {
                rt::build(&flat[i].kind, pvs[i].as_ref().unwrap(), &iw)
            };
            match built_rt {
                Ok((r, w)) => {
                    errs[i] = None;
                    built[i] = Some(r);
                    let w: Vec<usize> = (0..flat[i].nout).map(|k| w.get(k).cloned().unwrap_or(1)).collect();
                    if w != ow[i] {
                        ow[i] = w;
                        changed = true;
                    }
                }
                Err(e) => {
                    errs[i] = Some(e);
                    // A block whose output widths its parameters fix (a robot's joint count)
                    // says so, so a loop through it can settle (a robot's, a flight block's).
                    if let Some(w) = crate::robot::width_hint(&flat[i].kind, pvs[i].as_ref().unwrap()).or_else(|| crate::flight::width_hint(&flat[i].kind)) {
                        let w: Vec<usize> = (0..flat[i].nout).map(|k| w.get(k).cloned().unwrap_or(1)).collect();
                        if w != ow[i] {
                            ow[i] = w;
                            changed = true;
                        }
                    }
                }
            }
        }
        if !changed {
            settled = true;
            break;
        }
    }
    if !settled {
        return Err(vec![err(0, "Signal widths keep growing: a loop passes through a Mux that widens the signal every time round.")]);
    }
    for (i, e) in errs.iter().enumerate() {
        if let Some(e) = e {
            issues.push(err(flat[i].id, format!("{}: {e}", flat[i].name)));
        }
    }
    if issues.iter().any(|i| !i.warn) {
        return Err(issues);
    }
    for i in 0..n {
        let iw: Vec<usize> = flat[i].inputs.iter().map(|s| s.map_or(1, |(b, p)| ow[b].get(p).cloned().unwrap_or(1))).collect();
        if last_iw[i].as_ref() != Some(&iw) || built[i].is_none() {
            return Err(vec![err(flat[i].id, format!("{}: its input widths did not settle", flat[i].name))]);
        }
    }
    let rts: Vec<Box<dyn Rt>> = built.into_iter().map(|r| r.unwrap()).collect();
    let rates = rates(&flat, &rts);
    // Unconnected inputs read zero (a warning).
    for f in &flat {
        for (k, s) in f.inputs.iter().enumerate() {
            if s.is_none() {
                issues.push(Issue { id: f.id, msg: format!("{}: input {} is not connected (0 is used)", f.name, k + 1), warn: true });
            }
        }
    }
    // Execution order: Kahn's algorithm on direct-feedthrough edges. A loop with no state (an
    // algebraic loop) is torn: one block in it is computed by Newton iteration at each evaluation.
    let mut tear = vec![false; n];
    let mut order;
    loop {
    let mut indeg = vec![0usize; n];
    let mut users: Vec<Vec<usize>> = vec![vec![]; n];
    for (i, f) in flat.iter().enumerate() {
        if rts[i].feed() && !tear[i] {
            for (src, _) in f.inputs.iter().flatten() {
                indeg[i] += 1;
                users[*src].push(i);
            }
        }
    }
    order = Vec::with_capacity(n);
    let mut q: Vec<usize> = (0..n).filter(|i| indeg[*i] == 0).collect();
    while let Some(i) = q.pop() {
        order.push(i);
        for &u in &users[i] {
            indeg[u] -= 1;
            if indeg[u] == 0 {
                q.push(u);
            }
        }
    }
    if order.len() == n {
        break;
    }
    {
        // Walk back along feedthrough inputs inside the remaining set until a block repeats.
        let left: Vec<bool> = (0..n).map(|i| indeg[i] > 0).collect();
        let start = (0..n).find(|i| left[*i]).unwrap();
        let mut path = vec![start];
        let mut cur = start;
        loop {
            let next = flat[cur].inputs.iter().flatten().map(|s| s.0).find(|s| left[*s]);
            let Some(nx) = next else { break };
            if let Some(pos) = path.iter().position(|p| *p == nx) {
                path = path[pos..].to_vec();
                break;
            }
            path.push(nx);
            cur = nx;
        }
        path.reverse();
        let mut names: Vec<String> = path.iter().map(|i| flat[*i].name.clone()).collect();
        names.push(names[0].clone());
        if tear.iter().filter(|t| **t).count() >= 20 {
            issues.push(err(flat[path[0]].id, format!(
                "Algebraic loop: {}. Every loop needs a block with state (an Integrator, Transfer function with more poles than zeros, Delay or Unit delay).",
                names.join(" → ")
            )));
            return Err(issues);
        }
        tear[path[0]] = true;
        issues.push(Issue { id: flat[path[0]].id, msg: format!("Algebraic loop {} is solved by iteration at each step (slower; a small delay or filter in the loop avoids it).", names.join(" → ")), warn: true });
    }
    }
    // Lay out signals (outputs of a block are contiguous), states and zero-crossings.
    let mut off = 0;
    let mut outs = vec![];
    for w in &ow {
        outs.push(off);
        off += w.iter().sum::<usize>();
    }
    let zero = off;
    let port_slot = |b: usize, p: usize| outs[b] + ow[b][..p].iter().sum::<usize>();
    let (mut xo, mut zo) = (0, 0);
    let mut nodes = Vec::with_capacity(n);
    for (i, (f, mut r)) in flat.iter().zip(rts).enumerate() {
        let ins = f.inputs.iter().map(|s| s.map_or((zero, 1), |(b, p)| (port_slot(b, p), ow[b][p]))).collect();
        let (nx, nz) = (r.nx(), r.nzc());
        let mut x = vec![0.0; nx];
        r.init(&mut x);
        nodes.push((Node { id: f.id, name: f.name.clone(), kind: f.kind.clone(), rt: r, ins, out_off: outs[i], out_w: ow[i].clone(), xo, nx, zo, nz }, x));
        xo += nx;
        zo += nz;
    }
    let mut x0 = vec![];
    let nodes: Vec<Node> = nodes.into_iter().map(|(nd, x)| {
        x0.extend(x);
        nd
    }).collect();
    // Logged channels and file writers.
    let mut chans = vec![];
    let mut files = vec![];
    for (i, f) in flat.iter().enumerate() {
        if !matches!(f.kind.as_str(), "Scope" | "XY" | "ArmView" | "RobotView" | "AircraftView" | "Display" | "ToFile" | "ToPlot") {
            continue;
        }
        let first = chans.len();
        for (p, s) in f.inputs.iter().enumerate() {
            let (slot, w) = nodes[i].ins[p];
            let base = s.map_or_else(|| "(not connected)".to_string(), |(b, bp)| flat[b].out_names[bp].clone());
            for e in 0..w {
                let name = if w > 1 { format!("{base}[{}]", e + 1) } else { base.clone() };
                chans.push(Chan { sink: f.id, port: p, elem: e, name, probe: false, slot: slot + e });
            }
        }
        if f.kind == "ToFile" {
            files.push((f.id, blocks::param(&f.block, "file"), (first..chans.len()).collect()));
        }
    }
    // Every block output, for the probe: by the block (or subsystem) the wire leaves from.
    if m.sim.log_all {
        let mut outs: Vec<(u32, usize, usize, usize)> = vec![];
        for (i, f) in flat.iter().enumerate() {
            for p in 0..f.nout {
                outs.push((f.id, p, i, p));
            }
        }
        for (sid, (_, o)) in &subs {
            for (p, i) in o.iter().enumerate() {
                outs.push((*sid, p, *i, 0));
            }
        }
        for (id, port, i, p) in outs {
            let w = ow[i][p];
            for e in 0..w {
                let base = &flat[i].out_names[p];
                let name = if w > 1 { format!("{base}[{}]", e + 1) } else { base.clone() };
                chans.push(Chan { sink: id, port, elem: e, name, probe: true, slot: port_slot(i, p) + e });
            }
        }
    }
    let nz = zo;
    let tears: Vec<usize> = (0..n).filter(|i| tear[*i]).collect();
    let nguess: usize = tears.iter().map(|i| ow[*i].iter().sum::<usize>()).sum();
    Ok(Sim {
        inputs,
        tears,
        guess: vec![0.0; nguess],
        alg_fail: None,
        max_points: MAX_POINTS,
        bad: None,
        resumed: false,
        rates,
        nodes,
        order,
        sig: vec![0.0; zero + 1],
        ubuf: vec![0.0; 64],
        x0,
        nz,
        chans,
        settings: m.sim.clone(),
        warnings: issues.into_iter().chain(m.repaired.iter().map(|r| Issue { id: 0, msg: format!("When the file was read, {r}. Save the model to keep the repair."), warn: true }))
            // Variables whose formulas and units disagree (0.9.11).
            .chain(crate::units::clashes(m).into_iter().map(|(_, msg)| Issue { id: 0, msg: format!("Units: {msg}."), warn: true }))
            // A draft from a plant snapshot (0.9.14): values the plant did not give.
            .chain(crate::plant::still_assumed(m).into_iter().map(|msg| Issue { id: 0, msg: format!("Not from the plant: {msg}."), warn: true })).collect(),
        files,
        tseg: m.sim.start,
    })
}

/// Physical parts become networks (0.5.1): each connected group of parts is one "PhysNet" flat
/// that takes the parts' signal inputs and gives their signal outputs; each part stays as a
/// "PhysTap" that passes its outputs on (so wires to it keep working). Returns the plans by the
/// network flat's index.
fn lift_physical(m: &Model, flat: &mut Vec<Flat>) -> BTreeMap<usize, crate::physical::Plan> {
    let parts: Vec<(usize, u32, String)> = flat.iter().enumerate().filter(|(_, f)| crate::physical::is_part(&f.kind)).map(|(i, f)| (i, f.id, f.kind.clone())).collect();
    let mut out = BTreeMap::new();
    if parts.is_empty() {
        return out;
    }
    let mut conns = vec![];
    fn walk(d: &Diagram, conns: &mut Vec<((u32, usize), (u32, usize))>) {
        for w in d.wires.iter().filter(|w| w.phys) {
            conns.push((w.from, w.to));
        }
        for b in &d.blocks {
            if let Some(s) = &b.sub {
                walk(s, conns);
            }
        }
    }
    walk(&m.root, &mut conns);
    let refs: Vec<(usize, u32, &str)> = parts.iter().map(|(i, id, k)| (*i, *id, k.as_str())).collect();
    for plan in crate::physical::plan(&refs, &conns) {
        let net = flat.len();
        let first = plan.members[0].0;
        let mut inputs = vec![];
        let mut out_names = vec![];
        for (k, _) in &plan.members {
            inputs.extend(flat[*k].inputs.iter().cloned());
            out_names.extend(flat[*k].out_names.iter().cloned());
        }
        let nout = out_names.len();
        let f = Flat { id: flat[first].id, name: format!("the physical network at {}", flat[first].name), kind: "PhysNet".into(), block: flat[first].block.clone(), inputs, nout, out_names, parent: flat[first].parent.clone(), scope: flat[first].scope };
        let mut off = 0;
        let members: Vec<usize> = plan.members.iter().map(|(k, _)| *k).collect();
        flat.push(f);
        for k in members {
            let no = flat[k].nout;
            flat[k].kind = "PhysTap".into();
            flat[k].inputs = (0..no).map(|q| Some((net, off + q))).collect();
            off += no;
        }
        out.insert(net, plan);
    }
    out
}

/// The signals a Bus Creator groups, by name: its names, or else its inputs' signal names.
fn bus_names(c: &Flat, flat: &[Flat]) -> Vec<String> {
    let given: Vec<String> = blocks::param(&c.block, "names").split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    if given.len() == c.inputs.len() {
        return given;
    }
    c.inputs.iter().enumerate().map(|(k, s)| s.map_or(format!("u{}", k + 1), |(b, p)| flat[b].out_names[p].rsplit('/').next().unwrap_or("").to_string())).collect()
}

/// A Bus Selector's elements: follow its input back (through subsystem ports and Goto/From) to
/// the Bus Creator and find each named signal's place in the bus. (indices, output widths)
fn bus_pick(flat: &[Flat], ow: &[Vec<usize>], i: usize) -> Result<(Vec<usize>, Vec<usize>), String> {
    let mut s = flat[i].inputs.first().cloned().flatten().ok_or("its input is not connected")?;
    for _ in 0..1000 {
        let f = &flat[s.0];
        match (f.kind.as_str(), f.inputs.first().cloned().flatten()) {
            ("Pass" | "Inport", Some(n)) => s = n,
            _ => break,
        }
    }
    let c = &flat[s.0];
    if c.kind != "BusCreator" {
        return Err(format!("its input comes from '{}', not from a Bus Creator", c.name));
    }
    let names = bus_names(c, flat);
    let widths: Vec<usize> = c.inputs.iter().map(|x| x.map_or(1, |(b, p)| ow[b].get(p).cloned().unwrap_or(1))).collect();
    let (mut idx, mut ws) = (vec![], vec![]);
    for want in blocks::param(&flat[i].block, "signals").split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let k = names.iter().position(|n| n == want).ok_or_else(|| format!("the bus has no signal '{want}' (it has {})", names.join(", ")))?;
        let off: usize = widths[..k].iter().sum();
        idx.extend(off..off + widths[k]);
        ws.push(widths[k]);
    }
    if ws.is_empty() {
        return Err("name the signals to pick".into());
    }
    Ok((idx, ws))
}

/// Combine the rates of a block's inputs: constants drop out; one rate is kept; several make it
/// mixed.
fn combine(rs: impl Iterator<Item = Rate>) -> Rate {
    let mut out = Rate::Constant;
    for r in rs {
        out = match (out, r) {
            (o, Rate::Constant | Rate::Inherit) => o,
            (Rate::Constant, r) => r,
            (Rate::Discrete(a), Rate::Discrete(b)) if (a - b).abs() <= 1e-12 * a.max(b) => Rate::Discrete(a),
            (Rate::Continuous, Rate::Continuous) => Rate::Continuous,
            _ => Rate::Mixed,
        };
    }
    out
}

/// Rates by fixed-point iteration over the inputs, as the widths are.
fn rates(flat: &[Flat], rts: &[Box<dyn Rt>]) -> Vec<(u32, Rate)> {
    let n = flat.len();
    let own: Vec<Rate> = (0..n).map(|i| if rts[i].nx() > 0 { Rate::Continuous } else { rts[i].rate() }).collect();
    let mut r: Vec<Rate> = own.iter().map(|o| if *o == Rate::Inherit { Rate::Constant } else { *o }).collect();
    for _ in 0..=n.min(200) {
        let mut changed = false;
        for i in 0..n {
            if own[i] != Rate::Inherit {
                continue;
            }
            // A block with no inputs and no rate of its own (a time source) is continuous.
            let v = if flat[i].inputs.is_empty() { Rate::Continuous } else { combine(flat[i].inputs.iter().flatten().map(|(b, _)| r[*b])) };
            if r[i] != v {
                r[i] = v;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    (0..n).map(|i| (flat[i].id, r[i])).collect()
}

/// One block's rate as the window shows it: "constant", "continuous", "discrete" (with ts) or
/// "mixed". Subsystems take the combined rate of everything inside them.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct RateView {
    pub id: u32,
    pub rate: &'static str,
    pub ts: f64,
    /// The rate in words for the diagram (0.9.2): "1 ms", "const.", "mixed"; empty when continuous.
    pub words: String,
    /// Each output's signal size (0.9.2), for a size on wires carrying more than one value.
    pub outs: Vec<usize>,
}

pub fn rate_view(m: &Model, sim: &Sim) -> Vec<RateView> {
    let by: BTreeMap<u32, Rate> = sim.rates.iter().cloned().collect();
    fn inside(d: &Diagram, by: &BTreeMap<u32, Rate>, out: &mut Vec<Rate>) {
        for b in &d.blocks {
            match &b.sub {
                Some(s) => inside(s, by, out),
                None => out.extend(by.get(&b.id).cloned()),
            }
        }
    }
    let outs: BTreeMap<u32, Vec<usize>> = sim.nodes.iter().map(|n| (n.id, n.out_w.clone())).collect();
    fn walk(d: &Diagram, by: &BTreeMap<u32, Rate>, outs: &BTreeMap<u32, Vec<usize>>, v: &mut Vec<RateView>) {
        for b in &d.blocks {
            let r = match &b.sub {
                Some(s) => {
                    let mut rs = vec![];
                    inside(s, by, &mut rs);
                    walk(s, by, outs, v);
                    Some(combine(rs.into_iter()))
                }
                None => by.get(&b.id).cloned(),
            };
            if let Some(r) = r {
                let (rate, ts) = match r {
                    Rate::Constant | Rate::Inherit => ("constant", 0.0),
                    Rate::Continuous => ("continuous", 0.0),
                    Rate::Discrete(ts) => ("discrete", ts),
                    Rate::Mixed => ("mixed", 0.0),
                };
                let words = match rate {
                    "discrete" => time_words(ts),
                    "constant" => "const.".into(),
                    "mixed" => "mixed".into(),
                    _ => String::new(),
                };
                v.push(RateView { id: b.id, rate, ts, words, outs: outs.get(&b.id).cloned().unwrap_or_default() });
            }
        }
    }
    let mut v = vec![];
    walk(&m.root, &by, &outs, &mut v);
    v
}

impl Sim {
    pub fn nx(&self) -> usize {
        self.x0.len()
    }

    fn gather(sig: &[f64], ins: &[(usize, usize)], ubuf: &mut Vec<f64>) {
        ubuf.clear();
        for (o, w) in ins {
            ubuf.extend_from_slice(&sig[*o..*o + *w]);
        }
    }

    /// Compute every output at (t, x).
    fn outputs(&mut self, c: &Ctx, x: &[f64]) {
        if !self.tears.is_empty() {
            return self.solve_loops(c, x);
        }
        let Sim { nodes, order, sig, ubuf, .. } = self;
        for &i in order.iter() {
            let nd = &nodes[i];
            Self::gather(sig, &nd.ins, ubuf);
            let w: usize = nd.out_w.iter().sum();
            nd.rt.out(c, &x[nd.xo..nd.xo + nd.nx], ubuf, &mut sig[nd.out_off..nd.out_off + w]);
        }
    }

    /// With the torn blocks' outputs set to g, compute the rest; return what the torn blocks
    /// would output minus g.
    fn tear_residual(&mut self, c: &Ctx, x: &[f64], g: &[f64]) -> Vec<f64> {
        let Sim { nodes, order, sig, ubuf, tears, .. } = self;
        let mut k = 0;
        for &i in tears.iter() {
            let nd = &nodes[i];
            let w: usize = nd.out_w.iter().sum();
            sig[nd.out_off..nd.out_off + w].copy_from_slice(&g[k..k + w]);
            k += w;
        }
        for &i in order.iter() {
            if tears.contains(&i) {
                continue;
            }
            let nd = &nodes[i];
            Self::gather(sig, &nd.ins, ubuf);
            let w: usize = nd.out_w.iter().sum();
            nd.rt.out(c, &x[nd.xo..nd.xo + nd.nx], ubuf, &mut sig[nd.out_off..nd.out_off + w]);
        }
        let mut r = Vec::with_capacity(g.len());
        let mut tmp = vec![];
        for &i in tears.iter() {
            let nd = &nodes[i];
            Self::gather(sig, &nd.ins, ubuf);
            let w: usize = nd.out_w.iter().sum();
            tmp.clear();
            tmp.resize(w, 0.0);
            nd.rt.out(c, &x[nd.xo..nd.xo + nd.nx], ubuf, &mut tmp);
            let at = r.len();
            r.extend(tmp.iter().zip(&g[at..at + w]).map(|(h, gi)| h - gi));
        }
        r
    }

    /// Newton's method on the torn outputs, from the last solution; the Jacobian by differences.
    fn solve_loops(&mut self, c: &Ctx, x: &[f64]) {
        let n = self.guess.len();
        let mut g = self.guess.clone();
        let mut r = self.tear_residual(c, x, &g);
        // Each torn signal meets its own tolerance (0.9.3, audit SIM-06): a pressure of 1e7 Pa
        // in the loop no longer lets a flow of 1e-4 m³/s beside it stay wrong.
        let within = |r: &[f64], g: &[f64], tol: f64| r.iter().zip(g).all(|(ri, gi)| ri.abs() <= tol * (1.0 + gi.abs()));
        for _ in 0..60 {
            if within(&r, &g, 1e-11) {
                break;
            }
            let mut j = vec![0.0; n * n];
            for k in 0..n {
                let h = 1e-7 * g[k].abs().max(1.0);
                let mut g2 = g.clone();
                g2[k] += h;
                let r2 = self.tear_residual(c, x, &g2);
                for i in 0..n {
                    j[i * n + k] = (r2[i] - r[i]) / h;
                }
            }
            let Some(lu) = crate::linalg::Lu::new(j, n) else { break };
            let mut d: Vec<f64> = r.iter().map(|v| -v).collect();
            lu.solve(&mut d);
            for k in 0..n {
                g[k] += d[k];
            }
            r = self.tear_residual(c, x, &g);
        }
        let ok = within(&r, &g, 1e-8) && g.iter().all(|v| v.is_finite());
        // Only an accepted step's failure counts: a trial step the solver rejects may fail and
        // be retried smaller. A failed solve does not become the next starting guess.
        if !ok && c.major && self.alg_fail.is_none() {
            self.alg_fail = Some(c.t);
        }
        if ok {
            self.guess = g;
        }
    }

    fn zcs(&mut self, c: &Ctx, x: &[f64], z: &mut [f64]) {
        self.outputs(c, x);
        let Sim { nodes, sig, ubuf, .. } = self;
        for nd in nodes.iter().filter(|n| n.nz > 0) {
            Self::gather(sig, &nd.ins, ubuf);
            nd.rt.zc(c, &x[nd.xo..nd.xo + nd.nx], ubuf, &mut z[nd.zo..nd.zo + nd.nz]);
        }
    }

    pub fn opts(&self) -> Opts {
        let s = &self.settings;
        let span = s.stop - s.start;
        Opts {
            method: Method::parse(&s.solver),
            t0: s.start,
            t1: s.stop,
            h: s.step.min(span),
            hmax: if s.max_step > 0.0 { s.max_step } else { span / 500.0 },
            rtol: s.rtol,
            atol: s.atol,
            event_res: if s.event_res > 0.0 { s.event_res } else { span / 2000.0 },
        }
    }
}

impl Ode for Sim {
    fn n(&self) -> usize {
        self.x0.len()
    }
    fn f(&mut self, t: f64, tseg: f64, x: &[f64], dx: &mut [f64]) {
        let c = Ctx { t, tseg, major: false };
        self.outputs(&c, x);
        let Sim { nodes, sig, ubuf, .. } = self;
        for nd in nodes.iter().filter(|n| n.nx > 0) {
            Self::gather(sig, &nd.ins, ubuf);
            nd.rt.deriv(&c, &x[nd.xo..nd.xo + nd.nx], ubuf, &mut dx[nd.xo..nd.xo + nd.nx]);
        }
    }
}

/// The running simulation: the system, the results, and a callback for live updates.
pub struct Runner<'a> {
    pub sim: Sim,
    pub res: Results,
    pub ctl: Option<&'a Control>,
    pub on_major: Option<&'a mut dyn FnMut(&Results)>,
    /// Pacing: (wall clock, model time, pace) when the pace last changed.
    pub anchor: Option<(std::time::Instant, f64, f64)>,
}

impl Hooks for Runner<'_> {
    fn next_hit(&self, t: f64) -> f64 {
        self.sim.nodes.iter().map(|n| n.rt.next_hit(t)).fold(f64::INFINITY, f64::min)
    }
    fn major(&mut self, t: f64, x: &mut [f64]) -> bool {
        let c = Ctx { t, tseg: t, major: true };
        self.sim.outputs(&c, x);
        if self.sim.nodes.iter().any(|n| n.rt.fault().is_some()) {
            return false;
        }
        // A logged signal that is not a finite number ends the run with an error: never a
        // result that looks good (0.8.8; NaN from 1/0 or sqrt(-1) in a model with no states).
        if let Some(ch) = self.sim.chans.iter().find(|ch| !self.sim.sig[ch.slot].is_finite()) {
            self.sim.bad = Some((ch.name.clone(), t, self.sim.sig[ch.slot]));
            return false;
        }
        self.sim.tseg = t;
        self.res.t_end = t;
        if self.res.t.len() < self.sim.max_points {
            self.res.t.push(t);
            for (k, ch) in self.sim.chans.iter().enumerate() {
                self.res.y[k].push(self.sim.sig[ch.slot]);
            }
        } else {
            self.res.truncated = true;
        }
        let resumed = std::mem::take(&mut self.sim.resumed);
        let Sim { nodes, sig, ubuf, .. } = &mut self.sim;
        for nd in nodes.iter_mut().filter(|_| !resumed) {
            Sim::gather(sig, &nd.ins, ubuf);
            nd.rt.update(&c, &mut x[nd.xo..nd.xo + nd.nx], ubuf);
        }
        if let Some(cb) = self.on_major.as_mut() {
            cb(&self.res);
        }
        if let Some(ctl) = self.ctl {
            // Live tuning: rebuilt blocks take over from the next step; states are kept.
            if let Ok(mut sw) = ctl.swap.try_lock() {
                if !sw.is_empty() {
                    if let Ok(mut n) = ctl.swap_notes.lock() {
                        self.res.live.extend(n.drain(..).map(|(name, value)| crate::manifest::LiveChange { t, name, value }));
                    }
                }
                for (id, rt) in sw.drain(..) {
                    if let Some(nd) = self.sim.nodes.iter_mut().find(|n| n.id == id && n.nx == rt.nx() && n.nz == rt.nzc() && n.rt.rate() == rt.rate()) {
                        nd.rt = rt;
                    }
                }
            }
            // Pacing against the clock.
            let pb = ctl.pace.load(Ordering::Relaxed);
            let pace = if pb == 0 { self.sim.settings.pace } else { f64::from_bits(pb) };
            if pace > 0.0 && pace.is_finite() {
                let now = std::time::Instant::now();
                let a = match self.anchor {
                    Some(a) if a.2 == pace => a,
                    _ => {
                        self.anchor = Some((now, t, pace));
                        (now, t, pace)
                    }
                };
                let due = (t - a.1) / pace;
                while a.0.elapsed().as_secs_f64() < due && !ctl.stop.load(Ordering::Relaxed) {
                    std::thread::sleep(std::time::Duration::from_secs_f64((due - a.0.elapsed().as_secs_f64()).clamp(0.0, 0.02)));
                }
            }
            loop {
                if ctl.stop.load(Ordering::Relaxed) {
                    return false;
                }
                match ctl.pause.load(Ordering::Relaxed) {
                    0 => break,
                    2 => {
                        ctl.pause.store(1, Ordering::Relaxed);
                        break;
                    }
                    _ => std::thread::sleep(std::time::Duration::from_millis(15)),
                }
            }
        }
        true
    }
    fn nzc(&self) -> usize {
        self.sim.nz
    }
    fn zc(&mut self, t: f64, x: &[f64], z: &mut [f64]) {
        let c = Ctx { t, tseg: self.sim.tseg, major: false };
        self.sim.zcs(&c, x, z);
    }
    fn event(&mut self, t: f64, which: &[(usize, bool)]) {
        for (i, up) in which {
            if self.res.events.len() >= MAX_EVENTS {
                self.res.events_dropped += 1;
                continue;
            }
            if let Some(nd) = self.sim.nodes.iter().find(|n| *i >= n.zo && *i < n.zo + n.nz) {
                self.res.events.push(Event { t, id: nd.id, block: nd.name.clone(), kind: nd.kind.clone(), dir: if *up { "rising" } else { "falling" } });
            }
        }
    }
}

impl Ode for Runner<'_> {
    fn n(&self) -> usize {
        self.sim.n()
    }
    fn f(&mut self, t: f64, tseg: f64, x: &[f64], dx: &mut [f64]) {
        self.sim.f(t, tseg, x, dx)
    }
}

/// Run `f` on a block's evaluated parameters (numbers and texts), where it sits.
pub fn with_params<R>(m: &Model, id: u32, base: Option<&Path>, f: impl FnOnce(&Pv) -> Result<R, String>) -> Result<R, String> {
    let vars = eval_vars(m, &BTreeMap::new()).map_err(|e| e.into_iter().map(|i| i.msg).collect::<Vec<_>>().join("; "))?;
    let (flat, _, scopes) = flatten(m, &mut vec![]);
    let svars = scope_vars(&vars, &scopes, &mut vec![]);
    let fl = flat.iter().find(|x| x.id == id).ok_or("The block no longer exists.")?;
    let p = params(fl, &svars[fl.scope], base)?;
    f(&p)
}

/// A block's numeric parameters, evaluated where it sits (model variables or its mask's).
pub fn block_numbers(m: &Model, id: u32) -> Result<BTreeMap<String, f64>, String> {
    let vars = eval_vars(m, &BTreeMap::new()).map_err(|e| e.into_iter().map(|i| i.msg).collect::<Vec<_>>().join("; "))?;
    let (flat, _, scopes) = flatten(m, &mut vec![]);
    let svars = scope_vars(&vars, &scopes, &mut vec![]);
    let f = flat.iter().find(|f| f.id == id).ok_or("The block no longer exists.")?;
    let p = params(f, &svars[f.scope], None)?;
    Ok(p.m.into_iter().filter_map(|(k, v)| v.s().ok().map(|x| (k, x))).collect())
}

/// The model's variables as numbers (scalars only), for trim.
pub fn var_values(m: &Model) -> Result<BTreeMap<String, f64>, Vec<Issue>> {
    Ok(eval_vars(m, &BTreeMap::new())?.into_iter().filter_map(|(k, v)| v.s().ok().map(|x| (k, x))).collect())
}

/// For linearisation and trim: the system as a function of its states and held inputs.
impl Sim {
    /// Take out these blocks' runtimes (for a live swap into a running copy of the model).
    pub fn take_rts(&mut self, ids: &[u32]) -> Vec<(u32, Box<dyn Rt>)> {
        self.nodes.iter().filter(|n| ids.contains(&n.id)).map(|n| (n.id, n.rt.clone_box())).collect()
    }

    /// The same, refusing a change that alters what a block's states, switching functions,
    /// outputs or rate mean (0.9.4, audit SIM-09): a live swap must keep the running states'
    /// meaning. `before` is the model compiled with the values in use now.
    pub fn take_rts_checked(&mut self, ids: &[u32], before: &Sim) -> Result<Vec<(u32, Box<dyn Rt>)>, String> {
        for n in self.nodes.iter().filter(|n| ids.contains(&n.id)) {
            let Some(o) = before.nodes.iter().find(|o| o.id == n.id) else {
                return Err(format!("'{}' would be a new block: stop the run and start it again to use this value.", n.name));
            };
            let why = if n.kind != o.kind {
                Some(("the kind".to_string(), String::new()))
            } else if n.nx != o.nx {
                Some(("the number of states".to_string(), format!(" ({} → {})", o.nx, n.nx)))
            } else if n.nz != o.nz {
                Some(("the switching functions".to_string(), format!(" ({} → {})", o.nz, n.nz)))
            } else if n.out_w != o.out_w {
                Some(("the size of the outputs".to_string(), String::new()))
            } else if n.rt.rate() != o.rt.rate() {
                Some(("the rate".to_string(), format!(" ({} → {})", rate_words(&o.rt.rate()), rate_words(&n.rt.rate()))))
            } else {
                None
            };
            if let Some((w, d)) = why {
                return Err(format!("Changing this value live would change {w} of '{}'{d}: stop the run and start it again to use it.", n.name));
            }
        }
        Ok(self.take_rts(ids))
    }
    /// Where node `i`'s continuous states sit in the state vector: (offset, count).
    pub fn states(&self, i: usize) -> (usize, usize) {
        (self.nodes[i].xo, self.nodes[i].nx)
    }
    pub fn node_of(&self, id: u32) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }
    /// The first output of a block: (signal offset, width).
    pub fn out_of(&self, id: u32) -> Option<(usize, usize)> {
        self.node_of(id).map(|i| (self.nodes[i].out_off, self.nodes[i].out_w.first().cloned().unwrap_or(1)))
    }
    /// Replace a block by a held value (the input of an analysis point).
    pub fn hold(&mut self, i: usize, v: f64) {
        self.nodes[i].rt = Box::new(rt::Hold(v));
    }
    /// Derivatives at (t, x); the signals are left as computed there.
    pub fn eval(&mut self, t: f64, x: &[f64], dx: &mut [f64]) {
        self.f(t, t, x, dx)
    }
    pub fn signal(&self, slot: usize) -> f64 {
        self.sig[slot]
    }
    pub fn has_discrete(&self) -> bool {
        self.rates.iter().any(|(_, r)| matches!(r, Rate::Discrete(_)))
    }

    /// The model's structure as text (0.9.8): each block's id, kind, states, switching functions,
    /// output sizes and rate. A snapshot fits only a model of the same structure.
    pub fn shape(&self) -> String {
        self.nodes.iter().map(|n| format!("{}:{}:{}:{}:{:?}:{:?};", n.id, n.kind, n.nx, n.nz, n.out_w, n.rt.rate())).collect()
    }

    /// Every block's own state (0.9.8, audit SIM-10), with the structure it belongs to.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot { shape: self.shape(), blocks: self.nodes.iter().map(|n| (n.id, n.rt.save())).filter(|(_, s)| !s.is_empty()).collect() }
    }

    /// Put a snapshot back, before the run. An error says why it does not fit; nothing is half
    /// restored (each block takes its state or the whole restore is refused first).
    pub fn restore(&mut self, s: &Snapshot) -> Result<(), String> {
        if s.shape != self.shape() {
            return Err("the model's structure is not the same as where it ended (a block's states, outputs or sample time changed)".into());
        }
        let mut trial: Vec<(usize, Box<dyn Rt>)> = vec![];
        for (id, st) in &s.blocks {
            let i = self.nodes.iter().position(|n| n.id == *id).ok_or("a block is missing")?;
            let mut rt = self.nodes[i].rt.clone_box();
            if !rt.load(st) {
                return Err(format!("the state of '{}' does not fit it", self.nodes[i].name));
            }
            trial.push((i, rt));
        }
        for (i, rt) in trial {
            self.nodes[i].rt = rt;
        }
        self.resumed = true;
        Ok(())
    }

    /// Sampled Python blocks: their own variables cannot be carried over (0.9.8).
    pub fn python_sampled(&self) -> Vec<String> {
        self.nodes.iter().filter(|n| n.kind == "PyBlock" && matches!(n.rt.rate(), Rate::Discrete(_))).map(|n| n.name.clone()).collect()
    }
}

/// Run a compiled system to time `t` and return it with its states there (discrete states and
/// modes as they are at `t`): an operating point taken from a run.
pub fn run_to(mut sim: Sim, t: f64) -> Result<(Sim, Vec<f64>), String> {
    let mut x = sim.x0.clone();
    if t <= sim.settings.start {
        return Ok((sim, x));
    }
    sim.settings.stop = t;
    sim.chans.clear();
    let opts = sim.opts();
    let mut r = Runner { sim, res: Results::default(), ctl: None, on_major: None, anchor: None };
    solve::drive(&mut r, &mut x, &opts)?;
    Ok((r.sim, x))
}

/// Every block's own state at a moment of a run (0.9.8), for a case that starts where another ended.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub shape: String,
    pub blocks: Vec<(u32, Vec<f64>)>,
}

/// Run a compiled system to the stop time.
pub fn run<'a>(sim: Sim, ctl: Option<&'a Control>, on_major: Option<&'a mut dyn FnMut(&Results)>) -> Result<Results, String> {
    run_x(sim, ctl, on_major).map(|r| r.0)
}

/// Run to the stop time and also give the continuous state there (a study's next case can start
/// from it, 0.8.1).
pub fn run_x<'a>(sim: Sim, ctl: Option<&'a Control>, on_major: Option<&'a mut dyn FnMut(&Results)>) -> Result<(Results, Vec<f64>), String> {
    run_xs(sim, ctl, on_major).map(|(r, x, _)| (r, x))
}

/// The same, with every block's own state at the end (0.9.8).
pub fn run_xs<'a>(sim: Sim, ctl: Option<&'a Control>, on_major: Option<&'a mut dyn FnMut(&Results)>) -> Result<(Results, Vec<f64>, Snapshot), String> {
    let started = std::time::Instant::now();
    let opts = sim.opts();
    if !opts.method.adaptive() && !(opts.h > 0.0) {
        return Err("The fixed step must be positive.".into());
    }
    let mut x = sim.x0.clone();
    let chans = sim.chans.clone();
    let k = chans.len();
    let inputs = sim.inputs.clone();
    // Each block's rate in words, discrete ones fastest first (0.9.1).
    let mut rates: Vec<(f64, String, String)> = sim.rates.iter().filter_map(|(id, r)| {
        let n = sim.nodes.iter().find(|n| n.id == *id)?;
        let key = match r { Rate::Discrete(ts) => *ts, Rate::Continuous => -1.0, _ => f64::INFINITY };
        Some((key, n.name.clone(), rate_words(r)))
    }).collect();
    rates.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let rates = rates.into_iter().map(|(_, b, w)| (b, w)).collect();
    let mut r = Runner { sim, res: Results { chans, y: vec![vec![]; k], inputs, rates, ..Default::default() }, ctl, on_major, anchor: None };
    let st = solve::drive(&mut r, &mut x, &opts);
    // A block's own error (a Python block's exception) says what went wrong better than the
    // solver's complaint about the values it left behind.
    if let Some(e) = r.sim.nodes.iter().find_map(|n| n.rt.fault().map(|f| format!("{}: {f}", n.name))) {
        return Err(e);
    }
    if let Some((name, t, v)) = &r.sim.bad {
        let what = if v.is_nan() { "not a number (NaN)" } else { "infinite" };
        return Err(format!("The signal '{name}' became {what} at t = {t} s: look for a division by zero, the root or logarithm of a negative number, or a value that grows without bound."));
    }
    // When the solver gave up, a block that failed on the steps it tried says why (0.9.11).
    let st: Stats = match st {
        Ok(s) => s,
        Err(e) => return Err(match r.sim.nodes.iter().find_map(|n| n.rt.hint().map(|h| format!("{}: {h}", n.name))) {
            Some(h) => format!("{h}. (The solver stopped: {e})"),
            None => e,
        }),
    };
    if let Some(t) = r.sim.alg_fail {
        let names: Vec<String> = r.sim.tears.iter().map(|i| r.sim.nodes[*i].name.clone()).collect();
        return Err(format!("The algebraic loop through {} has no solution near t = {t:.6} s (Newton's method did not converge).", names.join(", ")));
    }
    let mut res = r.res;
    res.stats = RunStats { steps: st.steps, rejected: st.rejected, fevals: st.fevals, zc_checks: st.zc_checks, events: st.events, stopped: st.stopped, ms: started.elapsed().as_secs_f64() * 1e3, max_h: st.max_h, nzc: st.nzc };
    let snap = r.sim.snapshot();
    Ok((res, x, snap))
}

/// Compile and run in one go (tests, sweeps, the command line).
pub fn simulate(m: &Model, base: Option<&Path>, over: &BTreeMap<String, f64>) -> Result<Results, Vec<Issue>> {
    let sim = compile(m, base, over)?;
    run(sim, None, None).map_err(|e| vec![err(0, e)])
}

/// Write the channels of a sink as CSV (time first).
pub fn csv(res: &Results, cols: &[usize]) -> String {
    let mut s = String::from("time");
    for c in cols {
        s.push(',');
        s.push_str(&res.chans[*c].name.replace(',', " "));
    }
    s.push('\n');
    for (i, t) in res.t.iter().enumerate() {
        s.push_str(&format!("{t}"));
        for c in cols {
            s.push_str(&format!(",{}", res.y[*c][i]));
        }
        s.push('\n');
    }
    s
}

/// Reduce a series for drawing: per bucket of time, keep the first, min, max and last points, so
/// peaks survive at any zoom.
pub fn decimate(t: &[f64], y: &[f64], t0: f64, t1: f64, buckets: usize) -> (Vec<f64>, Vec<f64>) {
    let i0 = t.partition_point(|v| *v < t0).saturating_sub(1);
    let i1 = (t.partition_point(|v| *v <= t1) + 1).min(t.len());
    if i1 <= i0 {
        return (vec![], vec![]);
    }
    if i1 - i0 <= buckets * 4 {
        return (t[i0..i1].to_vec(), y[i0..i1].to_vec());
    }
    let (mut ot, mut oy) = (Vec::with_capacity(buckets * 4), Vec::with_capacity(buckets * 4));
    let span = (t1 - t0).max(1e-300);
    let mut i = i0;
    for b in 0..buckets {
        let end_t = t0 + span * (b + 1) as f64 / buckets as f64;
        let st = i;
        while i < i1 && (t[i] <= end_t || b == buckets - 1) {
            i += 1;
        }
        if i == st {
            continue;
        }
        let seg = st..i;
        let (mut lo, mut hi) = (st, st);
        for k in seg.clone() {
            if y[k] < y[lo] {
                lo = k;
            }
            if y[k] > y[hi] {
                hi = k;
            }
        }
        let mut idx = vec![st, lo, hi, i - 1];
        idx.sort_unstable();
        idx.dedup();
        for k in idx {
            ot.push(t[k]);
            oy.push(y[k]);
        }
    }
    (ot, oy)
}

/// A block's linear system, for analysis (Bode, step, poles and zeros, margins).
#[derive(Clone, Debug, Serialize)]
pub struct LinSys {
    pub name: String,
    pub a: Vec<Vec<f64>>,
    pub b: Vec<Vec<f64>>,
    pub c: Vec<Vec<f64>>,
    pub d: Vec<Vec<f64>>,
}

fn rows(m: &Mat) -> Vec<Vec<f64>> {
    (0..m.r).map(|i| (0..m.c).map(|j| m.at(i, j)).collect()).collect()
}

/// The linear model of one block: transfer function, zero-pole-gain, state space, PID, gain,
/// integrator, or the DC motor (voltage to speed).
pub fn linear(m: &Model, id: u32) -> Result<LinSys, String> {
    let b = m.block(id).ok_or("Select a block first.")?.clone();
    let vars = eval_vars(m, &BTreeMap::new()).map_err(|e| e.into_iter().map(|i| i.msg).collect::<Vec<_>>().join("; "))?;
    // Inside a masked subsystem the block sees the mask's parameters.
    let (flat, _, scopes) = flatten(m, &mut vec![]);
    let mut issues = vec![];
    let svars = scope_vars(&vars, &scopes, &mut issues);
    let scope = flat.iter().find(|f| f.id == id).map_or(0, |f| f.scope);
    if let Some(i) = issues.first() {
        return Err(i.msg.clone());
    }
    let f = Flat { id, name: b.name.clone(), kind: b.kind.clone(), block: b.clone(), inputs: vec![], nout: 1, out_names: vec![], parent: String::new(), scope };
    let p = params(&f, &svars[scope], None).map_err(|e| format!("{}: {e}", b.name))?;
    let s = |k: &str| p.m.get(k).and_then(|v| v.s().ok()).ok_or_else(|| format!("{}: {k} must be a single number", b.name));
    let lin = match b.kind.as_str() {
        "TransferFcn" | "ZPK" | "StateSpace" => {
            // Build once to get the block's own checks and messages.
            rt::build(&b.kind, &p, &[p.m.get("B").map_or(1, |m| m.c)]).map_err(|e| format!("{}: {e}", b.name))?;
            match b.kind.as_str() {
                "TransferFcn" => rt::tf2ss(&p.m["num"].d, &p.m["den"].d)?,
                "ZPK" => {
                    let z = rt::poly(&rt::parse_roots(&p.t["zeros"])?)?;
                    let k = s("k")?;
                    rt::tf2ss(&z.iter().map(|v| v * k).collect::<Vec<_>>(), &rt::poly(&rt::parse_roots(&p.t["poles"])?)?)?
                }
                _ => {
                    let mut d = p.m["D"].clone();
                    let (bm, cm) = (p.m["B"].clone(), p.m["C"].clone());
                    if d.is_scalar() && d.d[0] == 0.0 {
                        d = Mat { r: cm.r, c: bm.c, d: vec![0.0; cm.r * bm.c] };
                    }
                    rt::Lin { a: p.m["A"].clone(), b: bm, c: cm, d, x0: vec![] }
                }
            }
        }
        "PID" => {
            let (kp, ki, kd, n) = (s("P")?, s("I")?, s("D")?, s("N")?);
            if kd != 0.0 {
                rt::tf2ss(&[kp + kd * n, kp * n + ki, ki * n], &[1.0, n, 0.0])?
            } else if ki != 0.0 {
                rt::tf2ss(&[kp, ki], &[1.0, 0.0])?
            } else {
                rt::tf2ss(&[kp], &[1.0])?
            }
        }
        "Gain" => rt::tf2ss(&[s("k")?], &[1.0])?,
        "Integrator" => rt::tf2ss(&[1.0], &[1.0, 0.0])?,
        "DCMotor" => {
            let (r, l, ke, kt, j, bf) = (s("R")?, s("L")?, s("Ke")?, s("Kt")?, s("J")?, s("b")?);
            rt::Lin {
                a: Mat { r: 2, c: 2, d: vec![-r / l, -ke / l, kt / j, -bf / j] },
                b: Mat { r: 2, c: 1, d: vec![1.0 / l, 0.0] },
                c: Mat { r: 1, c: 2, d: vec![0.0, 1.0] },
                d: Mat::scalar(0.0),
                x0: vec![],
            }
        }
        k => return Err(format!("Linear analysis works on transfer functions, zero-pole-gain, state space, PID, gain, integrator and DC motor blocks, not on '{k}'. Linearising whole models arrives in 0.3.")),
    };
    Ok(LinSys { name: b.name, a: rows(&lin.a), b: rows(&lin.b), c: rows(&lin.c), d: rows(&lin.d) })
}

/// Reduce several series sampled at the same times, keeping each one's peaks: the union of the
/// points `decimate` would keep for every series, so they still share one time axis.
pub fn decimate_multi(t: &[f64], ys: &[&[f64]], t0: f64, t1: f64, buckets: usize) -> (Vec<f64>, Vec<Vec<f64>>) {
    let i0 = t.partition_point(|v| *v < t0).saturating_sub(1);
    let i1 = (t.partition_point(|v| *v <= t1) + 1).min(t.len());
    if i1 <= i0 {
        return (vec![], vec![vec![]; ys.len()]);
    }
    let idx: Vec<usize> = if i1 - i0 <= buckets * 4 {
        (i0..i1).collect()
    } else {
        let span = (t1 - t0).max(1e-300);
        let mut keep = Vec::with_capacity(buckets * (2 + 2 * ys.len()));
        let mut i = i0;
        for b in 0..buckets {
            let end_t = t0 + span * (b + 1) as f64 / buckets as f64;
            let st = i;
            while i < i1 && (t[i] <= end_t || b == buckets - 1) {
                i += 1;
            }
            if i == st {
                continue;
            }
            keep.push(st);
            keep.push(i - 1);
            for y in ys {
                let (mut lo, mut hi) = (st, st);
                for k in st..i {
                    if y[k] < y[lo] {
                        lo = k;
                    }
                    if y[k] > y[hi] {
                        hi = k;
                    }
                }
                keep.push(lo);
                keep.push(hi);
            }
        }
        keep.sort_unstable();
        keep.dedup();
        keep
    };
    (idx.iter().map(|i| t[*i]).collect(), ys.iter().map(|y| idx.iter().map(|i| y[*i]).collect()).collect())
}

#[cfg(test)]
mod decimate_tests {
    #[test]
    fn keeps_peaks_on_a_shared_axis() {
        let t: Vec<f64> = (0..100_000).map(|i| i as f64 * 1e-3).collect();
        let a: Vec<f64> = t.iter().map(|x| if (*x - 37.0).abs() < 1e-9 { 9.0 } else { x.sin() }).collect();
        let b: Vec<f64> = t.iter().map(|x| if (*x - 61.5).abs() < 1e-9 { -7.0 } else { x.cos() }).collect();
        let (tt, ys) = super::decimate_multi(&t, &[&a, &b], 0.0, 100.0, 200);
        assert!(tt.len() < 2000 && ys[0].len() == tt.len() && ys[1].len() == tt.len());
        assert!(ys[0].contains(&9.0) && ys[1].contains(&-7.0), "peaks of both series are kept");
        assert!(tt.windows(2).all(|w| w[0] < w[1]));
    }
}
