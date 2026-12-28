//! Checks on a run's signals (0.8.2): the numbers an engineer reads off a scope, measured the
//! same way every time and compared with limits. Each result names the signal, the time or
//! interval, the limit, the value, the unit, and pass or fail.
//!
//! Kinds: `peak`, `min`, `final`, `mean`, `rms` (over an interval); `settling` (time to stay
//! within a band of the target), `overshoot` (%), `rise` (time from 10 % to 90 % of the step);
//! `cross` (the first time a level is crossed); `order` (crossings that must come in order).
//! Values come from the logged points, with crossings placed by linear interpolation.

use crate::compile::Results;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Check {
    pub signal: String,
    pub kind: String,
    /// [from, to] in seconds; none: the whole case.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<[f64; 2]>,
    /// The limits on the value (at least one, except for `order`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    /// The unit of the value, for the report (time kinds are in s, overshoot in %).
    pub unit: String,
    /// settling, overshoot, rise: the value the signal goes to (none: its value at the end).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<f64>,
    /// settling: the band as a fraction of the step (default 0.02), or `tol` in the signal's units.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub band: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tol: Option<f64>,
    /// cross: the level and the direction ("up", "down" or "any", the default).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<f64>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub dir: String,
    /// order: the crossings, each {signal, level, dir}, that must happen in this order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Check>,
}

pub const KINDS: [&str; 10] = ["peak", "min", "final", "mean", "rms", "settling", "overshoot", "rise", "cross", "order"];

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct CheckResult {
    pub signal: String,
    pub kind: String,
    /// The time the value was read at (a peak's time, a crossing), when there is one.
    pub at: Option<f64>,
    pub interval: [f64; 2],
    /// The limit in words ("≤ 40", "between 1 and 2").
    pub limit: String,
    pub value: Option<f64>,
    /// order: the crossing times.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub times: Vec<Option<f64>>,
    pub unit: String,
    pub pass: bool,
    /// A baseline comparison's first point out of tolerance: the run's value, the baseline's and
    /// the allowed difference there (0.8.3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed: Option<f64>,
    /// The check could not be made (a missing signal): an error, not a failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// One line for people.
    pub text: String,
}

impl Check {
    /// What can be checked before a run.
    pub fn validate(&self) -> Result<(), String> {
        let k = self.kind.as_str();
        if !KINDS.contains(&k) {
            return Err(format!("Unknown check kind '{k}'. Kinds: {}", KINDS.join(", ")));
        }
        if k == "order" {
            if self.events.len() < 2 {
                return Err("An order check needs at least two \"events\" (each a signal, a level and a direction).".into());
            }
            for e in &self.events {
                if e.signal.trim().is_empty() || e.level.is_none() {
                    return Err("Each event of an order check needs a \"signal\" and a \"level\".".into());
                }
                dir(&e.dir)?;
            }
            return Ok(());
        }
        if self.signal.trim().is_empty() {
            return Err(format!("A {k} check needs a \"signal\"."));
        }
        if self.max.is_none() && self.min.is_none() {
            return Err(format!("The {k} check on '{}' needs a limit: \"max\", \"min\" or both.", self.signal));
        }
        if let Some([a, b]) = self.interval {
            if !(a.is_finite() && b.is_finite() && b > a) {
                return Err(format!("The {k} check on '{}': the interval must be [from, to] with to after from.", self.signal));
            }
        }
        if k == "cross" && self.level.is_none() {
            return Err(format!("The cross check on '{}' needs a \"level\".", self.signal));
        }
        if self.band.is_some_and(|b| !(b > 0.0)) || self.tol.is_some_and(|b| !(b > 0.0)) {
            return Err(format!("The {k} check on '{}': the band must be positive.", self.signal));
        }
        dir(&self.dir)?;
        Ok(())
    }

    fn unit(&self) -> String {
        match self.kind.as_str() {
            "settling" | "rise" | "cross" => "s".into(),
            "overshoot" => "%".into(),
            _ => self.unit.clone(),
        }
    }

    fn limit(&self) -> String {
        let u = self.unit();
        let u = if u.is_empty() { String::new() } else { format!(" {u}") };
        match (self.min, self.max) {
            // A narrow band reads as a value and its tolerance (0.9.7: reference cases).
            (Some(a), Some(b)) if (b - a).abs() < 1e-4 * (0.5 * (a + b)).abs().max(1e-300) => format!("{} ± {}{u}", num_full(0.5 * (a + b)), num(0.5 * (b - a))),
            (Some(a), Some(b)) => format!("between {} and {}{u}", num(a), num(b)),
            (Some(a), None) => format!("≥ {}{u}", num(a)),
            (None, Some(b)) => format!("≤ {}{u}", num(b)),
            (None, None) => String::new(),
        }
    }
}

/// A value to 10 significant figures, for a tolerance band narrower than `num` shows.
fn num_full(x: f64) -> String {
    let s = format!("{x:.10e}");
    let v: f64 = s.parse().unwrap_or(x);
    let t = format!("{v}");
    if t.len() > 16 { format!("{v:.10}").trim_end_matches('0').trim_end_matches('.').to_string() } else { t }
}

fn dir(d: &str) -> Result<i8, String> {
    match d.trim() {
        "" | "any" => Ok(0),
        "up" | "rising" => Ok(1),
        "down" | "falling" => Ok(-1),
        x => Err(format!("A crossing's direction is \"up\", \"down\" or \"any\", not '{x}'.")),
    }
}

/// A number as people write it: up to six significant figures, no trailing zeros.
pub fn num(x: f64) -> String {
    if !x.is_finite() {
        return format!("{x}");
    }
    if x == 0.0 {
        return "0".into();
    }
    let a = x.abs();
    if !(1e-4..1e6).contains(&a) {
        return format!("{x:.5e}");
    }
    let d = (5 - a.log10().floor() as i32).clamp(0, 10) as usize;
    let s = format!("{x:.d$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// The first time after index `i0` that `y` crosses `level` in direction `d` (interpolated).
pub fn crossing(t: &[f64], y: &[f64], i0: usize, i1: usize, level: f64, d: i8) -> Option<f64> {
    for i in i0 + 1..=i1 {
        let (a, b) = (y[i - 1] - level, y[i] - level);
        let up = a < 0.0 && b >= 0.0;
        let down = a > 0.0 && b <= 0.0;
        if (d >= 0 && up) || (d <= 0 && down) {
            return Some(t[i - 1] + (t[i] - t[i - 1]) * a / (a - b));
        }
    }
    None
}

/// The indices of [from, to] in `t` (the first point at or after from, the last at or before to).
fn span(t: &[f64], iv: [f64; 2]) -> Option<(usize, usize)> {
    let i0 = t.iter().position(|x| *x >= iv[0] - 1e-12)?;
    let i1 = t.iter().rposition(|x| *x <= iv[1] + 1e-12)?;
    (i1 > i0).then_some((i0, i1))
}

/// Trapezoidal integral of f(y) over points i0..=i1.
fn integral(t: &[f64], y: &[f64], i0: usize, i1: usize, f: impl Fn(f64) -> f64) -> f64 {
    (i0 + 1..=i1).map(|i| 0.5 * (f(y[i - 1]) + f(y[i])) * (t[i] - t[i - 1])).sum()
}

/// Measure one check on a run (`look` finds a signal's series by name).
pub fn measure<'a>(c: &Check, t: &[f64], look: &dyn Fn(&str) -> Result<&'a [f64], String>) -> CheckResult {
    let whole = [t.first().cloned().unwrap_or(0.0), t.last().cloned().unwrap_or(0.0)];
    let iv = c.interval.unwrap_or(whole);
    let mut r = CheckResult { signal: c.signal.clone(), kind: c.kind.clone(), interval: iv, limit: c.limit(), unit: c.unit(), ..Default::default() };
    let fail = |mut r: CheckResult, e: String| {
        r.text = format!("{} {}: {e}", r.signal, r.kind);
        r.error = Some(e);
        r
    };
    if let Err(e) = c.validate() {
        return fail(r, e);
    }
    let Some((i0, i1)) = span(t, iv) else {
        return fail(r, format!("the run has no points in [{}, {}] s", num(iv[0]), num(iv[1])));
    };
    let iv = [t[i0], t[i1]];
    r.interval = iv;
    if c.kind == "order" {
        r.signal = c.events.iter().map(|e| e.signal.as_str()).collect::<Vec<_>>().join(" → ");
        let mut times = vec![];
        for e in &c.events {
            let y = match look(&e.signal) {
                Ok(y) => y,
                Err(err) => return fail(r, err),
            };
            times.push(crossing(t, y, i0, i1, e.level.unwrap_or(0.0), dir(&e.dir).unwrap_or(0)));
        }
        let found = times.iter().all(Option::is_some);
        r.pass = found && times.windows(2).all(|w| w[0] < w[1]);
        r.limit = "in this order".into();
        let words: Vec<String> = c.events.iter().zip(&times).map(|(e, t)| format!("{} crosses {} at {}", e.signal, num(e.level.unwrap_or(0.0)), t.map_or("never".into(), |x| format!("{} s", num(x))))).collect();
        r.text = format!("order: {}: {}", words.join(", "), if r.pass { "pass" } else if found { "FAIL (out of order)" } else { "FAIL (not every crossing happens)" });
        r.times = times;
        return r;
    }
    let y = match look(&c.signal) {
        Ok(y) => y,
        Err(err) => return fail(r, err),
    };
    let (ts, ys) = (&t[i0..=i1], &y[i0..=i1]);
    let dur = iv[1] - iv[0];
    let y0 = ys[0];
    let yend = *ys.last().unwrap();
    let target = c.target.unwrap_or(yend);
    let step = target - y0;
    let mut why = String::new();
    let (value, at): (Option<f64>, Option<f64>) = match c.kind.as_str() {
        "peak" => {
            let (i, v) = ys.iter().enumerate().fold((0, f64::NEG_INFINITY), |a, (i, v)| if *v > a.1 { (i, *v) } else { a });
            (Some(v), Some(ts[i]))
        }
        "min" => {
            let (i, v) = ys.iter().enumerate().fold((0, f64::INFINITY), |a, (i, v)| if *v < a.1 { (i, *v) } else { a });
            (Some(v), Some(ts[i]))
        }
        "final" => (Some(yend), Some(iv[1])),
        "mean" => (Some(integral(t, y, i0, i1, |v| v) / dur), None),
        "rms" => (Some((integral(t, y, i0, i1, |v| v * v) / dur).sqrt()), None),
        "overshoot" => {
            if step == 0.0 {
                why = "there is no step (the signal starts at its target)".into();
                (None, None)
            } else {
                // The furthest past the target, in the direction of the step.
                let (i, beyond) = ys.iter().enumerate().fold((0, f64::NEG_INFINITY), |a, (i, v)| {
                    let b = (v - target) / step;
                    if b > a.1 { (i, b) } else { a }
                });
                (Some(100.0 * beyond.max(0.0)), Some(ts[i]))
            }
        }
        "rise" => {
            if step == 0.0 {
                why = "there is no step (the signal starts at its target)".into();
                (None, None)
            } else {
                let d = if step > 0.0 { 1 } else { -1 };
                let a = crossing(t, y, i0, i1, y0 + 0.1 * step, d);
                let b = crossing(t, y, i0, i1, y0 + 0.9 * step, d);
                match (a, b) {
                    (Some(a), Some(b)) => (Some(b - a), Some(b)),
                    _ => {
                        why = "it never reaches 90 % of the step".into();
                        (None, None)
                    }
                }
            }
        }
        "settling" => {
            let tol = c.tol.unwrap_or(c.band.unwrap_or(0.02) * if step != 0.0 { step.abs() } else { target.abs() });
            let out = |v: f64| (v - target).abs() > tol;
            match ys.iter().rposition(|v| out(*v)) {
                None => (Some(0.0), Some(iv[0])),
                Some(j) if j + 1 == ys.len() => {
                    why = format!("it is still outside ±{} of {} at the end", num(tol), num(target));
                    (None, None)
                }
                Some(j) => {
                    // Where it enters the band for good, between the points j and j + 1.
                    let edge = if ys[j] > target { target + tol } else { target - tol };
                    let (a, b) = (ys[j] - edge, ys[j + 1] - edge);
                    let te = if a != b { ts[j] + (ts[j + 1] - ts[j]) * a / (a - b) } else { ts[j + 1] };
                    (Some(te - iv[0]), Some(te))
                }
            }
        }
        "cross" => match crossing(t, y, i0, i1, c.level.unwrap_or(0.0), dir(&c.dir).unwrap_or(0)) {
            Some(x) => (Some(x), Some(x)),
            None => {
                why = format!("it never crosses {}", num(c.level.unwrap_or(0.0)));
                (None, None)
            }
        },
        _ => (None, None),
    };
    r.value = value;
    r.at = at;
    r.pass = value.is_some_and(|v| v.is_finite() && c.min.is_none_or(|m| v >= m) && c.max.is_none_or(|m| v <= m));
    let u = if r.unit.is_empty() { String::new() } else { format!(" {}", r.unit) };
    let when = match (at, c.kind.as_str()) {
        (_, "settling" | "rise" | "cross" | "final") | (None, _) => format!(" over {}–{} s", num(iv[0]), num(iv[1])),
        (Some(a), _) => format!(" at {} s", num(a)),
    };
    r.text = match value {
        Some(v) => format!("{} {}: {}{u}{when}, limit {}: {}", r.signal, r.kind, if r.limit.contains(" ± ") { num_full(v) } else { num(v) }, r.limit, if r.pass { "pass" } else { "FAIL" }),
        None => format!("{} {}: no value ({why}){when}, limit {}: FAIL", r.signal, r.kind, r.limit),
    };
    r
}

/// Measure checks on a run's results, signals by their logged names.
pub fn run_checks(cs: &[Check], r: &Results) -> Vec<CheckResult> {
    let look = |n: &str| -> Result<&[f64], String> {
        r.chans.iter().position(|c| c.name == n).map(|i| r.y[i].as_slice()).ok_or_else(|| {
            let all: Vec<&str> = r.chans.iter().filter(|c| !c.probe).map(|c| c.name.as_str()).collect();
            format!("no logged signal '{n}' (logged: {}; set log_all in the case's \"sim\" to log every signal)", all.join(", "))
        })
    };
    // A run whose log stopped early is not judged (0.8.8): a peak or a final value read from
    // part of the run could pass when the whole would fail.
    if r.truncated {
        let last = r.t.last().cloned().unwrap_or(0.0);
        let e = format!("not judged: the run reached {} s but its log stopped at {} s (the {}-point limit); log fewer signals or a shorter case", num(r.t_end), num(last), r.t.len());
        return cs.iter().map(|c| CheckResult { signal: c.signal.clone(), kind: c.kind.clone(), limit: c.limit(), unit: c.unit(), text: format!("{} {}: {e}", c.signal, c.kind), error: Some(e.clone()), ..Default::default() }).collect();
    }
    cs.iter().map(|c| measure(c, &r.t, &look)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chk(j: &str) -> Check {
        serde_json::from_str(j).unwrap()
    }

    /// Each kind against a signal with a known answer, sampled finely (1e-4 s): first-order
    /// rise, a sine's RMS and mean, crossings and their order.
    #[test]
    fn every_kind_against_known_answers() {
        let t: Vec<f64> = (0..=100_000).map(|i| i as f64 * 1e-4).collect(); // 0 … 10 s
        let first: Vec<f64> = t.iter().map(|t| 1.0 - (-t).exp()).collect();
        let sine: Vec<f64> = t.iter().map(|t| (2.0 * std::f64::consts::PI * t).sin()).collect();
        let cosine: Vec<f64> = t.iter().map(|t| (2.0 * std::f64::consts::PI * t).cos()).collect();
        // The second-order step: ζ = 0.2, ωn = 3.
        let (z, wn) = (0.2f64, 3.0f64);
        let wd = wn * (1.0 - z * z).sqrt();
        let second: Vec<f64> = t.iter().map(|t| 1.0 - (-z * wn * t).exp() * ((wd * t).cos() + z / (1.0 - z * z).sqrt() * (wd * t).sin())).collect();
        let look = |n: &str| -> Result<&[f64], String> {
            match n {
                "first" => Ok(&first),
                "sine" => Ok(&sine),
                "cos" => Ok(&cosine),
                "second" => Ok(&second),
                _ => Err(format!("no logged signal '{n}'")),
            }
        };
        let m = |j: &str| measure(&chk(j), &t, &look);
        let close = |r: &CheckResult, want: f64, tol: f64| {
            let v = r.value.unwrap_or(f64::NAN);
            assert!((v - want).abs() < tol, "{}: {v} against {want}", r.text);
        };
        let mp = (-std::f64::consts::PI * z / (1.0 - z * z).sqrt()).exp();
        let tp = std::f64::consts::PI / wd;
        let r = m(r#"{ "signal": "second", "kind": "peak", "max": 1.6, "unit": "m" }"#);
        close(&r, 1.0 + mp, 1e-8);
        assert!((r.at.unwrap() - tp).abs() < 2e-4 && r.pass, "{}", r.text);
        // Without a target, the target is the value at the end.
        let end = *second.last().unwrap();
        close(&m(r#"{ "signal": "second", "kind": "overshoot", "max": 60 }"#), 100.0 * (1.0 + mp - end) / end, 1e-6);
        close(&m(r#"{ "signal": "second", "kind": "overshoot", "max": 60, "target": 1 }"#), 100.0 * mp, 1e-6);
        close(&m(r#"{ "signal": "sine", "kind": "min", "min": -2 }"#), -1.0, 1e-8);
        close(&m(r#"{ "signal": "first", "kind": "final", "min": 0.99 }"#), 1.0 - (-10f64).exp(), 1e-12);
        // Over [0, T]: mean of 1 − e^−t is 1 − (1 − e^−T)/T; RMS of a sine over whole periods is 1/√2.
        close(&m(r#"{ "signal": "first", "kind": "mean", "interval": [0, 4], "max": 1 }"#), 1.0 - (1.0 - (-4f64).exp()) / 4.0, 1e-8);
        close(&m(r#"{ "signal": "sine", "kind": "rms", "interval": [1, 3], "max": 1 }"#), 0.5f64.sqrt(), 1e-8);
        close(&m(r#"{ "signal": "sine", "kind": "mean", "interval": [1, 3], "max": 1 }"#), 0.0, 1e-8);
        // 10–90 % rise of 1 − e^−t (target 1) is ln 9; 2 % settling is ln 50; 0.5 is crossed at ln 2.
        close(&m(r#"{ "signal": "first", "kind": "rise", "target": 1, "max": 3 }"#), 9f64.ln(), 1e-7);
        let r = m(r#"{ "signal": "first", "kind": "settling", "target": 1, "max": 5 }"#);
        close(&r, 50f64.ln(), 1e-7);
        assert_eq!(r.unit, "s");
        close(&m(r#"{ "signal": "first", "kind": "settling", "target": 1, "tol": 0.1, "max": 5 }"#), 10f64.ln(), 1e-7);
        close(&m(r#"{ "signal": "first", "kind": "cross", "level": 0.5, "max": 1 }"#), 2f64.ln(), 1e-7);
        close(&m(r#"{ "signal": "sine", "kind": "cross", "level": 0.5, "dir": "down", "max": 1 }"#), 5.0 / 12.0, 1e-7);
        // The second-order step settles (2 %) when the envelope e^(−ζωn t)/√(1−ζ²) last leaves the band:
        // it is a little before the envelope's own time.
        let ts = m(r#"{ "signal": "second", "kind": "settling", "target": 1, "max": 10 }"#).value.unwrap();
        let env = (0.02 * (1.0 - z * z).sqrt()).ln() / (-z * wn);
        assert!(ts <= env + 1e-9 && ts > env - std::f64::consts::PI / wd, "settling {ts} against the envelope's {env}");
        // Order: the sine rises through 0.5 at 1/12 s, the cosine falls through it at 1/6 s.
        let r = m(r#"{ "kind": "order", "events": [ { "signal": "sine", "level": 0.5, "dir": "up" }, { "signal": "cos", "level": 0.5, "dir": "down" } ] }"#);
        assert!(r.pass && (r.times[0].unwrap() - 1.0 / 12.0).abs() < 1e-7 && (r.times[1].unwrap() - 1.0 / 6.0).abs() < 1e-7, "{}", r.text);
        let r = m(r#"{ "kind": "order", "events": [ { "signal": "cos", "level": 0.5, "dir": "down" }, { "signal": "sine", "level": 0.5, "dir": "up" } ] }"#);
        assert!(!r.pass && r.text.contains("out of order"), "{}", r.text);
    }

    /// A failing check names the signal, the time, the limit and the value; an impossible check
    /// is an error, not a failure.
    #[test]
    fn failures_and_errors_say_what() {
        let t: Vec<f64> = (0..=1000).map(|i| i as f64 * 1e-3).collect();
        let y: Vec<f64> = t.iter().map(|t| 40.0 * (std::f64::consts::PI * t).sin()).collect();
        let look = |n: &str| -> Result<&[f64], String> { if n == "Iq" { Ok(&y) } else { Err(format!("no logged signal '{n}'")) } };
        let r = measure(&chk(r#"{ "signal": "Iq", "kind": "peak", "max": 35, "unit": "A" }"#), &t, &look);
        assert!(!r.pass && r.error.is_none());
        assert_eq!(r.text, "Iq peak: 40 A at 0.5 s, limit ≤ 35 A: FAIL");
        // A narrow band (0.9.7) reads as a value and its tolerance, the value at full precision.
        let k: Check = serde_json::from_str(r#"{ "signal": "Iq", "kind": "final", "min": 1.999999998, "max": 2.000000002, "unit": "A" }"#).unwrap();
        assert!(k.limit().starts_with("2 ± 2") && k.limit().ends_with(" A"), "{}", k.limit());
        assert_eq!(r.at, Some(0.5));
        let r = measure(&chk(r#"{ "signal": "Iq", "kind": "settling", "target": 0, "tol": 1, "max": 1 }"#), &t, &look);
        // The half sine falls into ±1 of zero for good at 1 − asin(1/40)/π s.
        assert!(r.pass && (r.value.unwrap() - (1.0 - (1.0f64 / 40.0).asin() / std::f64::consts::PI)).abs() < 1e-5, "{}", r.text);
        let r = measure(&chk(r#"{ "signal": "Iq", "kind": "settling", "target": 100, "max": 1 }"#), &t, &look);
        assert!(!r.pass && r.text.contains("still outside"), "{}", r.text);
        let r = measure(&chk(r#"{ "signal": "Iq", "kind": "cross", "level": 50, "max": 1 }"#), &t, &look);
        assert!(!r.pass && r.text.contains("never crosses 50"), "{}", r.text);
        let r = measure(&chk(r#"{ "signal": "Id", "kind": "peak", "max": 1 }"#), &t, &look);
        assert!(r.error.as_deref().unwrap().contains("'Id'") && !r.pass);
        let r = measure(&chk(r#"{ "signal": "Iq", "kind": "peak", "max": 1, "interval": [5, 6] }"#), &t, &look);
        assert!(r.error.as_deref().unwrap().contains("no points"));
        let bad = |j: &str| chk(j).validate().unwrap_err();
        assert!(bad(r#"{ "signal": "Iq", "kind": "wobble", "max": 1 }"#).contains("Unknown check kind"));
        assert!(bad(r#"{ "signal": "Iq", "kind": "peak" }"#).contains("needs a limit"));
        assert!(bad(r#"{ "signal": "Iq", "kind": "cross", "max": 1 }"#).contains("level"));
        assert!(bad(r#"{ "signal": "Iq", "kind": "cross", "level": 1, "max": 1, "dir": "sideways" }"#).contains("sideways"));
        assert!(bad(r#"{ "signal": "Iq", "kind": "peak", "max": 1, "interval": [2, 1] }"#).contains("interval"));
        assert!(bad(r#"{ "kind": "order", "events": [ { "signal": "a", "level": 1 } ] }"#).contains("two"));
        assert_eq!(chk(r#"{ "signal": "x", "kind": "peak", "min": 1, "max": 2 }"#).limit(), "between 1 and 2");
        assert_eq!((num(0.1 + 0.2), num(1234567.0), num(-0.00001234)), ("0.3".to_string(), "1.23457e6".to_string(), "-1.23400e-5".to_string()));
    }
}
