//! Write docs/SUPPORT.md and the README's facts from the source (0.6.12):
//! `cargo run -p datum-core --example support`.
use datum_core::support;
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (srcs, planned) = support::read(&root).unwrap_or_else(|e| panic!("{e}"));
    let (page, facts) = support::generate(&srcs, &planned);
    std::fs::write(root.join("docs/SUPPORT.md"), page).unwrap();
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    std::fs::write(root.join("README.md"), support::splice(&readme, &facts).unwrap_or_else(|e| panic!("{e}"))).unwrap();
    println!("wrote docs/SUPPORT.md and README.md's facts");
}
