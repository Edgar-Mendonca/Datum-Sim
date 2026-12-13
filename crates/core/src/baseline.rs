//! Baselines (0.8.3): a study's runs saved as the reference, and later runs compared with them
//! within stated tolerances. The policy (tolerances, how much event times may shift, alignment and
//! interpolation) is saved with the baseline, so a comparison always means what it meant when
//! the baseline was made.
//!
//! The folder holds `baseline.json` (the policy and what was saved) and one CSV per case (time
//! first, full precision, the columns in the order `baseline.json` names them).

use crate::checks::{num, CheckResult};
use crate::compile::Results;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// How a run is compared with its baseline. At each baseline point the run's value (linear
/// between its own points) must lie within the baseline's values over [t − shift, t + shift],
/// widened by abs + rel·|y| + range·(the signal's range in the baseline).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Policy {
    pub abs: f64,
    pub rel: f64,
    pub range: f64,
    /// How far (s) an event may move: the envelope is the baseline's min and max over ± shift.
    pub shift: f64,
    /// Per signal: its own {abs, rel, range, shift}, for the ones given.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub signals: BTreeMap<String, Tol>,
    /// Stated for the record: "baseline points" and "linear".
    pub align: String,
    pub interpolate: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Tol {
    pub abs: Option<f64>,
    pub rel: Option<f64>,
    pub range: Option<f64>,
    pub shift: Option<f64>,
}

impl Default for Policy {
    fn default() -> Self {
        Policy { abs: 0.0, rel: 1e-3, range: 1e-3, shift: 0.0, signals: BTreeMap::new(), align: "baseline points".into(), interpolate: "linear".into() }
    }
}

impl Policy {
    pub fn validate(&self) -> Result<(), String> {
        let bad = |x: f64| !(x.is_finite() && x >= 0.0);
        let mut all = vec![("", self.abs), ("", self.rel), ("", self.range), ("", self.shift)];
        for (n, t) in &self.signals {
            for x in [t.abs, t.rel, t.range, t.shift].into_iter().flatten() {
                all.push((n, x));
            }
        }
        if let Some((n, _)) = all.iter().find(|(_, x)| bad(*x)) {
            return Err(format!("The comparison's tolerances{} must be zero or positive numbers.", if n.is_empty() { String::new() } else { format!(" for '{n}'") }));
        }
        if !matches!(self.align.as_str(), "" | "baseline points") || !matches!(self.interpolate.as_str(), "" | "linear") {
            return Err("The comparison aligns on the baseline's points with linear interpolation (\"align\": \"baseline points\", \"interpolate\": \"linear\").".into());
        }
        Ok(())
    }

    /// The tolerances for one signal: (abs, rel, range, shift).
    fn for_signal(&self, n: &str) -> (f64, f64, f64, f64) {
        let t = self.signals.get(n).cloned().unwrap_or_default();
        (t.abs.unwrap_or(self.abs), t.rel.unwrap_or(self.rel), t.range.unwrap_or(self.range), t.shift.unwrap_or(self.shift))
    }

    pub fn words(&self, n: &str) -> String {
        let (a, r, g, s) = self.for_signal(n);
        let mut w = vec![];
        if a > 0.0 {
            w.push(num(a));
        }
        if r > 0.0 {
            w.push(format!("{} % of the value", num(100.0 * r)));
        }
        if g > 0.0 {
            w.push(format!("{} % of its range", num(100.0 * g)));
        }
        let mut t = format!("within ±({})", if w.is_empty() { "0".into() } else { w.join(" + ") });
        if s > 0.0 {
            t += &format!(", events ± {} s", num(s));
        }
        t
    }
}

/// `baseline.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub study: String,
    /// The engine version that made it.
    pub engine: String,
    pub policy: Policy,
    pub cases: BTreeMap<String, SavedCase>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedCase {
    pub file: String,
    pub signals: Vec<String>,
    pub points: usize,
    pub start: f64,
    pub stop: f64,
}

pub const FILE: &str = "baseline.json";

/// Save cases' results as the baseline in `dir` (made if needed). `signals` empty: every logged one.
pub fn save(dir: &Path, study: &str, policy: &Policy, runs: &[(&str, &Results)], signals: &[String]) -> Result<Saved, String> {
    policy.validate()?;
    std::fs::create_dir_all(dir).map_err(|e| format!("Could not make {}: {e}", dir.display()))?;
    let mut saved = Saved { study: study.into(), engine: env!("CARGO_PKG_VERSION").into(), policy: policy.clone(), cases: BTreeMap::new() };
    for (name, r) in runs {
        let cols = crate::api::pick(r, signals)?;
        let file = format!("{}.csv", crate::study::slug(name));
        let mut s = String::from("time");
        for c in &cols {
            s.push(',');
            s.push_str(&r.chans[*c].name.replace([',', '\n', '"'], " "));
        }
        s.push('\n');
        for (i, t) in r.t.iter().enumerate() {
            s.push_str(&format!("{t:?}"));
            for c in &cols {
                s.push_str(&format!(",{:?}", r.y[*c][i]));
            }
            s.push('\n');
        }
        std::fs::write(dir.join(&file), s).map_err(|e| format!("Could not write the baseline {file}: {e}"))?;
        let names = cols.iter().map(|c| r.chans[*c].name.clone()).collect();
        saved.cases.insert(name.to_string(), SavedCase { file, signals: names, points: r.t.len(), start: r.t.first().cloned().unwrap_or(0.0), stop: r.t.last().cloned().unwrap_or(0.0) });
    }
    // Keep the cases saved before that this save did not run (one case at a time).
    if let Ok(old) = load(dir) {
        for (k, v) in old.cases {
            saved.cases.entry(k).or_insert(v);
        }
    }
    let text = serde_json::to_string_pretty(&saved).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(FILE), text).map_err(|e| format!("Could not write {}: {e}", dir.join(FILE).display()))?;
    Ok(saved)
}

pub fn load(dir: &Path) -> Result<Saved, String> {
    let p = dir.join(FILE);
    let text = std::fs::read_to_string(&p).map_err(|e| format!("No baseline at {} ({e}). Save one with --save-baseline.", p.display()))?;
    let s: Saved = serde_json::from_str(&text).map_err(|e| format!("The baseline {} is not valid: {e}", p.display()))?;
    s.policy.validate()?;
    Ok(s)
}

/// One case's saved series: time and one column per signal.
pub fn read_case(dir: &Path, c: &SavedCase) -> Result<(Vec<f64>, Vec<Vec<f64>>), String> {
    let p = dir.join(&c.file);
    let text = std::fs::read_to_string(&p).map_err(|e| format!("Could not read the baseline {}: {e}", p.display()))?;
    let mut t = vec![];
    let mut ys = vec![vec![]; c.signals.len()];
    for (n, line) in text.lines().enumerate().skip(1) {
        let mut it = line.split(',');
        let mut next = || -> Result<f64, String> { it.next().and_then(|x| x.trim().parse().ok()).ok_or_else(|| format!("The baseline {} has a bad number on line {}.", p.display(), n + 1)) };
        t.push(next()?);
        for y in ys.iter_mut() {
            y.push(next()?);
        }
    }
    if t.len() < 2 {
        return Err(format!("The baseline {} has fewer than two points.", p.display()));
    }
    Ok((t, ys))
}

/// Linear interpolation of (t, y) at x (t increasing; equal times take the later value).
fn interp(t: &[f64], y: &[f64], x: f64) -> f64 {
    let i = t.partition_point(|v| *v <= x);
    if i == 0 {
        return y[0];
    }
    if i >= t.len() {
        return y[t.len() - 1];
    }
    let (a, b) = (t[i - 1], t[i]);
    if b > a { y[i - 1] + (y[i] - y[i - 1]) * (x - a) / (b - a) } else { y[i] }
}

/// Compare a run with one case's baseline: one result per saved signal (kind "baseline").
pub fn compare(dir: &Path, saved: &Saved, case: &str, r: &Results) -> Vec<CheckResult> {
    let err = |signal: &str, e: String| CheckResult { signal: signal.into(), kind: "baseline".into(), text: format!("{signal} baseline: {e}"), error: Some(e), ..Default::default() };
    let Some(c) = saved.cases.get(case) else {
        return vec![err("", format!("no baseline for case '{case}'; save one with --save-baseline"))];
    };
    let (tb, ys) = match read_case(dir, c) {
        Ok(v) => v,
        Err(e) => return vec![err("", e)],
    };
    let (t0, t1) = (tb[0], *tb.last().unwrap());
    let mut out = vec![];
    for (name, yb) in c.signals.iter().zip(&ys) {
        let Some(k) = r.chans.iter().position(|ch| ch.name == *name) else {
            out.push(err(name, format!("the run has no logged signal '{name}' (the baseline has it)")));
            continue;
        };
        let (tr, yr) = (&r.t, &r.y[k]);
        let span = 1e-9 * (1.0 + t1.abs());
        if tr.is_empty() || tr[0] > t0 + span || *tr.last().unwrap() < t1 - span {
            out.push(err(name, format!("the run covers {}–{} s but the baseline {}–{} s", num(*tr.first().unwrap_or(&0.0)), num(*tr.last().unwrap_or(&0.0)), num(t0), num(t1))));
            continue;
        }
        let (a, rel, g, shift) = saved.policy.for_signal(name);
        let (lo, hi) = yb.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(*v), h.max(*v)));
        let rng = if hi > lo { hi - lo } else { 0.0 };
        let mut first: Option<(f64, f64, f64, f64)> = None; // time, run, baseline, allowed
        let (mut worst, mut worst_t) = (0.0f64, t0);
        let (mut j0, mut j1) = (0usize, 0usize);
        for (i, t) in tb.iter().enumerate() {
            let v = interp(tr, yr, *t);
            // The baseline's range of values within ± shift (its own points and the window's ends).
            while tb[j0] < t - shift {
                j0 += 1;
            }
            while j1 + 1 < tb.len() && tb[j1 + 1] <= t + shift {
                j1 += 1;
            }
            let (mut l, mut h) = (yb[i], yb[i]);
            if shift > 0.0 {
                for y in &yb[j0..=j1.max(j0)] {
                    l = l.min(*y);
                    h = h.max(*y);
                }
                for e in [interp(&tb, yb, t - shift), interp(&tb, yb, t + shift)] {
                    l = l.min(e);
                    h = h.max(e);
                }
            }
            let tol = a + rel * yb[i].abs() + g * rng;
            let beyond = if v < l { l - v } else if v > h { v - h } else { 0.0 };
            let d = (v - yb[i]).abs();
            if d > worst {
                worst = d;
                worst_t = *t;
            }
            if (beyond > tol || !v.is_finite()) && first.is_none() {
                first = Some((*t, v, yb[i], tol));
            }
        }
        let limit = saved.policy.words(name);
        let mut res = CheckResult { signal: name.clone(), kind: "baseline".into(), interval: [t0, t1], limit: limit.clone(), unit: String::new(), value: Some(worst), at: Some(worst_t), pass: first.is_none(), ..Default::default() };
        res.text = match first {
            None => format!("{name} baseline: largest difference {} at {} s, {limit}: pass", num(worst), num(worst_t)),
            Some((t, v, b, tol)) => {
                res.at = Some(t);
                res.baseline = Some(b);
                res.allowed = Some(tol);
                res.run = Some(v);
                format!("{name} baseline: first out of tolerance at {} s (run {}, baseline {}, allowed ±{}), largest difference {}: FAIL", num(t), num(v), num(b), num(tol), num(worst))
            }
        };
        out.push(res);
    }
    out
}

/// A signal's tolerance envelope from one case's baseline, for drawing on a scope: the baseline's
/// times, its values, and the lowest and highest a run may be there (0.8.5).
#[derive(Clone, Debug, Default, Serialize)]
pub struct Envelope {
    pub t: Vec<f64>,
    pub base: Vec<f64>,
    pub lo: Vec<f64>,
    pub hi: Vec<f64>,
}

pub fn envelope(dir: &Path, saved: &Saved, case: &str, signal: &str) -> Result<Envelope, String> {
    let c = saved.cases.get(case).ok_or_else(|| format!("No baseline for case '{case}'."))?;
    let k = c.signals.iter().position(|s| s == signal).ok_or_else(|| format!("The baseline of '{case}' has no signal '{signal}'."))?;
    let (tb, ys) = read_case(dir, c)?;
    let yb = &ys[k];
    let (a, rel, g, shift) = saved.policy.for_signal(signal);
    let (lo, hi) = yb.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(*v), h.max(*v)));
    let rng = if hi > lo { hi - lo } else { 0.0 };
    let mut e = Envelope { t: tb.clone(), base: yb.clone(), ..Default::default() };
    let (mut j0, mut j1) = (0usize, 0usize);
    for (i, t) in tb.iter().enumerate() {
        while tb[j0] < t - shift {
            j0 += 1;
        }
        while j1 + 1 < tb.len() && tb[j1 + 1] <= t + shift {
            j1 += 1;
        }
        let (mut l, mut h) = (yb[i], yb[i]);
        if shift > 0.0 {
            for y in &yb[j0..=j1.max(j0)] {
                l = l.min(*y);
                h = h.max(*y);
            }
            for x in [interp(&tb, yb, t - shift), interp(&tb, yb, t + shift)] {
                l = l.min(x);
                h = h.max(x);
            }
        }
        let tol = a + rel * yb[i].abs() + g * rng;
        e.lo.push(l - tol);
        e.hi.push(h + tol);
    }
    Ok(e)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::study::{run, Study};

    fn dir(n: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("datum-baseline-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn msd(gain: &str, compare: &str) -> Study {
        Study::parse(&format!(r#"{{ "model": "example:msd", "signals": ["Position", "Velocity"], "baseline": "base", {compare}
            "cases": [ {{ "name": "step", "stop": 5, "params": {{ "1/m": {{ "k": "{gain}" }} }} }} ] }}"#)).unwrap()
    }

    /// A run compared with itself passes (exactly: the CSV keeps full precision); a changed gain
    /// fails at the first point the envelope says, with the run, the baseline and the band.
    #[test]
    fn saved_compared_and_the_first_point_out() {
        let d = dir("gain");
        let st = msd("1/m", "");
        let runs = run(&st, &d, None).unwrap();
        let r = runs[0].results.as_ref().unwrap();
        let saved = save(&d.join("base"), "msd", &Policy::default(), &[("step", r)], &st.signals).unwrap();
        assert_eq!(saved.cases["step"].signals, ["Position", "Velocity"]);
        let back = load(&d.join("base")).unwrap();
        let same = compare(&d.join("base"), &back, "step", r);
        assert!(same.iter().all(|c| c.pass && c.value == Some(0.0)), "{:?}", same.iter().map(|c| &c.text).collect::<Vec<_>>());
        // 2 % more gain: the position leaves the band (0.1 % of the value + 0.1 % of the range)
        // soon after the step at 0.5 s.
        let st2 = msd("1.02/m", "");
        let r2 = run(&st2, &d, None).unwrap().remove(0).results.unwrap();
        let c = compare(&d.join("base"), &back, "step", &r2);
        let p = &c[0];
        assert!(!p.pass && p.error.is_none(), "{}", p.text);
        let t = p.at.unwrap();
        assert!(t > 0.5 && t < 1.0, "{}", p.text);
        // At that point the run is outside, and at every baseline point before it the run was inside.
        let (run_v, base_v, tol) = (p.run.unwrap(), p.baseline.unwrap(), p.allowed.unwrap());
        assert!((run_v - base_v).abs() > tol, "{}", p.text);
        let (tb, ys) = read_case(&d.join("base"), &back.cases["step"]).unwrap();
        let rng = ys[0].iter().cloned().fold(f64::NEG_INFINITY, f64::max) - ys[0].iter().cloned().fold(f64::INFINITY, f64::min);
        for (i, tt) in tb.iter().enumerate().filter(|(_, x)| **x < t) {
            let v = interp(&r2.t, &r2.y[0], *tt);
            assert!((v - ys[0][i]).abs() <= 1e-3 * ys[0][i].abs() + 1e-3 * rng, "inside before the first failure, at {tt}");
        }
        assert!(p.text.contains("first out of tolerance at") && p.text.ends_with("FAIL"), "{}", p.text);
        // The envelope drawn on the scope is the same band: the failing run value is outside it there.
        let env = envelope(&d.join("base"), &back, "step", "Position").unwrap();
        let i = env.t.iter().position(|x| *x == t).unwrap();
        assert!(run_v < env.lo[i] || run_v > env.hi[i]);
        assert!(env.base.iter().zip(env.lo.iter().zip(&env.hi)).all(|(b, (l, h))| l <= b && b <= h));
        assert!(envelope(&d.join("base"), &back, "step", "Nope").is_err());
        // A loose enough tolerance passes it.
        let mut loose = back.clone();
        loose.policy.abs = 0.1;
        assert!(compare(&d.join("base"), &loose, "step", &r2).iter().all(|c| c.pass));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// An event moved by less than the allowed shift passes; more fails. The step time moves.
    #[test]
    fn events_may_shift_within_the_policy() {
        let d = dir("shift");
        let mk = |time: &str| Study::parse(&format!(r#"{{ "model": "example:msd", "signals": ["Position"], "cases": [ {{ "name": "step", "stop": 5, "sim": {{ "max_step": 0.001 }}, "params": {{ "Force": {{ "time": {time} }} }} }} ] }}"#)).unwrap();
        let a = run(&mk("0.5"), &d, None).unwrap().remove(0).results.unwrap();
        let b = run(&mk("0.51"), &d, None).unwrap().remove(0).results.unwrap();
        let mut pol = Policy { shift: 0.02, ..Default::default() };
        let saved = save(&d, "shift", &pol, &[("step", &a)], &[]).unwrap();
        assert!(compare(&d, &saved, "step", &b)[0].pass, "{}", compare(&d, &saved, "step", &b)[0].text);
        pol.shift = 0.005;
        let saved = save(&d, "shift", &pol, &[("step", &a)], &[]).unwrap();
        let c = compare(&d, &saved, "step", &b);
        assert!(!c[0].pass && c[0].limit.contains("events ± 0.005 s"), "{}", c[0].text);
        // Per-signal tolerances win over the study's.
        pol.signals.insert("Position".into(), Tol { shift: Some(0.02), ..Default::default() });
        let saved = save(&d, "shift", &pol, &[("step", &a)], &[]).unwrap();
        assert!(compare(&d, &saved, "step", &b)[0].pass);
        // A run that stops early does not cover the baseline; a missing case is named.
        let short = Study::parse(r#"{ "model": "example:msd", "cases": [ { "name": "step", "stop": 2 } ] }"#).unwrap();
        let s = run(&short, &d, None).unwrap().remove(0).results.unwrap();
        assert!(compare(&d, &saved, "step", &s)[0].error.as_deref().unwrap().contains("covers 0–2 s"));
        assert!(compare(&d, &saved, "other", &s)[0].error.as_deref().unwrap().contains("no baseline for case 'other'"));
        assert!(Policy { rel: -1.0, ..Default::default() }.validate().is_err());
        assert!(load(&d.join("nowhere")).unwrap_err().contains("--save-baseline"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
