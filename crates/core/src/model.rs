//! The model: a diagram of blocks and wires (subsystems hold their own diagram), model variables,
//! and the run settings. Saved as `.dsim`: pretty JSON with a format version and migrations.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 2 (0.2.0): masks on subsystems. Format 1 files open unchanged.
/// The newest file format this version reads. Files are saved as format 3 only when they hold
/// physical connections (0.5.1), so older versions still open everything else.
pub const FORMAT: u32 = 3;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Model {
    /// What reading the file had to repair (0.8.10): never saved; checks and runs report it as
    /// warnings, so nothing is changed silently.
    #[serde(skip)]
    pub repaired: Vec<String>,
    pub format: u32,
    pub name: String,
    pub notes: String,
    /// Model variables, evaluated in order; block parameters may use them (and sweeps vary them).
    pub vars: Vec<Var>,
    pub sim: SimSettings,
    pub root: Diagram,
    /// The next free id for blocks and wires (ids are unique in the whole model).
    pub next: u32,
    /// Saved operating points (0.2.5): states and variable values where the model is at rest.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ops: Vec<OpPoint>,
    /// Python scripts kept with the model (0.6.3); at most one is the setup script, run before
    /// every run in the app.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<Script>,
    /// The plant loop this model was drafted from (0.9.14), with the values assumed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plant: Option<crate::plant::Link>,
}

/// A Python script kept with the model (0.6.3).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Script {
    pub name: String,
    pub code: String,
    /// The setup script: run before every run; the model variables it assigns are used for that
    /// run (the model itself is not changed).
    pub setup: bool,
}

/// An operating point found by trim (or taken from a run): to linearise around.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OpPoint {
    pub name: String,
    pub t: f64,
    pub x: Vec<f64>,
    /// Model variables the trim changed, with their values there.
    pub vars: Vec<(String, f64)>,
    /// What it holds, in words (for the list).
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Var {
    pub name: String,
    pub expr: String,
    pub unit: String,
    pub note: String,
    /// Live tuning (0.2.8): a slider from `lo` to `hi` while the model runs.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub tune: bool,
    #[serde(skip_serializing_if = "is_zero")]
    pub lo: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub hi: f64,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

/// The solvers: (setting, what it is). One owner for the list (0.6.12).
pub const SOLVERS: &[(&str, &str)] = &[
    ("rk45", "Dormand–Prince 4(5), variable step"),
    ("stiff", "Rosenbrock 2(3), variable step, for stiff models"),
    ("rk4", "Runge–Kutta 4, fixed step"),
    ("heun", "Heun, fixed step"),
    ("euler", "Euler, fixed step"),
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SimSettings {
    pub start: f64,
    pub stop: f64,
    /// "rk45" (Dormand–Prince), "stiff" (Rosenbrock 2(3)), "rk4", "heun", "euler".
    pub solver: String,
    /// Fixed step for the fixed-step solvers.
    pub step: f64,
    /// Largest step for the variable-step solvers (0 = automatic: span / 500).
    pub max_step: f64,
    pub rtol: f64,
    pub atol: f64,
    /// Event resolution (0.7.9): switching functions are also checked inside each step at least
    /// this often, so a pulse at least this wide is found (0 = automatic: span / 2000).
    #[serde(skip_serializing_if = "is_zero")]
    pub event_res: f64,
    /// Log every signal, so any wire can be read after a run (the signal probe).
    pub log_all: bool,
    /// Pace the run against the clock (0.2.8): 1 = real time, 0.5 = half speed; 0 = as fast as
    /// possible.
    #[serde(skip_serializing_if = "is_zero")]
    pub pace: f64,
}

impl Default for SimSettings {
    fn default() -> Self {
        SimSettings { start: 0.0, stop: 10.0, solver: "rk45".into(), step: 0.01, max_step: 0.0, event_res: 0.0, rtol: 1e-6, atol: 1e-8, log_all: false, pace: 0.0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Diagram {
    pub blocks: Vec<Block>,
    pub wires: Vec<Wire>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Block {
    pub id: u32,
    pub kind: String,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// Inputs on the right and outputs on the left (for feedback paths).
    pub flip: bool,
    /// Parameter texts (expressions), by key; missing keys take the block's default.
    pub params: BTreeMap<String, String>,
    /// The inside of a subsystem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub: Option<Diagram>,
    /// A fill colour the user chose ("" = none): one of the names in `blocks::COLOURS`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub color: String,
    /// A subsystem's mask: its own parameters, picture text, help and typical ratings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mask: Option<Mask>,
}

/// A mask makes a subsystem a block of its own: parameters (set like any block's, stored in the
/// subsystem's `params`) that the blocks inside use by name.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mask {
    pub params: Vec<MaskParam>,
    /// Text drawn on the block ("" = the subsystem's name).
    pub icon: String,
    /// What the block is and how to use it: its ? card.
    pub help: String,
    /// Typical values, as for the motors.
    pub presets: Vec<MaskPreset>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MaskParam {
    /// The name the blocks inside use (R, Kt, ratio …).
    pub key: String,
    pub label: String,
    /// The default value (an expression in the model's variables and outer masks).
    pub def: String,
    pub unit: String,
    pub hint: String,
    /// When not empty: a choice, and the value is one of these (as text, not evaluated).
    pub choices: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MaskPreset {
    pub name: String,
    pub values: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wire {
    pub id: u32,
    /// (block id, output port index)
    pub from: (u32, usize),
    /// (block id, input port index)
    pub to: (u32, usize),
    /// Bend points the user placed; the router goes through them.
    pub pts: Vec<(f64, f64)>,
    /// The signal's name, shown on the wire and in scope legends ("" = none).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// An analysis point on the signal (0.2.3): "in" (a test signal is added), "out" (measured)
    /// or "open" (the loop is cut here for open-loop analysis); "" = none. Runs ignore it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub point: String,
    /// A physical connection (0.5.1): between physical ports (`from` and `to` are (block,
    /// physical port)), with no direction.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub phys: bool,
}

impl Diagram {
    pub fn block(&self, id: u32) -> Option<&Block> {
        self.blocks.iter().find(|b| b.id == id)
    }
}

impl Model {
    pub fn new() -> Model {
        Model { format: FORMAT, name: "Untitled".into(), next: 1, ..Default::default() }
    }

    pub fn id(&mut self) -> u32 {
        let i = self.next.max(1);
        self.next = i + 1;
        i
    }

    /// The diagram with this id: 0 is the top level, otherwise a subsystem block's id.
    pub fn diagram(&self, id: u32) -> Option<&Diagram> {
        if id == 0 {
            return Some(&self.root);
        }
        fn find(d: &Diagram, id: u32) -> Option<&Diagram> {
            for b in &d.blocks {
                if let Some(s) = &b.sub {
                    if b.id == id {
                        return Some(s);
                    }
                    if let Some(r) = find(s, id) {
                        return Some(r);
                    }
                }
            }
            None
        }
        find(&self.root, id)
    }

    pub fn diagram_mut(&mut self, id: u32) -> Option<&mut Diagram> {
        if id == 0 {
            return Some(&mut self.root);
        }
        fn find(d: &mut Diagram, id: u32) -> Option<&mut Diagram> {
            for b in &mut d.blocks {
                if b.id == id {
                    return b.sub.as_mut();
                }
                if let Some(s) = &mut b.sub {
                    if let Some(r) = find(s, id) {
                        return Some(r);
                    }
                }
            }
            None
        }
        find(&mut self.root, id)
    }

    /// The id of the diagram that holds this block or wire (0 = top level).
    pub fn parent_of(&self, id: u32) -> Option<u32> {
        fn find(d: &Diagram, me: u32, id: u32) -> Option<u32> {
            if d.blocks.iter().any(|b| b.id == id) || d.wires.iter().any(|w| w.id == id) {
                return Some(me);
            }
            d.blocks.iter().find_map(|b| b.sub.as_ref().and_then(|s| find(s, b.id, id)))
        }
        find(&self.root, 0, id)
    }

    /// The chain of subsystem names from the top to this diagram (for the breadcrumb).
    pub fn path_of(&self, id: u32) -> Vec<(u32, String)> {
        let mut out = vec![(0, self.name.clone())];
        let mut chain = Vec::new();
        let mut cur = id;
        while cur != 0 {
            let Some(p) = self.parent_of(cur) else { break };
            let name = self.diagram(p).and_then(|d| d.block(cur)).map(|b| b.name.clone()).unwrap_or_default();
            chain.push((cur, name));
            cur = p;
        }
        chain.reverse();
        out.extend(chain);
        out
    }

    pub fn block(&self, id: u32) -> Option<&Block> {
        self.diagram(self.parent_of(id)?)?.block(id)
    }

    pub fn block_mut(&mut self, id: u32) -> Option<&mut Block> {
        let p = self.parent_of(id)?;
        self.diagram_mut(p)?.blocks.iter_mut().find(|b| b.id == id)
    }

    /// All wires, in every diagram.
    pub fn wire_count(&self) -> usize {
        fn n(d: &Diagram) -> usize {
            d.wires.len() + d.blocks.iter().filter_map(|b| b.sub.as_ref()).map(n).sum::<usize>()
        }
        n(&self.root)
    }

    /// The largest id used anywhere (to repair `next` in damaged files).
    pub fn max_id(&self) -> u32 {
        fn walk(d: &Diagram) -> u32 {
            let b = d.blocks.iter().map(|b| b.id.max(b.sub.as_ref().map_or(0, walk))).max().unwrap_or(0);
            b.max(d.wires.iter().map(|w| w.id).max().unwrap_or(0))
        }
        walk(&self.root)
    }

    /// Every block name used in a diagram (for unique names).
    pub fn unique_name(&self, parent: u32, base: &str) -> String {
        let used: Vec<&str> = self.diagram(parent).map_or(vec![], |d| d.blocks.iter().map(|b| b.name.as_str()).collect());
        if !used.contains(&base) {
            return base.to_string();
        }
        let stem = base.trim_end_matches(|c: char| c.is_ascii_digit());
        (1..).map(|i| format!("{stem}{i}")).find(|n| !used.contains(&n.as_str())).unwrap()
    }
}

/// Read a `.dsim` file's text. Damaged or hostile files give an error, never a panic.
pub fn from_json(text: &str) -> Result<Model, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("This is not a Datum Sim model: {e}"))?;
    let v = migrate(v)?;
    let mut m: Model = serde_json::from_value(v).map_err(|e| format!("The model file is damaged: {e}"))?;
    repair(&mut m)?;
    Ok(m)
}

pub fn to_json(m: &Model) -> String {
    fn phys(d: &Diagram) -> bool {
        d.wires.iter().any(|w| w.phys) || d.blocks.iter().filter_map(|b| b.sub.as_ref()).any(phys)
    }
    let mut m2 = m.clone();
    m2.format = if phys(&m.root) { 3 } else { 2 };
    serde_json::to_string_pretty(&m2).unwrap_or_default()
}

/// Bring older formats up to date. Format 1 is the first; format 2 only adds masks, which
/// format 1 files do not have, so they need no change.
fn migrate(v: serde_json::Value) -> Result<serde_json::Value, String> {
    let f = v.get("format").and_then(|f| f.as_u64()).unwrap_or(1);
    if f > FORMAT as u64 {
        return Err(format!(
            "This model was saved by a newer Datum Sim (file format {f}). Update the app to open it."
        ));
    }
    if !v.is_object() {
        return Err("This is not a Datum Sim model.".into());
    }
    Ok(v)
}

/// Make a read model consistent: unique ids, wires between existing blocks, sane numbers.
fn repair(m: &mut Model) -> Result<(), String> {
    m.format = FORMAT;
    fn depth(d: &Diagram) -> usize {
        1 + d.blocks.iter().filter_map(|b| b.sub.as_ref()).map(depth).max().unwrap_or(0)
    }
    if depth(&m.root) > 64 {
        return Err("The model file is damaged: subsystems are nested too deeply.".into());
    }
    if m.max_id() > u32::MAX / 2 {
        return Err("The model file is damaged: its block ids are out of range.".into());
    }
    let mut seen = std::collections::HashSet::new();
    let mut next = m.max_id() + 1;
    let first = next;
    let wires0 = m.wire_count();
    fn fix(d: &mut Diagram, seen: &mut std::collections::HashSet<u32>, next: &mut u32) {
        // Before 0.6.12 the rotational backlash shared the kind "Backlash" with the signal block;
        // it is the one with physical wires or its own parameters (gap, k).
        let phys: std::collections::HashSet<u32> = d.wires.iter().filter(|w| w.phys).flat_map(|w| [w.from.0, w.to.0]).collect();
        for b in &mut d.blocks {
            if b.kind == "Backlash" && (phys.contains(&b.id) || b.params.contains_key("gap") || b.params.contains_key("k")) {
                b.kind = "RotBacklash".into();
            }
        }
        for b in &mut d.blocks {
            if b.id == 0 || !seen.insert(b.id) {
                b.id = *next;
                *next += 1;
                seen.insert(b.id);
            }
            if !(b.x.is_finite() && b.y.is_finite()) {
                b.x = 0.0;
                b.y = 0.0;
            }
            if !(b.w.is_finite() && b.w > 4.0 && b.w < 4000.0) || !(b.h.is_finite() && b.h > 4.0 && b.h < 4000.0) {
                let (w, h) = crate::blocks::size(&b.kind);
                b.w = w;
                b.h = h;
            }
            if let Some(s) = &mut b.sub {
                fix(s, seen, next);
            }
        }
        let ids: Vec<u32> = d.blocks.iter().map(|b| b.id).collect();
        let mut taken = std::collections::HashSet::new();
        d.wires.retain(|w| ids.contains(&w.from.0) && ids.contains(&w.to.0) && w.from.1 < 64 && w.to.1 < 64 && (w.phys || taken.insert(w.to)));
        d.wires.retain(|w| w.pts.iter().all(|p| p.0.is_finite() && p.1.is_finite()));
        for w in &mut d.wires {
            if w.id == 0 || !seen.insert(w.id) {
                w.id = *next;
                *next += 1;
                seen.insert(w.id);
            }
        }
    }
    fix(&mut m.root, &mut seen, &mut next);
    m.next = next.max(m.next);
    let mut notes = vec![];
    if next > first {
        notes.push(format!("{} block(s) or wire(s) with a missing or repeated id were given new ids", next - first));
    }
    let lost = wires0.saturating_sub(m.wire_count());
    if lost > 0 {
        notes.push(format!("{lost} wire(s) that led nowhere, or into an input already wired, were dropped"));
    }
    let s = &mut m.sim;
    let d = SimSettings::default();
    if !(s.start.is_finite() && s.stop.is_finite() && s.stop > s.start) {
        notes.push(format!("the run times ({} to {} s) were not valid and are now {} to {} s", s.start, s.stop, d.start, d.stop));
        s.start = d.start;
        s.stop = d.stop;
    }
    for (name, v, dv) in [("step", &mut s.step, d.step), ("relative tolerance", &mut s.rtol, d.rtol), ("absolute tolerance", &mut s.atol, d.atol)] {
        if !(v.is_finite() && *v > 0.0) {
            notes.push(format!("the {name} ({v}) was not valid and is now {dv}"));
            *v = dv;
        }
    }
    if !(s.max_step.is_finite() && s.max_step >= 0.0) {
        notes.push(format!("the largest step ({}) was not valid and is now none", s.max_step));
        s.max_step = 0.0;
    }
    m.repaired = notes;
    Ok(())
}
