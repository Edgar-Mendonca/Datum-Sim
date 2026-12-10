//! Runs every example and prints a small picture of its result (the first two signals it logs, 120
//! even steps) for the File page's tiles: cargo run --release -p datum-core --example thumbs > ui/src/thumbs.json
//! Run it again when an example changes; a test checks every example has one.
use datum_core::{compile, examples};
use std::collections::BTreeMap;

const N: usize = 120;

/// Four significant figures are plenty for a 200-pixel picture and keep the file small.
fn round(v: f64) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return 0.0;
    }
    let p = 10f64.powi(3 - v.abs().log10().floor() as i32);
    (v * p).round() / p
}

fn main() {
    // Examples with a setup script run it, as in the app (0.6.11): DATUM_PYTHON or python3.
    let py = std::env::var_os("DATUM_PYTHON").map(std::path::PathBuf::from).unwrap_or_else(|| (if cfg!(windows) { "python" } else { "python3" }).into());
    datum_core::setup::set_python(py, std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../py/setup_runner.py"));
    let mut out = BTreeMap::new();
    for ex in examples::list() {
        if ex.id == "blank" {
            continue;
        }
        let m = examples::get(ex.id).unwrap();
        let r = compile::simulate(&m, None, &BTreeMap::new()).unwrap_or_else(|e| panic!("{}: {e:?}", ex.id));
        let (t0, t1) = (r.t[0], *r.t.last().unwrap());
        let ks: Vec<usize> = (0..r.chans.len()).filter(|&k| !r.chans[k].probe).take(2).collect();
        let mut j = 0;
        let mut ys = vec![Vec::with_capacity(N); ks.len()];
        for i in 0..N {
            let t = t0 + (t1 - t0) * i as f64 / (N - 1) as f64;
            while j + 1 < r.t.len() && r.t[j + 1] <= t {
                j += 1;
            }
            for (s, &k) in ks.iter().enumerate() {
                ys[s].push(round(r.y[k][j]));
            }
        }
        out.insert(ex.id, serde_json::json!({ "t0": t0, "t1": t1, "y": ys }));
        eprintln!("{}", ex.id);
    }
    println!("{}", serde_json::to_string(&out).unwrap());
}
