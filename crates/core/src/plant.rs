//! Plant snapshots (`.dplant`, 0.9.13): what a P&ID says about its control loops, written by
//! Datum Schema and read here. The format is `docs/exchange/dplant.md`; the test files are in
//! `docs/exchange/fixtures`. A snapshot holds only what the drawing says: anything not known is
//! null or absent, never a guess. Reading is strict: unknown fields, a wrong hash, repeated ids or
//! an impossible range are refused, so a bad snapshot never becomes a model.

use crate::bundle::sha256_hex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

pub const FORMAT: &str = "datum-plant";
pub const VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Plant {
    pub format: String,
    pub version: u32,
    pub source: Source,
    /// SHA-256 of the snapshot's canonical form without this field (see `canonical`).
    pub hash: String,
    pub loops: Vec<Loop>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// The app that wrote it, e.g. "Datum Schema".
    pub app: String,
    pub app_version: String,
    /// The project's own id: the same for every snapshot of the same plant.
    pub project_uid: String,
    #[serde(default)]
    pub project_name: String,
    /// The project's revision when the snapshot was written (higher is newer).
    pub revision: u64,
    /// When it was written (RFC 3339, UTC).
    pub written: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Measured {
    Flow,
    Level,
    Pressure,
    Temperature,
    Other,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Loop {
    /// The loop's id in the source: stable while the loop exists.
    pub uid: String,
    /// The loop as people name it: "L-0101", "730-L-0101".
    pub key: String,
    pub measured: Measured,
    pub instruments: Vec<Instrument>,
    /// The controller's action, if the drawing or its data say it.
    #[serde(default)]
    pub action: Option<Action>,
    #[serde(default)]
    pub valve: Option<Valve>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// The output rises as the measurement rises.
    Direct,
    /// The output falls as the measurement rises.
    Reverse,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Transmitter,
    Controller,
    FinalElement,
    Indicator,
    Switch,
    Other,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum From {
    Drawing,
    Datasheet,
    User,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Instrument {
    pub uid: String,
    pub tag: String,
    /// The ISA letters as read from the tag: "LT", "LIC", "LV".
    pub letters: String,
    pub role: Role,
    #[serde(default)]
    pub range: Option<Range>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Range {
    pub lo: f64,
    pub hi: f64,
    /// A unit Datum Sim reads ("m", "kPa", "m³/h", "°C", "%").
    pub unit: String,
    /// What the value is measured against: "gauge" or "absolute" for pressure; "mass",
    /// "volumetric" or "standard" for flow. Null when it does not apply or is not known.
    #[serde(default)]
    pub basis: Option<String>,
    pub from: From,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Valve {
    #[serde(default)]
    pub fail: Option<Fail>,
    /// Where the valve sits against the measured vessel, for level loops.
    #[serde(default)]
    pub position: Option<Position>,
    pub from: From,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Fail {
    Open,
    Closed,
    Last,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Position {
    Inlet,
    Outlet,
}

/// The canonical form the hash is taken of: compact JSON with every object's keys sorted, the
/// top-level "hash" left out, strings and numbers written as serde_json writes them.
pub fn canonical(v: &Value) -> String {
    fn put(v: &Value, top: bool, s: &mut String) {
        match v {
            Value::Object(m) => {
                let mut keys: Vec<&String> = m.keys().filter(|k| !(top && k.as_str() == "hash")).collect();
                keys.sort();
                s.push('{');
                for (i, k) in keys.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    s.push_str(&serde_json::to_string(k).unwrap_or_default());
                    s.push(':');
                    put(&m[*k], false, s);
                }
                s.push('}');
            }
            Value::Array(a) => {
                s.push('[');
                for (i, x) in a.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    put(x, false, s);
                }
                s.push(']');
            }
            _ => s.push_str(&v.to_string()),
        }
    }
    let mut s = String::new();
    put(v, true, &mut s);
    s
}

/// The hash a snapshot's contents give.
pub fn hash_of(v: &Value) -> String {
    sha256_hex(canonical(v).as_bytes())
}

/// Read and check a snapshot. Every problem is listed, not just the first.
pub fn read(text: &str) -> Result<Plant, Vec<String>> {
    let v: Value = serde_json::from_str(text).map_err(|e| vec![format!("This is not a plant snapshot: {e}.")])?;
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(vec![format!("This is not a plant snapshot: its \"format\" is not \"{FORMAT}\".")]);
    }
    let ver = v.get("version").and_then(Value::as_u64).unwrap_or(0);
    if ver != VERSION as u64 {
        return Err(vec![format!("This snapshot is version {ver}; this Datum Sim reads version {VERSION}. Update Datum Sim, or write the snapshot again from the same version of Datum Schema.")]);
    }
    let p: Plant = serde_json::from_value(v.clone()).map_err(|e| vec![format!("The snapshot does not follow the format: {e}.")])?;
    let mut bad = vec![];
    let got = hash_of(&v);
    if p.hash != got {
        bad.push(format!("The snapshot's hash does not match its contents (written {}, contents give {got}): it was changed after it was written, or cut short.", p.hash));
    }
    for (what, s) in [("the project id", &p.source.project_uid), ("the writing app", &p.source.app)] {
        if s.trim().is_empty() {
            bad.push(format!("The snapshot has no {what}."));
        }
    }
    let mut uids = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for l in &p.loops {
        if l.uid.trim().is_empty() || !uids.insert(l.uid.clone()) {
            bad.push(format!("Loop {}: its id is empty or used twice.", l.key));
        }
        if l.key.trim().is_empty() || !keys.insert(l.key.clone()) {
            bad.push(format!("A loop's name is empty or used twice ('{}').", l.key));
        }
        if l.instruments.is_empty() {
            bad.push(format!("Loop {} has no instruments.", l.key));
        }
        for i in &l.instruments {
            if i.uid.trim().is_empty() || !uids.insert(i.uid.clone()) {
                bad.push(format!("Loop {}: the id of {} is empty or used twice.", l.key, i.tag));
            }
            if i.tag.trim().is_empty() {
                bad.push(format!("Loop {}: an instrument has no tag.", l.key));
            }
            if let Some(r) = &i.range {
                if !(r.lo.is_finite() && r.hi.is_finite() && r.lo < r.hi) {
                    bad.push(format!("{}: the range {} to {} is not a range.", i.tag, r.lo, r.hi));
                }
                if r.unit != "%" && crate::units::dim(&r.unit).is_none() {
                    bad.push(format!("{}: the unit '{}' is not one Datum Sim reads.", i.tag, r.unit));
                }
                if let Some(b) = &r.basis {
                    if !["gauge", "absolute", "mass", "volumetric", "standard"].contains(&b.as_str()) {
                        bad.push(format!("{}: the basis '{b}' is not one of gauge, absolute, mass, volumetric, standard.", i.tag));
                    }
                }
            }
        }
        if l.instruments.iter().filter(|i| i.role == Role::Controller).count() > 1 {
            bad.push(format!("Loop {} has more than one controller: split it into loops in Datum Schema.", l.key));
        }
    }
    if bad.is_empty() { Ok(p) } else { Err(bad) }
}

impl Loop {
    pub fn of(&self, r: Role) -> Option<&Instrument> {
        self.instruments.iter().find(|i| i.role == r)
    }
    /// What the drawing does not say and a model needs, in words.
    pub fn unknown(&self) -> Vec<String> {
        let mut u = vec![];
        for (r, w) in [(Role::Transmitter, "the transmitter"), (Role::Controller, "the controller"), (Role::FinalElement, "the final element (valve)")] {
            if self.of(r).is_none() {
                u.push(format!("{w} is not on the drawing"));
            }
        }
        if self.action.is_none() {
            u.push("the controller's action (direct or reverse)".into());
        }
        if self.of(Role::Transmitter).is_some_and(|t| t.range.is_none()) {
            u.push("the transmitter's range".into());
        }
        if self.measured == Measured::Level && self.valve.as_ref().and_then(|v| v.position).is_none() {
            u.push("whether the valve is on the inlet or the outlet".into());
        }
        u
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn fixture(n: &str) -> String {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/exchange/fixtures").join(n)).unwrap()
    }

    /// The shared test files (docs/exchange/fixtures): the good ones read with what is known and
    /// unknown, the bad ones are refused with the reason. Datum Schema checks its writer against
    /// the same files.
    #[test]
    fn the_shared_files_read_as_described() {
        let p = read(&fixture("flow-loop.dplant")).unwrap();
        assert_eq!(p.loops[0].key, "FIC-101");
        assert!(p.loops[0].unknown().is_empty(), "{:?}", p.loops[0].unknown());
        let p = read(&fixture("level-prefixed.dplant")).unwrap();
        let l = &p.loops[0];
        assert_eq!((l.key.as_str(), l.of(Role::Transmitter).unwrap().tag.as_str(), l.of(Role::Controller).unwrap().letters.as_str()), ("730-L-0101", "730-LT-0101", "LIC"));
        assert_eq!(l.valve.as_ref().unwrap().position, Some(Position::Outlet));
        assert_eq!(p.loops[1].key, "740-L-0101");
        let p = read(&fixture("unknowns.dplant")).unwrap();
        let u = p.loops[0].unknown();
        assert!(u.iter().any(|x| x.contains("action")) && u.iter().any(|x| x.contains("inlet or the outlet")) && u.iter().any(|x| x.contains("transmitter's range")) && u.iter().any(|x| x.contains("final element")), "{u:?}");
        for (f, why) in [("bad-hash.dplant", "hash does not match"), ("bad-field.dplant", "unknown field `gain`"), ("bad-ids.dplant", "used twice"), ("bad-range.dplant", "is not a range")] {
            let e = read(&fixture(f)).unwrap_err().join(" ");
            assert!(e.contains(why), "{f}: {e}");
        }
        // The hash does not depend on key order or spacing.
        let v: Value = serde_json::from_str(&fixture("flow-loop.dplant")).unwrap();
        let mut s = serde_json::to_string(&v).unwrap();
        s = s.replacen("{", "{ ", 1);
        assert_eq!(hash_of(&serde_json::from_str(&s).unwrap()), hash_of(&v));
    }
}

/// The plant loop a model was drafted from (0.9.14), kept in the model: which snapshot, and the
/// values Sim assumed because the plant did not give them.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Link {
    pub project_uid: String,
    pub project_name: String,
    pub revision: u64,
    pub hash: String,
    pub loop_uid: String,
    pub key: String,
    /// (variable, value as drafted, why): reported while the variable still has that value.
    pub assumed: Vec<(String, String, String)>,
}

/// A draft model of one loop: set point, error, action, PID, valve, process, transmitter, and a
/// trend. The dynamics are typical values, each listed as assumed. The controller's action and the
/// valve's side come from the plant: an unknown action leaves the variable `Act` empty, so the
/// draft cannot run until it is set. Returns the model and notes for the user.
pub fn draft(p: &Plant, key: &str) -> Result<(crate::model::Model, Vec<String>), String> {
    use serde_json::json;
    let l = p.loops.iter().find(|l| l.key == key).ok_or_else(|| format!("The snapshot has no loop {key}."))?;
    let tag = |r: Role, none: &str| l.of(r).map(|i| i.tag.clone()).unwrap_or_else(|| none.to_string());
    let (ctrl, tx, fe) = (tag(Role::Controller, "Controller (not on the P&ID)"), tag(Role::Transmitter, "Transmitter (not on the P&ID)"), tag(Role::FinalElement, "Valve (not on the P&ID)"));
    let level = l.measured == Measured::Level;
    let what = match l.measured {
        Measured::Level => "level",
        Measured::Pressure => "pressure",
        Measured::Temperature => "temperature",
        Measured::Flow => "flow",
        Measured::Other => "this kind of loop",
    };
    // Typical dynamics: (process gain, time constant s, Kp, Ti s, stop s).
    let (kproc, tau, kc, ti, stop) = match l.measured {
        Measured::Level => (0.02, 0.0, 2.0, 300.0, 1200),
        Measured::Pressure => (1.0, 5.0, 1.0, 10.0, 120),
        Measured::Temperature => (1.0, 120.0, 2.0, 240.0, 1200),
        _ => (1.0, 3.0, 0.5, 3.0, 120),
    };
    let typical = format!("typical for {what}: not from the plant");
    let mut notes = vec![];
    let mut assumed: Vec<(String, String, String)> = vec![];
    let mut var = |name: &str, expr: String, unit: &str, note: &str, guess: bool| {
        if guess {
            assumed.push((name.to_string(), expr.clone(), note.to_string()));
        }
        json!({ "name": name, "expr": expr, "unit": unit, "note": note })
    };
    let position = l.valve.as_ref().and_then(|v| v.position);
    let act = match l.action {
        Some(Action::Reverse) => "1".to_string(),
        Some(Action::Direct) => "-1".to_string(),
        None => {
            notes.push("The controller's action (direct or reverse) is not on the P&ID: set Act to 1 (reverse) or −1 (direct) before running.".into());
            String::new()
        }
    };
    if level {
        match (position, l.action) {
            (Some(Position::Outlet), Some(Action::Reverse)) => notes.push("The P&ID gives an outlet valve with reverse action: opening the valve lowers the level, so this loop would run away. Check the action in Datum Schema.".into()),
            (Some(Position::Inlet), Some(Action::Direct)) => notes.push("The P&ID gives an inlet valve with direct action: opening the valve raises the level, so this loop would run away. Check the action in Datum Schema.".into()),
            (None, _) => notes.push("Whether the valve is on the inlet or the outlet is not on the P&ID: the draft assumes the inlet.".into()),
            _ => {}
        }
    }
    let outlet = level && position == Some(Position::Outlet);
    let act_note = if l.action.is_some() { "controller action from the P&ID: 1 reverse, −1 direct" } else { "controller action, not on the P&ID: set 1 (reverse) or −1 (direct)" };
    let mut vars = vec![
        var("Act", act, "", act_note, false),
        var("Kp", kc.to_string(), "", &format!("controller gain, {typical}"), true),
        var("Ti", ti.to_string(), "s", &format!("integral time, {typical}"), true),
        var("Kproc", kproc.to_string(), if level { "1/s" } else { "" }, &format!("process gain, {typical}"), true),
        var("Tvalve", "2".into(), "s", &format!("valve stroke lag, {typical}"), true),
        var("Tmeas", "1".into(), "s", &format!("transmitter lag, {typical}"), true),
        var("SP", "60".into(), "%", "set point step to, in % of the transmitter's range", false),
    ];
    if !level {
        vars.insert(4, var("Tproc", tau.to_string(), "s", &format!("process time constant, {typical}"), true));
    }
    if level {
        vars.push(var("Qother", "50".into(), "%", &format!("the {} flow, as % of the valve's flow, {typical}", if outlet { "inlet" } else { "outlet" }), true));
    }
    if let Some(r) = l.of(Role::Transmitter).and_then(|t| t.range.as_ref()) {
        notes.push(format!("{} reads {} to {} {}{}: the draft works in % of that range.", tx, crate::checks::num(r.lo), crate::checks::num(r.hi), r.unit, r.basis.as_ref().map(|b| format!(" ({b})")).unwrap_or_default()));
    }
    if let Some(f) = l.valve.as_ref().and_then(|v| v.fail) {
        notes.push(format!("The valve fails {}.", match f { Fail::Open => "open", Fail::Closed => "closed", Fail::Last => "in its last position" }));
    }
    let process = if level {
        json!({ "id": 5, "kind": "Integrator", "name": "Process", "x": 730, "y": 80, "w": 60, "h": 40, "params": { "ic": "50", "lower": "0", "upper": "100" } })
    } else {
        json!({ "id": 5, "kind": "TransferFcn", "name": "Process", "x": 560, "y": 78, "w": 90, "h": 44, "params": { "num": "[Kproc]", "den": "[Tproc 1]" } })
    };
    let mut blocks = vec![
        json!({ "id": 1, "kind": "Step", "name": "Set point", "x": 20, "y": 80, "w": 60, "h": 40, "params": { "time": "5", "initial": "50", "final": "SP" } }),
        json!({ "id": 2, "kind": "Sum", "name": "Error", "x": 130, "y": 82, "w": 36, "h": 36, "params": { "signs": "+-" } }),
        json!({ "id": 20, "kind": "Gain", "name": "Action", "x": 195, "y": 80, "w": 50, "h": 40, "params": { "k": "Act" } }),
        json!({ "id": 3, "kind": "PID", "name": ctrl, "x": 290, "y": 78, "w": 90, "h": 44, "params": { "P": "Kp", "I": "Kp/Ti", "D": "0", "upper": "100", "lower": "0", "ic": "50" } }),
        json!({ "id": 4, "kind": "TransferFcn", "name": fe, "x": 420, "y": 78, "w": 90, "h": 44, "params": { "num": "[1]", "den": "[Tvalve 1]" } }),
        process,
        json!({ "id": 6, "kind": "TransferFcn", "name": tx, "x": if level { 710 } else { 560 }, "y": 190, "w": 90, "h": 44, "flip": true, "params": { "num": "[1]", "den": "[Tmeas 1]" } }),
        json!({ "id": 7, "kind": "Scope", "name": "Trend", "x": if level { 880 } else { 720 }, "y": 40, "w": 50, "h": 50, "params": { "n": "3" } }),
    ];
    let mut wires = vec![
        json!({ "id": 9, "from": [1, 0], "to": [2, 0], "pts": [], "name": "SP" }),
        json!({ "id": 10, "from": [2, 0], "to": [20, 0], "pts": [] }),
        json!({ "id": 21, "from": [20, 0], "to": [3, 0], "pts": [] }),
        json!({ "id": 11, "from": [3, 0], "to": [4, 0], "pts": [], "name": "OP" }),
        json!({ "id": 13, "from": [5, 0], "to": [6, 0], "pts": [] }),
        json!({ "id": 14, "from": [6, 0], "to": [2, 1], "pts": [], "name": "PV" }),
        json!({ "id": 15, "from": [6, 0], "to": [7, 0], "pts": [] }),
        json!({ "id": 16, "from": [1, 0], "to": [7, 1], "pts": [] }),
        json!({ "id": 17, "from": [3, 0], "to": [7, 2], "pts": [] }),
    ];
    if level {
        // The vessel: Kproc × (inflow − outflow), integrated; the valve is one of the two.
        blocks.push(json!({ "id": 18, "kind": "Sum", "name": "In − out", "x": 560, "y": 82, "w": 36, "h": 36, "params": { "signs": if outlet { "-+" } else { "+-" } } }));
        blocks.push(json!({ "id": 8, "kind": "Gain", "name": "Kproc", "x": 640, "y": 80, "w": 50, "h": 40, "params": { "k": "Kproc" } }));
        blocks.push(json!({ "id": 19, "kind": "Constant", "name": if outlet { "Inflow" } else { "Outflow" }, "x": 440, "y": 170, "w": 60, "h": 40, "params": { "value": "Qother" } }));
        wires.push(json!({ "id": 12, "from": [4, 0], "to": [18, 0], "pts": [] }));
        wires.push(json!({ "id": 22, "from": [19, 0], "to": [18, 1], "pts": [] }));
        wires.push(json!({ "id": 23, "from": [18, 0], "to": [8, 0], "pts": [] }));
        wires.push(json!({ "id": 24, "from": [8, 0], "to": [5, 0], "pts": [] }));
    } else {
        wires.push(json!({ "id": 12, "from": [4, 0], "to": [5, 0], "pts": [] }));
    }
    let tags: Vec<&str> = l.instruments.iter().map(|i| i.tag.as_str()).collect();
    let mut all = vec![format!("A draft of loop {} from {} (revision {}): {}.", l.key, if p.source.project_name.is_empty() { &p.source.project_uid } else { &p.source.project_name }, p.source.revision, tags.join(", "))];
    all.extend(notes.iter().cloned());
    all.push(format!("Kp, Ti, Kproc and the lags are assumed ({typical}): Model Check lists each until you change it."));
    let m = json!({
        "format": 2,
        "name": format!("{} (draft)", l.key),
        "notes": all.join(" "),
        "vars": vars,
        "sim": { "start": 0, "stop": stop, "solver": "rk45", "step": 0.01, "max_step": 0, "rtol": 1e-6, "atol": 1e-8, "log_all": false },
        "root": { "blocks": blocks, "wires": wires },
        "next": 25,
    });
    let mut m: crate::model::Model = serde_json::from_value(m).map_err(|e| format!("The draft could not be built: {e}"))?;
    m.plant = Some(Link { project_uid: p.source.project_uid.clone(), project_name: p.source.project_name.clone(), revision: p.source.revision, hash: p.hash.clone(), loop_uid: l.uid.clone(), key: l.key.clone(), assumed });
    Ok((m, all))
}

/// What a drafted model still assumes, for Check: each assumed variable whose value is unchanged.
pub fn still_assumed(m: &crate::model::Model) -> Vec<String> {
    let Some(k) = &m.plant else { return vec![] };
    k.assumed.iter().filter(|(n, e, _)| m.vars.iter().any(|v| &v.name == n && v.expr.trim() == e)).map(|(n, e, w)| format!("{n} = {e} is assumed ({w})")).collect()
}

#[cfg(test)]
mod draft_tests {
    use super::*;
    use std::collections::BTreeMap;

    fn plant(n: &str) -> Plant {
        read(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/exchange/fixtures").join(n)).unwrap()).unwrap()
    }

    /// The final measurement of a draft, run to its stop time.
    fn settle(m: &crate::model::Model) -> f64 {
        let r = crate::compile::simulate(m, None, &BTreeMap::new()).unwrap();
        let c = r.chans.iter().position(|c| c.name.contains("PV")).unwrap_or_else(|| panic!("{:?}", r.chans.iter().map(|c| &c.name).collect::<Vec<_>>()));
        *r.y[c].last().unwrap()
    }

    /// Drafts settle at their set point whichever side the valve is on and whichever way the
    /// controller acts, because the signs come from the plant; the plant's tags name the blocks; a
    /// contradictory action is pointed out; an unknown action holds the run until it is set; and
    /// the values Sim assumed are reported until changed.
    #[test]
    fn drafts_follow_the_plant() {
        let (m, _) = draft(&plant("flow-loop.dplant"), "FIC-101").unwrap();
        assert!(m.root.blocks.iter().any(|b| b.name == "FIC-101") && m.root.blocks.iter().any(|b| b.name == "FV-101"));
        assert!((settle(&m) - 60.0).abs() < 0.5, "flow {}", settle(&m));
        let p = plant("level-prefixed.dplant");
        for key in ["730-L-0101", "740-L-0101"] {
            let (m, notes) = draft(&p, key).unwrap();
            assert!(!notes.iter().any(|n| n.contains("run away")), "{notes:?}");
            assert!((settle(&m) - 60.0).abs() < 0.5, "{key}: {}", settle(&m));
            assert_eq!(m.plant.as_ref().unwrap().project_uid, "prj-7c1e2a90");
        }
        // The outlet valve with reverse action would run away: said, not hidden.
        let mut q = p.clone();
        q.loops[0].action = Some(Action::Reverse);
        let (_, notes) = draft(&q, "730-L-0101").unwrap();
        assert!(notes.iter().any(|n| n.contains("outlet valve with reverse action")), "{notes:?}");
        // Unknown action: the draft opens, but cannot run until Act is set.
        let (mut m, notes) = draft(&plant("unknowns.dplant"), "LIC-201").unwrap();
        assert!(notes.iter().any(|n| n.contains("set Act")) && notes.iter().any(|n| n.contains("assumes the inlet")), "{notes:?}");
        let e = crate::compile::compile(&m, None, &BTreeMap::new()).err().unwrap();
        assert!(e.iter().any(|i| i.msg.contains("Variable Act has no value yet")), "{e:?}");
        m.vars.iter_mut().find(|v| v.name == "Act").unwrap().expr = "1".into();
        assert!((settle(&m) - 60.0).abs() < 0.5);
        // Assumed values are listed until changed.
        let w = still_assumed(&m);
        assert!(w.iter().any(|x| x.starts_with("Kp = 2 is assumed")), "{w:?}");
        m.vars.iter_mut().find(|v| v.name == "Kp").unwrap().expr = "3".into();
        assert!(!still_assumed(&m).iter().any(|x| x.starts_with("Kp =")));
        // Saved and read back, the link stays.
        let back: crate::model::Model = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(back.plant, m.plant);
    }
}

