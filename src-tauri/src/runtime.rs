//! The Python runtime pack (copied from Datum Sim): embeddable CPython with numpy, SciPy and
//! python-control, unpacked from `runtime.zip` (inside every installer) into the user's data folder
//! (`runtime/N`, N from py/runtime.txt). It is unpacked again only when N changes.
use serde_json::json;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager};

pub fn number() -> u32 {
    include_str!("../../py/runtime.txt").trim().parse().unwrap_or(1)
}

/// Where the installed runtime's python.exe is (or will be, once unpacked), without unpacking.
pub fn expected(app: &AppHandle) -> Option<PathBuf> {
    if !cfg!(windows) || cfg!(debug_assertions) {
        return None;
    }
    root(app).map(|r| r.join(number().to_string()).join("python.exe"))
}

fn root(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_local_data_dir().ok().map(|d| d.join("runtime"))
}

fn status(app: &AppHandle, text: &str) {
    let _ = app.emit("engine", json!({ "versions": null, "error": null, "status": text }));
}

/// Unpacks a runtime zip into `dest` (a fresh folder); `progress` gets whole percents.
fn unzip(zip: &Path, dest: &Path, progress: &dyn Fn(usize)) -> Result<(), String> {
    let f = std::fs::File::open(zip).map_err(|e| e.to_string())?;
    let mut a = zip::ZipArchive::new(f).map_err(|e| format!("The Python runtime file is damaged: {e}"))?;
    let n = a.len();
    for i in 0..n {
        let mut file = a.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = file.enclosed_name() else { continue };
        let out = dest.join(rel);
        if file.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        } else {
            if let Some(p) = out.parent() {
                std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            let mut w = std::fs::File::create(&out).map_err(|e| e.to_string())?;
            std::io::copy(&mut file, &mut w).map_err(|e| e.to_string())?;
        }
        if i % 400 == 0 {
            progress(i * 100 / n.max(1));
        }
    }
    Ok(())
}

/// The bundled python.exe, preparing the runtime first if needed. None on other systems and in
/// development, where the Python on the PATH is used.
pub fn python(app: &AppHandle) -> Result<Option<PathBuf>, String> {
    if !cfg!(windows) || cfg!(debug_assertions) {
        return Ok(None);
    }
    let root = root(app).ok_or("No data folder for the Python runtime.")?;
    let bundled = app.path().resource_dir().ok().map(|r| r.join("runtime.zip")).filter(|p| p.exists());
    let works = |exe: &Path| -> Result<(), String> {
        let mut cmd = std::process::Command::new(exe);
        cmd.args(["-c", "import numpy, scipy, control"]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let o = cmd.output().map_err(|e| format!("the new runtime's Python did not start: {e}"))?;
        if o.status.success() { Ok(()) } else { Err(format!("the new runtime's Python could not load its libraries: {}", String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or(""))) }
    };
    install(&root, number(), bundled.as_deref(), &works, &|p| status(app, &format!("Preparing the Python engine (first start only)… {p}%"))).map(Some)
}

/// Install runtime `n` under `root` from `zip` (0.9.6, audit SIM-13). The zip is unpacked into a
/// staging folder of this process, checked (`works` runs the new Python), and only then renamed
/// into place; the zip and older runtimes are removed after that, keeping the newest older one
/// as a fallback. A failure leaves the zip and every working runtime as they were. A lock file
/// keeps two app starts from unpacking at once; a lock older than ten minutes is stale.
pub fn install(root: &Path, n: u32, zip: Option<&Path>, works: &dyn Fn(&Path) -> Result<(), String>, progress: &dyn Fn(usize)) -> Result<PathBuf, String> {
    let dir = root.join(n.to_string());
    let exe = dir.join("python.exe");
    if exe.exists() {
        // A reinstall can bring the zip back; it is not needed.
        if let Some(z) = zip {
            let _ = std::fs::remove_file(z);
        }
        return Ok(exe);
    }
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let lock = root.join(".unpacking");
    let t0 = std::time::Instant::now();
    loop {
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&lock) {
            Ok(_) => break,
            Err(_) => {
                // Another start is unpacking: wait for it, or take over a stale lock.
                if exe.exists() {
                    return Ok(exe);
                }
                let old = std::fs::metadata(&lock).and_then(|m| m.modified()).ok().and_then(|m| m.elapsed().ok()).is_some_and(|a| a.as_secs() > 600);
                if old || t0.elapsed().as_secs() > 600 {
                    let _ = std::fs::remove_file(&lock);
                    continue;
                }
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
        }
    }
    let r = (|| {
        if exe.exists() {
            return Ok(exe.clone());
        }
        let zip = zip.ok_or("The Python engine is missing. Download the installer again from the Datum Sim releases page and run it.")?;
        let tmp = root.join(format!("{n}.part-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let staged = unzip(zip, &tmp, progress).and_then(|_| {
            if !tmp.join("python.exe").exists() {
                return Err("the runtime file has no python.exe".to_string());
            }
            works(&tmp.join("python.exe"))
        });
        if let Err(e) = staged {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(format!("Could not set up the Python runtime ({e}). The installer's copy is kept: restart Datum Sim to try again, or reinstall it."));
        }
        std::fs::rename(&tmp, &dir).map_err(|e| {
            let _ = std::fs::remove_dir_all(&tmp);
            format!("Could not set up the Python runtime: {e}")
        })?;
        // Done and checked: the zip is no longer needed (the next installer brings it again), and
        // older runtimes go, except the newest one as a fallback.
        let _ = std::fs::remove_file(zip);
        let mut older: Vec<(u32, PathBuf)> = std::fs::read_dir(root).into_iter().flatten().flatten()
            .filter_map(|e| e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()).filter(|k| *k != n).map(|k| (k, e.path()))).collect();
        older.sort();
        older.pop();
        for (_, p) in older {
            let _ = std::fs::remove_dir_all(p);
        }
        for e in std::fs::read_dir(root).into_iter().flatten().flatten() {
            if e.file_name().to_string_lossy().contains(".part") {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
        Ok(exe.clone())
    })();
    let _ = std::fs::remove_file(&lock);
    r
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    #[test]
    fn unzip_keeps_folders_and_refuses_paths_outside() {
        let dir = std::env::temp_dir().join("datum-sim-unzip-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let zip = dir.join("rt.zip");
        let mut w = zip::ZipWriter::new(std::fs::File::create(&zip).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        for (name, text) in [("python.exe", "py"), ("Lib/site-packages/numpy/__init__.py", "np"), ("../evil.txt", "x")] {
            w.start_file(name, o).unwrap();
            w.write_all(text.as_bytes()).unwrap();
        }
        w.finish().unwrap();
        let out = dir.join("out");
        let seen = std::cell::Cell::new(false);
        super::unzip(&zip, &out, &|_| seen.set(true)).unwrap();
        assert_eq!(std::fs::read_to_string(out.join("Lib/site-packages/numpy/__init__.py")).unwrap(), "np");
        assert!(out.join("python.exe").exists() && seen.get());
        assert!(!dir.join("evil.txt").exists(), "entries outside the folder are skipped");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn runtime_zip(path: &std::path::Path, with_exe: bool) {
        let mut w = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        if with_exe {
            w.start_file("python.exe", o).unwrap();
            w.write_all(b"py").unwrap();
        }
        w.start_file("Lib/site-packages/numpy/__init__.py", o).unwrap();
        w.write_all(b"np").unwrap();
        w.finish().unwrap();
    }

    /// 0.9.6 (audit SIM-13): a checked install replaces runtime 3 by 5 and keeps 4 as the
    /// fallback; a failed check leaves the zip and the old runtimes as they were.
    #[test]
    fn install_is_staged_checked_and_kept_on_failure() {
        let root = std::env::temp_dir().join(format!("datum-sim-rt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for k in [3, 4] {
            std::fs::create_dir_all(root.join(k.to_string())).unwrap();
            std::fs::write(root.join(k.to_string()).join("python.exe"), "old").unwrap();
        }
        let zip = root.join("runtime.zip");
        // A failing check: nothing changes but the staging folder, which goes.
        runtime_zip(&zip, true);
        let e = super::install(&root, 5, Some(&zip), &|_| Err("no numpy".into()), &|_| {}).unwrap_err();
        assert!(e.contains("no numpy") && e.contains("kept"), "{e}");
        assert!(zip.exists() && root.join("3").exists() && root.join("4").exists() && !root.join("5").exists());
        assert!(std::fs::read_dir(&root).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().contains(".part")));
        // A zip without python.exe fails the same way.
        let bad = root.join("bad.zip");
        runtime_zip(&bad, false);
        assert!(super::install(&root, 5, Some(&bad), &|_| Ok(()), &|_| {}).unwrap_err().contains("no python.exe"));
        // A good one: 5 is in place, the zip is gone, 4 is kept, 3 is removed, no lock is left.
        let exe = super::install(&root, 5, Some(&zip), &|p| if p.exists() { Ok(()) } else { Err("missing".into()) }, &|_| {}).unwrap();
        assert_eq!(exe, root.join("5").join("python.exe"));
        assert!(exe.exists() && !zip.exists() && root.join("4").exists() && !root.join("3").exists() && !root.join(".unpacking").exists());
        // Installed already: nothing to do.
        assert_eq!(super::install(&root, 5, None, &|_| Err("not run".into()), &|_| {}).unwrap(), exe);
        // A stale lock (older than ten minutes) does not block a new install.
        std::fs::write(root.join(".unpacking"), "").unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        std::fs::File::options().write(true).open(root.join(".unpacking")).unwrap().set_modified(old).unwrap();
        runtime_zip(&zip, true);
        assert!(super::install(&root, 6, Some(&zip), &|_| Ok(()), &|_| {}).unwrap().exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
