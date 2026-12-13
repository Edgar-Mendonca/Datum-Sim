//! Bundles (0.8.4): one `.dbundle` file (a zip) with everything a study needs to run again
//! anywhere: the study, the model, its input files, the baseline, and the results, checks and
//! verdict it gave, each file with its SHA-256 in `manifest.json`. Opening a bundle checks every
//! hash before anything runs, so a changed file is caught; the rerun's verdict is compared with
//! the recorded one.

use crate::model::{self, Diagram};
use crate::study::{self, CaseRun, FileRef, Study};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const FORMAT: &str = "datum-sim bundle 1";

pub fn sha256_hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Manifest {
    pub format: String,
    pub study: String,
    /// The engine that made it, and when (seconds since 1970, UTC).
    pub engine: String,
    pub created: u64,
    pub files: Vec<Entry>,
    /// The verdict when it was made, and each check's pass or fail by case.
    pub verdict: study::Verdict,
    pub checks: BTreeMap<String, Vec<bool>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
}

/// Every block parameter that names a file the model reads (From file, URDF robots), by path.
fn model_files(d: &mut Diagram, f: &mut dyn FnMut(&mut String)) {
    for b in d.blocks.iter_mut() {
        if b.kind != "ToFile" {
            if let Some(p) = b.params.get_mut("file") {
                if !p.trim().is_empty() {
                    f(p);
                }
            }
        }
        if let Some(s) = b.sub.as_mut() {
            model_files(s, f);
        }
    }
}

/// A unique name under `inputs/` for a file.
fn input_name(taken: &mut Vec<String>, p: &Path) -> String {
    let base = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "input".into());
    let mut name = format!("inputs/{base}");
    let mut k = 2;
    while taken.contains(&name) {
        name = format!("inputs/{k}-{base}");
        k += 1;
    }
    taken.push(name.clone());
    name
}

/// Write a bundle: the study (rewritten to point inside the bundle), its model, input files,
/// baseline, and these runs' results (`results/CASE.csv`), `summary.json` and the manifest.
pub fn write(st: &Study, dir: &Path, runs: &[CaseRun], out: &Path) -> Result<Manifest, String> {
    let mut files: Vec<(String, Vec<u8>)> = vec![];
    let mut taken = vec![];
    // The model, with the files it reads gathered under inputs/.
    let (mut m, mpath) = st.model(dir)?;
    let mdir = mpath.as_ref().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_else(|| dir.to_path_buf());
    let mut gathered: Vec<(String, Vec<u8>)> = vec![];
    let mut err = None;
    model_files(&mut m.root, &mut |p: &mut String| {
        let src = mdir.join(p.trim());
        match std::fs::read(&src) {
            Ok(b) => {
                let n = input_name(&mut taken, &src);
                gathered.push((n.clone(), b));
                // The model sits at the bundle's root, so its files are inputs/… from there.
                *p = n;
            }
            Err(e) => err = Some(format!("The model reads {}, which could not be read: {e}", src.display())),
        }
    });
    if let Some(e) = err {
        return Err(e);
    }
    files.push(("model.dsim".into(), model::to_json(&m).into_bytes()));
    files.extend(gathered);
    // The study, pointing at the bundle's own copies (input files with their hashes).
    let mut s = st.clone();
    s.model = "model.dsim".into();
    for c in s.cases.iter_mut() {
        for f in c.files.values_mut() {
            let src = dir.join(f.path());
            let b = std::fs::read(&src).map_err(|e| format!("Could not read the input file {}: {e}", src.display()))?;
            let n = input_name(&mut taken, &src);
            *f = FileRef::Hashed { file: n.clone(), sha256: sha256_hex(&b) };
            files.push((n, b));
        }
    }
    // The baseline, if the study has one.
    if !st.baseline.trim().is_empty() {
        let bd = dir.join(st.baseline.trim());
        let saved = crate::baseline::load(&bd)?;
        files.push(("baseline/baseline.json".into(), std::fs::read(bd.join(crate::baseline::FILE)).map_err(|e| e.to_string())?));
        for c in saved.cases.values() {
            let b = std::fs::read(bd.join(&c.file)).map_err(|e| format!("Could not read the baseline's {}: {e}", c.file))?;
            files.push((format!("baseline/{}", c.file), b));
        }
        s.baseline = "baseline".into();
    }
    files.push(("study.dstudy".into(), serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?.into_bytes()));
    // The results it gave.
    let mut names = BTreeMap::new();
    for c in runs {
        if let Ok(r) = &c.results {
            let cols = crate::api::pick(r, &st.signals)?;
            let f = format!("results/{}.csv", study::slug(&c.name));
            files.push((f.clone(), crate::compile::csv(r, &cols).into_bytes()));
            names.insert(c.name.clone(), f);
        }
    }
    files.push(("summary.json".into(), serde_json::to_string_pretty(&study::summary_json(&s, runs, &names)).unwrap_or_default().into_bytes()));
    let man = Manifest {
        format: FORMAT.into(),
        study: st.study.clone(),
        engine: env!("CARGO_PKG_VERSION").into(),
        created: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
        files: files.iter().map(|(p, b)| Entry { path: p.clone(), sha256: sha256_hex(b), bytes: b.len() as u64 }).collect(),
        verdict: study::Verdict::of(runs),
        checks: runs.iter().map(|c| (c.name.clone(), c.checks.iter().map(|k| k.pass).collect())).collect(),
    };
    // Write the zip (deflated), the manifest first.
    let f = std::fs::File::create(out).map_err(|e| format!("Could not write {}: {e}", out.display()))?;
    let mut z = zip::ZipWriter::new(f);
    let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut put = |p: &str, b: &[u8]| -> Result<(), String> {
        z.start_file(p, opt).map_err(|e| e.to_string())?;
        z.write_all(b).map_err(|e| e.to_string())
    };
    put("manifest.json", serde_json::to_string_pretty(&man).map_err(|e| e.to_string())?.as_bytes())?;
    for (p, b) in &files {
        put(p, b)?;
    }
    z.finish().map_err(|e| format!("Could not finish {}: {e}", out.display()))?;
    Ok(man)
}

/// An opened bundle: unpacked into its own folder, every hash checked.
pub struct Opened {
    pub dir: PathBuf,
    pub manifest: Manifest,
    pub study: Study,
}

impl Drop for Opened {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Unpack a bundle into a fresh folder and check every file against the manifest.
pub fn open(path: &Path) -> Result<Opened, String> {
    let f = std::fs::File::open(path).map_err(|e| format!("Could not open {}: {e}", path.display()))?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| format!("{} is not a bundle (a zip file): {e}", path.display()))?;
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("datum-sim-bundle-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not make {}: {e}", dir.display()))?;
    let mut opened = Opened { dir: dir.clone(), manifest: Manifest::default(), study: Study::default() };
    let mut got: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        if e.is_dir() {
            continue;
        }
        let name = e.name().map_err(|e| format!("A file name in the bundle cannot be read: {e}"))?.into_owned();
        // Only plain relative paths inside the folder.
        let Some(rel) = e.enclosed_name() else { return Err(format!("The bundle holds a file outside its folder ({name}).")) };
        let mut b = vec![];
        e.read_to_end(&mut b).map_err(|e| format!("Could not read {name} from the bundle: {e}"))?;
        let p = dir.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&p, &b).map_err(|e| format!("Could not unpack {name}: {e}"))?;
        got.insert(name, b);
    }
    let man: Manifest = serde_json::from_slice(got.get("manifest.json").ok_or("The bundle has no manifest.json.")?).map_err(|e| format!("The bundle's manifest is not valid: {e}"))?;
    if man.format != FORMAT {
        return Err(format!("This bundle is '{}'; this version reads '{FORMAT}'.", man.format));
    }
    for e in &man.files {
        let b = got.get(&e.path).ok_or_else(|| format!("The bundle is missing {}, which its manifest lists.", e.path))?;
        let h = sha256_hex(b);
        if h != e.sha256 {
            return Err(format!("The bundle's {} has changed since it was made (its SHA-256 is {h}, the manifest says {}).", e.path, e.sha256));
        }
    }
    if let Some(extra) = got.keys().find(|k| *k != "manifest.json" && !man.files.iter().any(|e| e.path == **k)) {
        return Err(format!("The bundle holds {extra}, which its manifest does not list."));
    }
    opened.study = Study::parse(&String::from_utf8_lossy(got.get("study.dstudy").ok_or("The bundle has no study.dstudy.")?))?;
    opened.manifest = man;
    Ok(opened)
}

/// How a rerun's checks compare with the recorded ones: (same verdict, words).
pub fn compare_verdict(man: &Manifest, runs: &[CaseRun]) -> (bool, String) {
    let now: BTreeMap<String, Vec<bool>> = runs.iter().map(|c| (c.name.clone(), c.checks.iter().map(|k| k.pass).collect())).collect();
    let v = study::Verdict::of(runs);
    if now == man.checks && v == man.verdict {
        return (true, format!("The rerun gives the recorded verdict ({}), made by Datum Sim {}.", man.verdict.words(), man.engine));
    }
    let mut diff = vec![];
    for (case, was) in &man.checks {
        match now.get(case) {
            None => diff.push(format!("case '{case}' did not run")),
            Some(is) if is != was => diff.push(format!("case '{case}': {} check(s) recorded passing, {} now", was.iter().filter(|x| **x).count(), is.iter().filter(|x| **x).count())),
            _ => {}
        }
    }
    (false, format!("The rerun's verdict ({}) differs from the recorded one ({}, Datum Sim {}): {}.", v.words(), man.verdict.words(), man.engine, if diff.is_empty() { "the counts differ".into() } else { diff.join("; ") }))
}

/// The manifest as JSON (for the session's answers).
pub fn manifest_json(m: &Manifest) -> Value {
    json!({ "study": m.study, "engine": m.engine, "created": m.created, "verdict": m.verdict, "files": m.files.len() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Session;
    use serde_json::json;

    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("datum-bundle-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A model that plays a CSV file through a gain into a scope, saved next to a study.
    fn setup(d: &Path) -> PathBuf {
        let mut s = Session::new();
        s.handle(&json!({ "cmd": "add", "kind": "FromFile", "name": "Data", "params": { "file": "model-data.csv" } })).unwrap();
        s.handle(&json!({ "cmd": "add", "kind": "Gain", "name": "Twice", "params": { "k": "2" } })).unwrap();
        s.handle(&json!({ "cmd": "add", "kind": "Scope", "name": "Scope" })).unwrap();
        s.handle(&json!({ "cmd": "connect", "from": "Data", "to": "Twice" })).unwrap();
        s.handle(&json!({ "cmd": "connect", "from": "Twice", "to": "Scope" })).unwrap();
        s.set_sim(&json!({ "stop": 2 })).unwrap();
        s.save(&d.join("play.dsim")).unwrap();
        std::fs::write(d.join("model-data.csv"), "time,u\n0,0\n2,2\n").unwrap();
        std::fs::write(d.join("ramp.csv"), "time,u\n0,0\n2,4\n").unwrap();
        let st = json!({ "study": "Playback", "model": "play.dsim", "signals": ["Twice"],
            "inputs": { },
            "cases": [
                { "name": "model's file", "checks": [ { "signal": "Twice", "kind": "final", "min": 3.99, "max": 4.01 } ] },
                { "name": "steeper", "files": { "Data": "ramp.csv" }, "checks": [ { "signal": "Twice", "kind": "final", "min": 7.99, "max": 8.01 }, { "signal": "Twice", "kind": "peak", "max": 5 } ] } ] });
        let p = d.join("play.dstudy");
        std::fs::write(&p, serde_json::to_string_pretty(&st).unwrap()).unwrap();
        p
    }

    /// Made in one folder, rerun from the bundle alone in another: the same verdict (a pass and a
    /// deliberate failure), the inputs hashed, provenance recorded.
    #[test]
    fn a_bundle_reruns_to_the_same_verdict() {
        let d = tmp("make");
        let p = setup(&d);
        let st = Study::load(&p).unwrap();
        let runs = study::run(&st, &d, None).unwrap();
        assert!(runs.iter().all(|r| r.results.is_ok()), "{:?}", runs.iter().map(|r| r.results.as_ref().err()).collect::<Vec<_>>());
        assert_eq!(runs[1].files[0].sha256, sha256_hex(b"time,u\n0,0\n2,4\n"));
        assert!(runs[0].provenance.iter().all(|v| v.source == "default"));
        let out = d.join("play.dbundle");
        let man = write(&st, &d, &runs, &out).unwrap();
        assert_eq!((man.verdict.passed, man.verdict.failed), (2, 1));
        assert!(man.files.iter().any(|e| e.path == "inputs/model-data.csv") && man.files.iter().any(|e| e.path == "inputs/ramp.csv"));
        // Elsewhere, with the original folder gone.
        let away = tmp("away");
        std::fs::copy(&out, away.join("play.dbundle")).unwrap();
        std::fs::remove_dir_all(&d).unwrap();
        let o = open(&away.join("play.dbundle")).unwrap();
        let again = study::run(&o.study, &o.dir, None).unwrap();
        let (same, words) = compare_verdict(&o.manifest, &again);
        assert!(same, "{words}");
        // The bundled study names its files with their hashes, and the results are there.
        assert!(matches!(&o.study.cases[1].files["Data"], FileRef::Hashed { file, .. } if file == "inputs/ramp.csv"));
        let csv = std::fs::read_to_string(o.dir.join("results/steeper.csv")).unwrap();
        assert!(csv.trim_end().ends_with(",8"), "{csv}");
        let unpacked = o.dir.clone();
        drop(o);
        assert!(!unpacked.exists(), "the unpacked folder is removed");
        let _ = std::fs::remove_dir_all(&away);
    }

    /// A changed file is caught by its hash: inside a bundle before anything runs, and in a
    /// study that names a file's hash.
    #[test]
    fn a_changed_file_is_caught() {
        let d = tmp("tamper");
        let p = setup(&d);
        let st = Study::load(&p).unwrap();
        let runs = study::run(&st, &d, None).unwrap();
        let out = d.join("play.dbundle");
        write(&st, &d, &runs, &out).unwrap();
        // Copy the bundle with inputs/ramp.csv changed.
        let mut src = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
        let bad = d.join("bad.dbundle");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&bad).unwrap());
        for i in 0..src.len() {
            let mut e = src.by_index(i).unwrap();
            let name = e.name().unwrap().into_owned();
            let mut b = vec![];
            e.read_to_end(&mut b).unwrap();
            if name == "inputs/ramp.csv" {
                b = b"time,u\n0,0\n2,5\n".to_vec();
            }
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(&b).unwrap();
        }
        z.finish().unwrap();
        let e = open(&bad).err().unwrap();
        assert!(e.contains("inputs/ramp.csv has changed"), "{e}");
        // A study file that names the hash.
        let mut st2 = st.clone();
        st2.cases[1].files.insert("Data".into(), FileRef::Hashed { file: "ramp.csv".into(), sha256: sha256_hex(b"time,u\n0,0\n2,4\n") });
        assert!(study::run(&st2, &d, None).unwrap()[1].results.is_ok());
        std::fs::write(d.join("ramp.csv"), "time,u\n0,0\n2,6\n").unwrap();
        let r = study::run(&st2, &d, None).unwrap();
        assert!(r[1].results.as_ref().err().unwrap().contains("has changed since the study was made"));
        assert!(open(&d.join("play.dstudy")).err().unwrap().contains("not a bundle"));
        // The verdict comparison names what moved.
        let o = open(&out).unwrap();
        let mut again = study::run(&o.study, &o.dir, None).unwrap();
        again[1].checks[1].pass = true;
        let (same, words) = compare_verdict(&o.manifest, &again);
        assert!(!same && words.contains("case 'steeper'"), "{words}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn sha256_known_answers() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
