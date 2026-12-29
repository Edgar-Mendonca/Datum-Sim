//! Proposals back to Datum Schema (`.dproposal`, 0.9.16): values a drafted loop arrived at in Sim
//! (the controller's tuning, an action the P&ID did not give), each tied to the Schema object it
//! is about and to the snapshot the draft came from. Schema shows a proposal for review and never
//! applies it by itself; a proposal made from an older snapshot is stale. The format is
//! `docs/exchange/dproposal.md`; the hash is the plant snapshot's canonical form (`plant::canonical`).

use crate::model::Model;
use crate::plant::{hash_of, Role};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const FORMAT: &str = "datum-proposal";
pub const VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    pub format: String,
    pub version: u32,
    pub hash: String,
    pub source: Source,
    /// The snapshot the draft was made from: a proposal is stale against any other.
    pub plant: PlantRef,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub app: String,
    pub app_version: String,
    pub written: String,
    /// The model's name, for the reviewer.
    pub model: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PlantRef {
    pub project_uid: String,
    pub revision: u64,
    pub hash: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub loop_uid: String,
    pub key: String,
    /// The Schema object the values are about (the controller), and its tag when proposed.
    pub target_uid: String,
    pub tag: String,
    /// "tuning" (values Kp, Ti) or "action" (value Act: 1 reverse, −1 direct).
    pub kind: String,
    pub values: Vec<Val>,
    /// Why, in words, including what the values rest on.
    pub basis: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Val {
    pub name: String,
    pub value: f64,
    pub unit: String,
}

/// The model's variables as numbers (scalars only), in file order.
fn values(m: &Model) -> std::collections::BTreeMap<String, f64> {
    let mut env: std::collections::BTreeMap<String, crate::expr::Mat> = Default::default();
    for v in &m.vars {
        if let Ok(x) = crate::expr::eval(&v.expr, &|n| env.get(n).cloned()) {
            env.insert(v.name.trim().to_string(), x);
        }
    }
    env.into_iter().filter_map(|(k, v)| v.s().ok().map(|x| (k, x))).collect()
}

/// A proposal from a drafted model: the controller's tuning, and the action if the P&ID did not
/// give it and the model sets it. `written` is the time to record (RFC 3339, UTC).
pub fn of(m: &Model, written: &str) -> Result<Proposal, String> {
    let k = m.plant.as_ref().ok_or("This model was not drafted from a plant snapshot, so there is nothing in Datum Schema to propose to.")?;
    let seen = k.seen.as_ref().ok_or("The draft does not record its loop (it was made before 0.9.15): draft it again from the snapshot.")?;
    let ctrl = seen.of(Role::Controller).ok_or("The loop has no controller on the P&ID, so there is no object to propose values for.")?;
    let v = values(m);
    let num = |n: &str| v.get(n).copied().ok_or_else(|| format!("The variable {n} has no single value."));
    if seen.action.is_none() && !v.contains_key("Act") {
        return Err("The variable Act has no single value: set the controller's action (1 reverse, −1 direct) before proposing.".into());
    }
    let assumed: Vec<String> = crate::plant::still_assumed(m).into_iter().filter_map(|s| s.split(" = ").next().map(str::to_string)).filter(|n| !["Kp", "Ti"].contains(&n.as_str())).collect();
    let rests = if assumed.is_empty() { "Every process value was set from the plant.".to_string() } else { format!("The process values {} are still the draft's typical values, not the plant's.", assumed.join(", ")) };
    let mut items = vec![Item {
        loop_uid: k.loop_uid.clone(),
        key: k.key.clone(),
        target_uid: ctrl.uid.clone(),
        tag: ctrl.tag.clone(),
        kind: "tuning".into(),
        values: vec![Val { name: "Kp".into(), value: num("Kp")?, unit: String::new() }, Val { name: "Ti".into(), value: num("Ti")?, unit: "s".into() }],
        basis: format!("PI tuning from the Datum Sim model '{}'. {rests}", m.name),
    }];
    if seen.action.is_none() {
        if let Some(a) = v.get("Act").filter(|a| **a == 1.0 || **a == -1.0) {
            items.push(Item {
                loop_uid: k.loop_uid.clone(),
                key: k.key.clone(),
                target_uid: ctrl.uid.clone(),
                tag: ctrl.tag.clone(),
                kind: "action".into(),
                values: vec![Val { name: "Act".into(), value: *a, unit: String::new() }],
                basis: format!("The P&ID does not give the controller's action; the model runs it {} (Act = {}).", if *a > 0.0 { "reverse" } else { "direct" }, a),
            });
        }
    }
    let mut p = Proposal {
        format: FORMAT.into(),
        version: VERSION,
        hash: String::new(),
        source: Source { app: "Datum Sim".into(), app_version: env!("CARGO_PKG_VERSION").into(), written: written.into(), model: m.name.clone() },
        plant: PlantRef { project_uid: k.project_uid.clone(), revision: k.revision, hash: k.hash.clone() },
        items,
    };
    p.hash = hash_of(&serde_json::to_value(&p).map_err(|e| e.to_string())?);
    Ok(p)
}

/// Now, as RFC 3339 in UTC ("2026-12-29T12:00:00Z").
pub fn utc_now() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let (days, rem) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    // Days since 1970-01-01 to a civil date (H. Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// Read and check a proposal, as Datum Schema must: the format, the hash, and no unknown fields.
pub fn read(text: &str) -> Result<Proposal, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("This is not a proposal: {e}."))?;
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) || v.get("version").and_then(Value::as_u64) != Some(VERSION as u64) {
        return Err(format!("This is not a version {VERSION} proposal."));
    }
    let p: Proposal = serde_json::from_value(v.clone()).map_err(|e| format!("The proposal does not follow the format: {e}."))?;
    if p.hash != hash_of(&v) {
        return Err("The proposal's hash does not match its contents: it was changed after it was written.".into());
    }
    Ok(p)
}

/// Whether a proposal still applies to a snapshot: the same project and the same snapshot.
pub fn stale(p: &Proposal, plant: &crate::plant::Plant) -> Option<String> {
    if p.plant.project_uid != plant.source.project_uid {
        Some("It is for another plant.".into())
    } else if p.plant.hash != plant.hash {
        Some(format!("It was made from revision {}; the plant is now at revision {}. Draft the loop again from the new snapshot, or review it knowing the plant changed.", p.plant.revision, plant.source.revision))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(n: &str) -> String {
        std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/exchange/fixtures").join(n)).unwrap()
    }

    /// A tuned draft proposes its Kp and Ti for the controller's object, says which process
    /// values are still assumed, and proposes the action the P&ID lacked; the proposal reads
    /// back, a changed one is refused, and it is stale against a later snapshot. The shared file
    /// `tuning.dproposal` reads.
    #[test]
    fn proposals_go_back_for_review() {
        let p = crate::plant::read(&fixture("unknowns.dplant")).unwrap();
        let (mut m, _) = crate::plant::draft(&p, "LIC-201").unwrap();
        m.vars.iter_mut().find(|v| v.name == "Act").unwrap().expr = "-1".into();
        m.vars.iter_mut().find(|v| v.name == "Kp").unwrap().expr = "2*1.5".into();
        m.vars.iter_mut().find(|v| v.name == "Kproc").unwrap().expr = "0.03".into();
        let pr = of(&m, "2026-12-29T12:00:00Z").unwrap();
        assert_eq!(pr.items.len(), 2);
        let t = &pr.items[0];
        assert_eq!((t.target_uid.as_str(), t.tag.as_str(), t.kind.as_str()), ("ob-42", "LIC-201", "tuning"));
        assert_eq!((t.values[0].value, t.values[1].value), (3.0, 300.0));
        assert!(t.basis.contains("Tvalve") && !t.basis.contains("Kproc"), "{}", t.basis);
        assert_eq!((pr.items[1].kind.as_str(), pr.items[1].values[0].value), ("action", -1.0));
        let text = serde_json::to_string_pretty(&pr).unwrap();
        assert_eq!(read(&text).unwrap(), pr);
        assert!(read(&text.replace("\"value\": 3.0", "\"value\": 4.0")).unwrap_err().contains("hash"));
        assert!(stale(&pr, &p).is_none());
        let mut later = p.clone();
        later.source.revision = 4;
        later.hash = hash_of(&serde_json::to_value(&later).unwrap());
        assert!(stale(&pr, &later).unwrap().contains("revision 3"));
        // A model not drafted from a plant has nothing to propose to.
        assert!(of(&crate::examples::get("msd").unwrap(), "x").is_err());
        let t = utc_now();
        assert!(t.len() == 20 && t.starts_with("20") && t.ends_with('Z') && &t[10..11] == "T", "{t}");
        let f = read(&fixture("tuning.dproposal")).unwrap();
        assert_eq!(f.items[0].tag, "730-LIC-0101");
    }
}
