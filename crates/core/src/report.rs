//! The study report (0.8.6): one self-contained HTML page to read, print or keep. It holds the
//! verdict, each case with its values and checks, a plot of every checked signal with its limits
//! and the point where it was read, the baseline's band when there is one, and where every value
//! came from. The command line saves it (`--report`); the window shows and prints the same page.

use crate::baseline;
use crate::checks::{num, Check, CheckResult};
use crate::compile::Results;
use crate::study::{CaseRun, Study, Verdict};
use std::fmt::Write;
use std::path::Path;

/// Escape text for HTML.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// A signal's series by name (a logged signal first, else a probed one).
fn series<'a>(r: &'a Results, name: &str) -> Option<&'a [f64]> {
    let k = r.chans.iter().position(|c| c.name == name && !c.probe).or_else(|| r.chans.iter().position(|c| c.name == name))?;
    Some(&r.y[k])
}

/// Up to about `n` points: the first and last point, and each bucket's lowest and highest.
fn thin(t: &[f64], y: &[f64], n: usize) -> Vec<(f64, f64)> {
    if t.len() <= n {
        return t.iter().copied().zip(y.iter().copied()).collect();
    }
    let per = t.len().div_ceil(n / 2);
    let mut v = Vec::with_capacity(n + 2);
    for (ts, ys) in t.chunks(per).zip(y.chunks(per)) {
        let (mut lo, mut hi) = (0, 0);
        for i in 0..ys.len() {
            if ys[i] < ys[lo] {
                lo = i;
            }
            if ys[i] > ys[hi] {
                hi = i;
            }
        }
        let (a, b) = if lo < hi { (lo, hi) } else { (hi, lo) };
        v.push((ts[a], ys[a]));
        if b != a {
            v.push((ts[b], ys[b]));
        }
    }
    if let (Some(l), Some(tl), Some(yl)) = (v.last(), t.last(), y.last()) {
        if l.0 != *tl {
            v.push((*tl, *yl));
        }
    }
    v
}

/// Round ticks: about five between `a` and `b`.
fn ticks(a: f64, b: f64) -> Vec<f64> {
    if b.partial_cmp(&a) != Some(std::cmp::Ordering::Greater) {
        return vec![a];
    }
    let raw = (b - a) / 5.0;
    let m = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0].iter().map(|k| k * m).find(|s| *s >= raw).unwrap_or(10.0 * m);
    let mut v = vec![];
    let mut x = (a / step).ceil() * step;
    while x <= b + step * 1e-9 {
        v.push(if x.abs() < step * 1e-9 { 0.0 } else { x });
        x += step;
    }
    v
}

/// The limit lines a check draws on its signal's own axis (values in the signal's units).
fn lines(c: &Check) -> Vec<(f64, &'static str)> {
    match c.kind.as_str() {
        "peak" | "min" | "final" | "mean" => [c.max.map(|v| (v, "max")), c.min.map(|v| (v, "min"))].into_iter().flatten().collect(),
        "cross" => c.level.map(|v| vec![(v, "level")]).unwrap_or_default(),
        "settling" => match (c.target, c.tol) {
            (Some(t), Some(b)) => vec![(t - b, "band"), (t + b, "band")],
            (Some(t), None) => vec![(t, "target")],
            _ => vec![],
        },
        _ => c.target.map(|v| vec![(v, "target")]).unwrap_or_default(),
    }
}

/// One signal's plot: the run, the checked interval shaded, limit lines, the band from the
/// baseline, and a mark where each check read its value.
fn plot(r: &Results, signal: &str, checks: &[(&Check, &CheckResult)], env: Option<&baseline::Envelope>) -> String {
    let Some(y) = series(r, signal) else { return String::new() };
    let pts = thin(&r.t, y, 600);
    let (w, h, l, rt, tp, bt) = (640.0, 170.0, 54.0, 10.0, 8.0, 24.0);
    let (t0, t1) = (r.t.first().copied().unwrap_or(0.0), r.t.last().copied().unwrap_or(1.0));
    let (mut lo, mut hi) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p.1), b.max(p.1)));
    for (c, _) in checks {
        for (v, _) in lines(c) {
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    let env_pts = env.map(|e| {
        let lo_p = thin(&e.t, &e.lo, 300);
        let hi_p = thin(&e.t, &e.hi, 300);
        (lo_p, hi_p)
    });
    if let Some((a, b)) = &env_pts {
        for p in a.iter().chain(b) {
            lo = lo.min(p.1);
            hi = hi.max(p.1);
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        return String::new();
    }
    if hi - lo < 1e-12 * (1.0 + hi.abs()) {
        lo -= 0.5 + 0.05 * lo.abs();
        hi += 0.5 + 0.05 * hi.abs();
    }
    let pad = 0.06 * (hi - lo);
    let (lo, hi) = (lo - pad, hi + pad);
    let span = if t1 > t0 { t1 - t0 } else { 1.0 };
    let x = |t: f64| l + (t - t0) / span * (w - l - rt);
    let yy = |v: f64| tp + (hi - v) / (hi - lo) * (h - tp - bt);
    let mut s = format!(r#"<svg class="plot" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img" aria-label="{}">"#, esc(signal));
    for (c, res) in checks {
        if c.interval.is_some() {
            let [a, b] = res.interval;
            let _ = write!(s, r#"<rect x="{:.1}" y="{tp}" width="{:.1}" height="{:.1}" class="iv"/>"#, x(a), (x(b) - x(a)).max(0.5), h - tp - bt);
        }
    }
    for v in ticks(lo, hi) {
        let _ = write!(s, r#"<line x1="{l}" x2="{:.1}" y1="{y:.1}" y2="{y:.1}" class="grid"/><text x="{:.1}" y="{:.1}" class="ax" text-anchor="end">{}</text>"#, w - rt, l - 4.0, yy(v) + 3.0, num(v), y = yy(v));
    }
    for t in ticks(t0, t1) {
        let _ = write!(s, r#"<text x="{:.1}" y="{:.1}" class="ax" text-anchor="middle">{}</text>"#, x(t), h - 8.0, num(t));
    }
    if let Some((a, b)) = &env_pts {
        let mut d = String::new();
        for (i, p) in b.iter().enumerate() {
            let _ = write!(d, "{}{:.1} {:.1}", if i == 0 { "M" } else { "L" }, x(p.0), yy(p.1));
        }
        for p in a.iter().rev() {
            let _ = write!(d, "L{:.1} {:.1}", x(p.0), yy(p.1));
        }
        let _ = write!(s, r#"<path d="{d}Z" class="env"/>"#);
    }
    let mut d = String::new();
    for (i, p) in pts.iter().enumerate() {
        let _ = write!(d, "{}{:.1} {:.1}", if i == 0 { "M" } else { "L" }, x(p.0), yy(p.1));
    }
    let _ = write!(s, r#"<path d="{d}" class="sig"/>"#);
    for (c, res) in checks {
        for (v, what) in lines(c) {
            // A target or a level is a reference, not a limit: drawn grey.
            let cls = if matches!(what, "target" | "level") { "ref" } else if res.pass { "lim" } else { "lim bad" };
            let _ = write!(s, r#"<line x1="{l}" x2="{:.1}" y1="{y:.1}" y2="{y:.1}" class="{cls}"/>"#, w - rt, y = yy(v));
        }
        if let Some(at) = res.at {
            let _ = write!(s, r#"<line x1="{xx:.1}" x2="{xx:.1}" y1="{tp}" y2="{:.1}" class="at{}"/>"#, h - bt, if res.pass { "" } else { " bad" }, xx = x(at));
        }
    }
    s + "</svg>"
}

const CSS: &str = "body{font:13px/1.45 system-ui,-apple-system,'Segoe UI',sans-serif;color:#1B2733;max-width:780px;margin:24px auto;padding:0 16px}
h1{font-size:20px;margin:0 0 4px}h2{font-size:16px;margin:22px 0 6px;border-bottom:1px solid #D5DBE3;padding-bottom:3px}h3{font-size:13px;margin:14px 0 4px}
.muted{color:#5A6675}.verdict{display:inline-block;padding:3px 10px;font-weight:700;border:1px solid}.pass{color:#1E6B3A;background:#EAF6EE}.fail{color:#A1261B;background:#FBECEA}.verdict.pass{border-color:#1E6B3A}.verdict.fail{border-color:#A1261B}
table{border-collapse:collapse;width:100%;margin:4px 0 8px}th,td{text-align:left;padding:3px 6px;border-bottom:1px solid #E4E8EE;vertical-align:top}th{font-size:11px;text-transform:uppercase;letter-spacing:.04em;color:#5A6675}
td.r{text-align:right;font-variant-numeric:tabular-nums}code{font-size:11.5px}
.plot{display:block;margin:4px 0 10px;max-width:100%;height:auto}.plot .grid{stroke:#E4E8EE}.plot .ax{font-size:10px;fill:#5A6675}.plot .sig{fill:none;stroke:#1F5FA8;stroke-width:1.3}
.plot .iv{fill:#F3F5F8}.plot .env{fill:#1F5FA8;opacity:.14}.plot .lim{stroke:#1E6B3A;stroke-dasharray:5 3}.plot .lim.bad,.plot .at.bad{stroke:#A1261B}.plot .ref{stroke:#5A6675;stroke-dasharray:5 3}.plot .at{stroke:#1E6B3A;stroke-dasharray:2 2}
.case{break-inside:avoid-page}footer{margin-top:28px;font-size:11px;color:#5A6675}
@media print{body{margin:0;max-width:none}h2{break-after:avoid}.plot{break-inside:avoid}}";

/// The report as one HTML page. `dir` is the study's folder (for its baseline); `when` the date
/// and time to print (left to the caller, so the same runs give the same page).
pub fn html(st: &Study, runs: &[CaseRun], dir: &Path, when: &str) -> String {
    let v = Verdict::of(runs);
    let saved = (!st.baseline.is_empty()).then(|| baseline::load(&dir.join(&st.baseline)).ok()).flatten();
    let bdir = dir.join(&st.baseline);
    let title = if st.study.trim().is_empty() { "Study" } else { st.study.trim() };
    let mut s = format!("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{}</title><style>{CSS}</style></head><body>", esc(title));
    let _ = write!(s, "<h1>{}</h1><p class=\"muted\">Model {} · {} case(s) · {}</p>", esc(title), esc(&st.model), runs.len(), esc(when));
    if !st.notes.trim().is_empty() {
        let _ = write!(s, "<p>{}</p>", esc(&st.notes));
    }
    let ok = v.failed == 0 && v.errors == 0;
    let _ = write!(s, "<p><span class=\"verdict {}\">{}</span> {}</p>", if ok { "pass" } else { "fail" }, if ok { "PASS" } else { "FAIL" }, esc(&v.words()));
    // The summary: every check in one table.
    s += "<h2>Checks</h2><table><thead><tr><th>Case</th><th>Check</th><th>Value</th><th>Limit</th><th>Result</th></tr></thead><tbody>";
    for c in runs {
        if let Err(e) = &c.results {
            let _ = write!(s, "<tr><td>{}</td><td colspan=\"3\">{}</td><td class=\"fail\">Error</td></tr>", esc(&c.name), esc(e));
        }
        for k in &c.checks {
            let val = k.value.map(|x| format!("{} {}", num(x), k.unit)).unwrap_or_default();
            let res = if k.error.is_some() { "Error" } else if k.pass { "Pass" } else { "Fail" };
            let _ = write!(s, "<tr><td>{}</td><td>{} · {}</td><td class=\"r\">{}</td><td>{}</td><td class=\"{}\">{res}</td></tr>",
                esc(&c.name), esc(&k.signal), esc(&k.kind), esc(val.trim()), esc(&k.limit), if k.pass && k.error.is_none() { "pass" } else { "fail" });
        }
    }
    s += "</tbody></table>";
    // Each case: what it set, how it started, its checks in words and its plots.
    for (c, case) in runs.iter().zip(runs.iter().map(|r| st.cases.iter().find(|k| k.name == r.name))) {
        let _ = write!(s, "<section class=\"case\"><h2>Case: {}</h2>", esc(&c.name));
        if let Some(k) = case {
            if !k.notes.trim().is_empty() {
                let _ = write!(s, "<p>{}</p>", esc(&k.notes));
            }
            let mut set: Vec<String> = k.set.iter().map(|(n, x)| format!("{n} = {}", x.as_str().map(String::from).unwrap_or_else(|| x.to_string()))).collect();
            for (b, ps) in &k.params {
                for (p, x) in ps {
                    set.push(format!("{b} › {p} = {}", x.as_str().map(String::from).unwrap_or_else(|| x.to_string())));
                }
            }
            let start = if k.from.is_empty() { "the model's start".to_string() } else { format!("the end of '{}'", k.from) };
            let _ = write!(s, "<p class=\"muted\">Starts at {} (t = {} s){}{}</p>", esc(&start), num(c.start),
                k.stop.map(|t| format!(", stops at {} s", num(t))).unwrap_or_default(),
                if set.is_empty() { String::new() } else { format!(". Values: {}", esc(&set.join(", "))) });
        }
        for n in &c.notes {
            let _ = write!(s, "<p class=\"muted\">{}</p>", esc(n));
        }
        let Ok(r) = &c.results else { s += "</section>"; continue };
        let checks: Vec<(&Check, &CheckResult)> = case.map(|k| k.checks.iter().zip(c.checks.iter()).collect()).unwrap_or_default();
        let mut sigs: Vec<&str> = vec![];
        for k in &c.checks {
            if !k.signal.is_empty() && !sigs.contains(&k.signal.as_str()) && series(r, &k.signal).is_some() {
                sigs.push(&k.signal);
            }
        }
        for sig in sigs {
            let mine: Vec<(&Check, &CheckResult)> = checks.iter().filter(|(_, x)| x.signal == sig && x.kind != "baseline").copied().collect();
            let env = saved.as_ref().and_then(|sv| baseline::envelope(&bdir, sv, &c.name, sig).ok());
            let _ = write!(s, "<h3>{}</h3>", esc(sig));
            for x in c.checks.iter().filter(|x| x.signal == sig) {
                let _ = write!(s, "<p class=\"{}\">{}</p>", if x.pass && x.error.is_none() { "pass" } else { "fail" }, esc(&x.text));
            }
            s += &plot(r, sig, &mine, env.as_ref());
        }
        s += "</section>";
    }
    // Where every value came from: the first case's list (they share the model), then any case's own.
    if let Some(first) = runs.iter().find(|c| !c.provenance.is_empty()) {
        s += "<h2>Where the values came from</h2><table><thead><tr><th>Value</th><th></th><th>Source</th><th>Reference</th><th>Set by</th></tr></thead><tbody>";
        for p in &first.provenance {
            let _ = write!(s, "<tr><td>{}</td><td class=\"r\">{} {}</td><td>{}</td><td>{}</td><td>{}</td></tr>", esc(&p.name), esc(&p.value), esc(&p.unit), esc(&p.source), esc(&p.reference), esc(&p.set_by));
        }
        s += "</tbody></table>";
        let own: Vec<String> = runs.iter().flat_map(|c| c.provenance.iter().filter(|p| p.set_by == "run").map(move |p| format!("{}: {} = {} {}", c.name, p.name, p.value, p.unit))).collect();
        if !own.is_empty() {
            let _ = write!(s, "<p class=\"muted\">Set by a case: {}.</p>", esc(&own.join("; ")));
        }
    }
    let files: Vec<_> = runs.iter().flat_map(|c| c.files.iter()).collect();
    if !files.is_empty() {
        s += "<h2>Input files</h2><table><thead><tr><th>Block</th><th>File</th><th>SHA-256</th></tr></thead><tbody>";
        let mut seen = vec![];
        for f in files {
            if !seen.contains(&(&f.block, &f.sha256)) {
                seen.push((&f.block, &f.sha256));
                let _ = write!(s, "<tr><td>{}</td><td>{}</td><td><code>{}</code></td></tr>", esc(&f.block), esc(&f.file), esc(&f.sha256));
            }
        }
        s += "</tbody></table>";
    }
    if let Some(sv) = &saved {
        let _ = write!(s, "<p class=\"muted\">Compared with the baseline in '{}' (made with engine {}): {}.</p>", esc(&st.baseline), esc(&sv.engine), esc(&sv.policy.words("")));
    }
    let _ = write!(s, "<footer>Datum Sim {} · the study file and this page together say what was run and what it gave.</footer></body></html>", env!("CARGO_PKG_VERSION"));
    s
}

/// Seconds since 1970 as "YYYY-MM-DD HH:MM UTC" (days to a civil date, H. Hinnant's method).
pub fn utc(secs: u64) -> String {
    let (d, r) = ((secs / 86_400) as i64, secs % 86_400);
    let z = d + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02} UTC", r / 3600, r % 3600 / 60)
}

/// Now, for a report's date line.
pub fn now() -> String {
    utc(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::study;

    #[test]
    fn dates_are_civil() {
        assert_eq!(utc(0), "1970-01-01 00:00 UTC");
        assert_eq!(utc(951_782_400), "2000-02-29 00:00 UTC");
        assert_eq!(utc(1_797_163_200 + 3_661), "2026-12-13 13:01 UTC");
    }

    #[test]
    fn ticks_are_round() {
        assert_eq!(ticks(0.0, 10.0), vec![0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
        assert_eq!(ticks(-1.0, 1.0), vec![-1.0, -0.5, 0.0, 0.5, 1.0]);
        let t: Vec<f64> = (0..10_000).map(|i| i as f64).collect();
        let y: Vec<f64> = t.iter().map(|x| (x / 100.0).sin()).collect();
        let p = thin(&t, &y, 600);
        assert!(p.len() <= 604 && p[0].0 == 0.0 && p.last().unwrap().0 == 9999.0);
        // The extremes survive the thinning.
        assert!(p.iter().any(|q| q.1 > 0.9999) && p.iter().any(|q| q.1 < -0.9999));
    }

    #[test]
    fn report_holds_the_verdict_the_checks_and_plots() {
        let probe = Study::parse(r#"{"model": "example:msd", "cases": [{"name": "a", "stop": 1}]}"#).unwrap();
        let runs = study::run(&probe, Path::new("."), None).unwrap();
        let signal_name = runs[0].results.as_ref().unwrap().chans.iter().find(|c| !c.probe).unwrap().name.clone();
        let text = r#"{"study": "Spring <test>", "notes": "A & B", "model": "example:msd", "cases": [
            {"name": "base", "stop": 10, "checks": [{"signal": "SIG", "kind": "peak", "max": 0.001}, {"signal": "SIG", "kind": "final", "min": 0}]},
            {"name": "stiff", "stop": 10, "set": {"k": 4}, "checks": [{"signal": "SIG", "kind": "settling", "max": 20}]}]}"#
            .replace("SIG", &signal_name);
        let st = Study::parse(&text).unwrap();
        let runs = study::run(&st, Path::new("."), None).unwrap();
        let h = html(&st, &runs, Path::new("."), "2026-12-13 12:00");
        let v = Verdict::of(&runs);
        assert_eq!((v.passed, v.failed), (2, 1), "{}", v.words());
        // Text is escaped, the verdict is there with every check, and each checked signal is drawn.
        assert!(h.starts_with("<!doctype html>") && h.ends_with("</html>"));
        assert!(h.contains("Spring &lt;test&gt;") && h.contains("A &amp; B") && !h.contains("<test>"));
        assert!(h.contains(">FAIL</span> 2 check(s) passed, 1 failed"));
        assert_eq!(h.matches("<td class=\"fail\">Fail</td>").count(), 1);
        assert_eq!(h.matches("<td class=\"pass\">Pass</td>").count(), 2);
        assert_eq!(h.matches("<svg class=\"plot\"").count(), 2, "one plot per case's checked signal");
        assert!(h.contains("class=\"lim bad\"") && h.contains("Values: k = 4"));
        assert!(h.contains("Where the values came from") && h.contains("2026-12-13 12:00"));
        // The same runs give the same page.
        assert_eq!(h, html(&st, &runs, Path::new("."), "2026-12-13 12:00"));
    }
}
