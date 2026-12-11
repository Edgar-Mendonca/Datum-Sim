//! The support matrix (0.6.12): what ships, what is checked against a known answer, what is only
//! unit-tested, and what is planned, generated from the source so `docs/SUPPORT.md` and the
//! README's facts cannot drift from the app. `cargo run -p datum-core --example support` writes
//! them; the test `support_is_current` fails when they are out of date.
//!
//! The rules, kept simple so anyone can check them:
//! - **Verified:** a test in `verify.rs` (blocks and models) or `solve.rs` (solver conformance)
//!   names the block's kind, or an example that uses it, and checks a known answer.
//! - **Unit-tested:** a test in another module of the engine names it.
//! - **Shipped:** in the library; the robustness tests (`hardening.rs`) still run every block
//!   with random parameters, but nothing checks its numbers yet.
//! - **Validated** (against measured data or an independent tool): none yet; stage V brings it.
//! - **Planned:** the dimmed blocks of the library and the register of planned features
//!   (`ui/src/features.ts`), with the release each arrives in.

use crate::blocks::library;
use crate::model::{Diagram, SOLVERS};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

/// A planned feature from the window's register.
#[derive(Debug, Clone, PartialEq)]
pub struct Planned {
    pub label: String,
    pub v: String,
    pub what: String,
}

/// The planned features in `ui/src/features.ts`: every `f("id", "tab", "group", "v", "label", "icon", "what"…)`.
pub fn planned_from_ts(ts: &str) -> Vec<Planned> {
    ts.lines()
        .filter_map(|l| {
            let l = l.trim_start();
            let l = l.strip_prefix("f(")?;
            let q = literals(l);
            (q.len() >= 7).then(|| Planned { label: q[4].clone(), v: q[3].clone(), what: q[6].clone() })
        })
        .collect()
}

/// The double-quoted string literals of some source text (an escaped character is kept, its backslash dropped).
fn literals(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur: Option<String> = None;
    let mut esc = false;
    for ch in s.chars() {
        match &mut cur {
            None if ch == '"' => cur = Some(String::new()),
            None => {}
            Some(t) if esc => {
                t.push(ch);
                esc = false;
            }
            Some(_) if ch == '\\' => esc = true,
            Some(_) if ch == '"' => out.push(cur.take().unwrap()),
            Some(t) => t.push(ch),
        }
    }
    out
}

/// The tests of a source file: (name, the literals of its body).
fn tests_of(src: &str) -> Vec<(String, BTreeSet<String>)> {
    let Some(i) = src.find("#[cfg(test)]") else { return vec![] };
    let parts: Vec<&str> = src[i..].split("#[test]").skip(1).collect();
    parts
        .iter()
        .filter_map(|p| {
            let f = p.find("fn ")?;
            let name: String = p[f + 3..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            Some((name, literals(p).into_iter().collect()))
        })
        .collect()
}

fn kinds_of(d: &Diagram, out: &mut BTreeSet<String>) {
    for b in &d.blocks {
        out.insert(b.kind.clone());
        if let Some(s) = &b.sub {
            kinds_of(s, out);
        }
    }
}

/// What the tests say about each block kind, solver and example.
struct Facts {
    /// kind → [verification tests naming it, verification tests of an example using it, unit tests]
    blocks: BTreeMap<String, [BTreeSet<String>; 3]>,
    solvers: BTreeMap<String, BTreeSet<String>>,
    examples: BTreeMap<String, BTreeSet<String>>,
    nverify: usize,
}

/// `srcs`: (file name, text) of every engine source file.
fn facts(srcs: &[(String, String)]) -> Facts {
    let kinds: BTreeSet<String> = library().iter().map(|d| d.kind.to_string()).collect();
    let mut ex_kinds: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for id in crate::examples::list().iter().map(|e| e.id).chain(crate::examples::STARTERS) {
        if let Some(m) = crate::examples::get(id) {
            let mut k = BTreeSet::new();
            kinds_of(&m.root, &mut k);
            ex_kinds.insert(id.to_string(), k);
        }
    }
    let mut f = Facts { blocks: BTreeMap::new(), solvers: BTreeMap::new(), examples: BTreeMap::new(), nverify: 0 };
    for (file, text) in srcs {
        // The robustness tests run every block with random parameters; they check no numbers.
        if file == "hardening.rs" {
            continue;
        }
        let verifying = file == "verify.rs" || file == "solve.rs";
        for (name, lits) in tests_of(text) {
            let label = format!("{}::{name}", file.trim_end_matches(".rs"));
            if verifying {
                f.nverify += 1;
            }
            let used: BTreeSet<String> = lits.iter().filter(|l| kinds.contains(*l)).cloned().collect();
            let mut in_ex = BTreeSet::new();
            for l in &lits {
                if let Some(k) = ex_kinds.get(l) {
                    in_ex.extend(k.iter().cloned());
                    if verifying {
                        f.examples.entry(l.clone()).or_default().insert(label.clone());
                    }
                }
                if verifying && SOLVERS.iter().any(|s| s.0 == l) {
                    f.solvers.entry(l.clone()).or_default().insert(label.clone());
                }
            }
            for (set, slot) in [(used, if verifying { 0 } else { 2 }), (in_ex, if verifying { 1 } else { 2 })] {
                for k in set {
                    f.blocks.entry(k).or_default()[slot].insert(label.clone());
                }
            }
        }
    }
    f
}

fn tests_list(t: &BTreeSet<String>) -> String {
    let v: Vec<String> = t.iter().take(3).map(|x| format!("`{x}`")).collect();
    if t.len() > 3 {
        format!("{} and {} more", v.join(", "), t.len() - 3)
    } else {
        v.join(", ")
    }
}

/// Order a version string ("0.10.1", "later") for sorting.
fn vkey(v: &str) -> Vec<u32> {
    let k: Vec<u32> = v.split('.').map(|p| p.parse().unwrap_or(u32::MAX)).collect();
    if k.iter().all(|x| *x == u32::MAX) {
        vec![u32::MAX]
    } else {
        k
    }
}

/// (docs/SUPPORT.md, the README's facts block) from the engine's source and the planned register.
pub fn generate(srcs: &[(String, String)], planned: &[Planned]) -> (String, String) {
    let f = facts(srcs);
    let lib = library();
    // Notes do not simulate anything, so they are not counted.
    let shipped: Vec<_> = lib.iter().filter(|d| d.planned.is_empty() && d.cat != "Annotations").collect();
    let mut cats: Vec<&str> = vec![];
    for d in &shipped {
        if !cats.contains(&d.cat) {
            cats.push(d.cat);
        }
    }
    // 3 verified, 2 in a verified example, 1 unit-tested, 0 shipped
    let status = |k: &str| f.blocks.get(k).and_then(|x| x.iter().position(|t| !t.is_empty())).map_or(0, |i| 3 - i as i32);
    let count = |c: &str, s: i32| shipped.iter().filter(|d| d.cat == c && status(d.kind) == s).count();
    let exs = crate::examples::list();
    let exs: Vec<_> = exs.iter().filter(|e| e.id != "blank").collect();
    let n = |st: i32| shipped.iter().filter(|d| status(d.kind) == st).count();

    let mut s = String::new();
    let w = &mut s;
    let _ = writeln!(w, "# Datum Sim: support matrix\n");
    let _ = writeln!(w, "Generated from the source by `cargo run -p datum-core --example support`; do not edit by hand. `cargo test` fails when this page no longer matches the app.\n");
    let _ = writeln!(w, "**What the words mean**");
    let _ = writeln!(w, "- **Verified**: a verification test (`crates/core/src/verify.rs` for blocks and models, `solve.rs` for the solvers) builds the block and checks the result against a known answer: a closed form, a conservation law or a textbook value.");
    let _ = writeln!(w, "- **In a verified example**: a verification test runs a worked example that uses the block and checks the example's answer; the block has no test of its own yet.");
    let _ = writeln!(w, "- **Unit-tested**: a test in the block's own module checks it, but no whole-model known answer yet.");
    let _ = writeln!(w, "- **Shipped**: in the library and run by the robustness tests (every block with random parameters must give an answer or a clear error, never a crash), but no test checks its numbers yet.");
    let _ = writeln!(w, "- **Validated** against measured data or an independent tool: **none yet**. Stage V of the roadmap brings published reference cases.");
    let _ = writeln!(w, "- **Planned**: shown dimmed in the window, with the release it is planned for.\n");
    let _ = writeln!(w, "## Summary\n");
    let _ = writeln!(w, "{} blocks in {} groups: {} verified, {} in a verified example, {} unit-tested, {} shipped. {} solvers, {} worked examples, {} verification tests.\n", shipped.len(), cats.len(), n(3), n(2), n(1), n(0), SOLVERS.len(), exs.len(), f.nverify);
    let _ = writeln!(w, "| Group | Blocks | Verified | In a verified example | Unit-tested | Shipped |\n| --- | ---: | ---: | ---: | ---: | ---: |");
    for c in &cats {
        let _ = writeln!(w, "| {c} | {} | {} | {} | {} | {} |", (0..4).map(|k| count(c, k)).sum::<usize>(), count(c, 3), count(c, 2), count(c, 1), count(c, 0));
    }
    let _ = writeln!(w, "\n## Blocks\n");
    for c in &cats {
        let _ = writeln!(w, "### {c}\n\n| Block | Kind | Status | Checked by |\n| --- | --- | --- | --- |");
        for d in shipped.iter().filter(|d| d.cat == *c) {
            let st = status(d.kind);
            let by = f.blocks.get(d.kind).filter(|_| st > 0).map_or(String::new(), |x| tests_list(&x[(3 - st) as usize]));
            let st = ["Shipped", "Unit-tested", "In a verified example", "Verified"][st as usize];
            let _ = writeln!(w, "| {} | `{}` | {st} | {by} |", d.name, d.kind);
        }
        let _ = writeln!(w);
    }
    let _ = writeln!(w, "## Solvers\n\n| Solver | Setting | Status | Checked by |\n| --- | --- | --- | --- |");
    for (id, name) in SOLVERS {
        let t = f.solvers.get(*id).cloned().unwrap_or_default();
        let _ = writeln!(w, "| {name} | `{id}` | {} | {} |", if t.is_empty() { "Shipped" } else { "Verified" }, tests_list(&t));
    }
    let _ = writeln!(w, "\n## Worked examples\n\nEvery example is run by the tests (`verify::examples_run`).\n\n| Example | Topic | Status | Checked by |\n| --- | --- | --- | --- |");
    for e in &exs {
        let t = f.examples.get(e.id).cloned().unwrap_or_default();
        let _ = writeln!(w, "| {} (`{}`) | {} | {} | {} |", e.name, e.id, e.topic, if t.is_empty() { "Runs" } else { "Verified" }, tests_list(&t));
    }
    let mut plan: Vec<Planned> = planned.to_vec();
    for d in lib.iter().filter(|d| !d.planned.is_empty()) {
        plan.push(Planned { label: format!("{} block", d.name), v: d.planned.to_string(), what: d.what.to_string() });
    }
    plan.sort_by(|a, b| vkey(&a.v).cmp(&vkey(&b.v)).then(a.label.cmp(&b.label)));
    let _ = writeln!(w, "\n## Planned\n\nFrom the register of planned features (`ui/src/features.ts`) and the library's dimmed blocks; the order and stages are in `docs/ROADMAP.md`.\n\n| Release | Feature | What |\n| --- | --- | --- |");
    for p in &plan {
        let _ = writeln!(w, "| {} | {} | {} |", p.v, p.label, p.what.replace('|', "\\|"));
    }

    let mut r = String::new();
    let _ = writeln!(r, "**{} blocks** in {} groups, **{} solvers** and **{} worked examples**. {} blocks have their own known-answer test, {} more are checked inside a verified example and {} more have unit tests only; see the [support matrix](docs/SUPPORT.md) for each block, solver and example, and what is planned.\n", shipped.len(), cats.len(), SOLVERS.len(), exs.len(), n(3), n(2), n(1));
    let _ = writeln!(r, "| Group | Blocks |\n| --- | --- |");
    for c in &cats {
        let names: Vec<&str> = shipped.iter().filter(|d| d.cat == *c).map(|d| d.name).collect();
        let _ = writeln!(r, "| {c} | {} |", names.join(", "));
    }
    (s, r)
}

pub const START: &str = "<!-- facts:start (generated: cargo run -p datum-core --example support) -->";
pub const END: &str = "<!-- facts:end -->";

/// The README with its facts block replaced.
pub fn splice(readme: &str, facts: &str) -> Result<String, String> {
    let a = readme.find(START).ok_or("README.md has no facts:start marker")?;
    let b = readme.find(END).ok_or("README.md has no facts:end marker")?;
    if b < a {
        return Err("README.md: the facts markers are out of order".into());
    }
    Ok(format!("{}{START}\n{facts}{}", &readme[..a], &readme[b..]))
}

/// Everything the generator reads, from the repository at `root`.
pub fn read(root: &Path) -> Result<(Vec<(String, String)>, Vec<Planned>), String> {
    let dir = root.join("crates/core/src");
    let mut srcs = vec![];
    let mut names: Vec<_> = std::fs::read_dir(&dir).map_err(|e| e.to_string())?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "rs")).collect();
    names.sort();
    for p in names {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if name == "support.rs" {
            continue;
        }
        srcs.push((name, std::fs::read_to_string(&p).map_err(|e| e.to_string())?));
    }
    let ts = std::fs::read_to_string(root.join("ui/src/features.ts")).map_err(|e| e.to_string())?;
    Ok((srcs, planned_from_ts(&ts)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn reads_literals_and_planned() {
        assert_eq!(literals(r#"a("x", "y \"z\"") "#), vec!["x".to_string(), "y \"z\"".to_string()]);
        let p = planned_from_ts("  f(\"fmuimp\", \"model\", \"Exchange\", \"0.11.1\", \"FMU Import\", \"import\", \"Run an FMU.\"),\n  // f(\"no\")\n");
        assert_eq!(p, vec![Planned { label: "FMU Import".into(), v: "0.11.1".into(), what: "Run an FMU.".into() }]);
        assert!(vkey("0.9.1") < vkey("0.10.1") && vkey("0.13.3") < vkey("later"));
    }

    /// The generated pages match the app: run the generator after adding blocks, tests or plans.
    #[test]
    fn support_is_current() {
        let (srcs, planned) = read(&root()).unwrap();
        let (support, facts) = generate(&srcs, &planned);
        // A Windows checkout may turn line ends into CRLF; compare the text, not the line ends.
        let lf = |p: &str| std::fs::read_to_string(root().join(p)).unwrap_or_default().replace("\r\n", "\n");
        let now = lf("docs/SUPPORT.md");
        let readme = lf("README.md");
        let fresh = "out of date: run `cargo run -p datum-core --example support`";
        assert!(now == support, "docs/SUPPORT.md is {fresh}");
        assert!(splice(&readme, &facts).unwrap() == readme, "README.md's facts are {fresh}");
        // The family site's page (docs/site.json) quotes the same counts.
        let site = std::fs::read_to_string(root().join("docs/site.json")).unwrap();
        let nb = library().iter().filter(|d| d.planned.is_empty() && d.cat != "Annotations").count();
        let ne = crate::examples::list().iter().filter(|e| e.id != "blank").count();
        assert!(site.contains(&format!("{nb} blocks")), "docs/site.json should say {nb} blocks");
        assert!(site.contains(&format!("{ne} examples")), "docs/site.json should say {ne} examples");
    }

    /// The numbers mean what they say: the mass–spring–damper's blocks are verified, every
    /// solver is, and planned blocks are not counted as shipped.
    #[test]
    fn matrix_facts() {
        let (srcs, planned) = read(&root()).unwrap();
        let f = facts(&srcs);
        for k in ["Integrator", "Gain", "Sum", "Step", "TransferFcn", "Backlash"] {
            assert!(f.blocks.get(k).is_some_and(|x| !x[0].is_empty()), "{k} should be verified");
        }
        for (id, _) in SOLVERS {
            assert!(f.solvers.contains_key(*id), "solver {id} should be verified");
        }
        let (s, _) = generate(&srcs, &planned);
        assert!(s.contains("| 0.11.1 | FMU Import |") && !s.contains("| FMU | `FMU` |"));
    }
}
