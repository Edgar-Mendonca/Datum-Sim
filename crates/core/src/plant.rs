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
