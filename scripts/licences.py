"""Licences of what the app ships beyond Rust (0.9.10; `cargo deny` checks the Rust crates).

    python scripts/licences.py npm                      the window's packages (package-lock.json)
    python scripts/licences.py python SITE_PACKAGES     the bundled Python's packages
    python scripts/licences.py all SITE_PACKAGES --md docs/THIRD-PARTY.md   both, written as a page

Every package must be under a licence on ALLOWED, or be an accepted exception (EXCEPTIONS: the
owner's decisions, recorded in NOTICE). Compiled libraries carried inside Python packages (the
`*.libs` folders) are listed with what their licence files say. Exit code 1 lists what is not
allowed. Standard library only."""
import glob
import json
import os
import re
import sys

# The family's licences (deny.toml's list for Rust, the same for npm and Python).
ALLOWED = {"MIT", "MIT-0", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "0BSD", "ISC", "Zlib", "MPL-2.0", "CC0-1.0", "Unicode-3.0", "BSD", "MIT-CMU"}
# Accepted exceptions, by package (the owner's decisions; NOTICE says why).
EXCEPTIONS = {
    "@fontsource/ibm-plex-mono": "the IBM Plex fonts under the SIL Open Font Licence (fonts, not code)",
    "@fontsource/ibm-plex-sans": "the IBM Plex fonts under the SIL Open Font Licence (fonts, not code)",
    "cpython": "the bundled Python runtime (owner's decision 2026-12-29)",
    "numpy": "the bundled Python runtime and the libraries inside it (owner's decision 2026-12-29)",
    "scipy": "the bundled Python runtime and the libraries inside it (owner's decision 2026-12-29)",
    "matplotlib": "the bundled Python runtime: python-control loads it on import (PSF-style licence; owner's decision 2026-12-29)",
}
# Plain names Python packages give their licence, as SPDX ids.
NAMES = {
    "bsd license": "BSD", "bsd": "BSD", "bsd-3-clause": "BSD-3-Clause", "new bsd": "BSD-3-Clause", "bsd 3-clause": "BSD-3-Clause",
    "mit license": "MIT", "mit": "MIT", "apache software license": "Apache-2.0", "apache 2.0": "Apache-2.0",
    "mozilla public license 2.0 (mpl 2.0)": "MPL-2.0", "python software foundation license": "PSF-2.0",
}


def allowed(expr):
    """An SPDX expression: allowed when one side of every OR is, and every AND part is."""
    expr = expr.strip().strip("()")
    if " OR " in expr:
        return any(allowed(p) for p in expr.split(" OR "))
    if " AND " in expr:
        return all(allowed(p) for p in expr.split(" AND "))
    return expr in ALLOWED


def npm(root="."):
    lock = json.load(open(os.path.join(root, "package-lock.json"), encoding="utf-8"))
    out = []
    for k, v in lock.get("packages", {}).items():
        if not k or v.get("dev") or v.get("devOptional"):
            continue
        out.append((k.split("node_modules/")[-1], v.get("version", ""), v.get("license") or "unknown"))
    return sorted(out)


def py_licence(meta):
    """The licence a dist-info's METADATA states: License-Expression, else License, else classifiers."""
    expr = lic = None
    classes = []
    for line in meta.splitlines():
        if line.startswith("License-Expression:"):
            expr = line.split(":", 1)[1].strip()
        elif line.startswith("License:") and lic is None:
            lic = line.split(":", 1)[1].strip()
        elif line.startswith("Classifier: License ::"):
            classes.append(line.split("::")[-1].strip())
        elif line == "":
            break
    if expr:
        return expr
    for c in classes:
        if c.lower() in NAMES:
            return NAMES[c.lower()]
    if lic and len(lic) < 60:
        return NAMES.get(lic.lower(), lic)
    return classes[0] if classes else "unknown"


def python(site):
    out = []
    for d in sorted(glob.glob(os.path.join(site, "*.dist-info"))):
        meta = open(os.path.join(d, "METADATA"), encoding="utf-8", errors="replace").read()
        name = re.search(r"^Name: (.+)$", meta, re.M).group(1).strip().lower()
        ver = re.search(r"^Version: (.+)$", meta, re.M).group(1).strip()
        out.append((name, ver, py_licence(meta)))
    return out


def bundled_libs(site):
    """Compiled libraries inside Python packages, with what the package's licence files say of them."""
    out = []
    for libs in sorted(glob.glob(os.path.join(site, "*.libs"))):
        pkg = os.path.basename(libs)[:-5]
        # Files only: on Windows the pattern also matches the `licenses` folder itself.
        texts = " ".join(open(f, encoding="utf-8", errors="replace").read() for f in glob.glob(os.path.join(site, f"{pkg}-*.dist-info", "**", "*"), recursive=True) if os.path.isfile(f) and "LICEN" in os.path.basename(f).upper())
        gcc = "GCC RUNTIME LIBRARY EXCEPTION" in texts.upper()
        for f in sorted(os.listdir(libs)):
            note = "GPL-3.0 with the GCC Runtime Library Exception" if gcc and re.search(r"gfortran|quadmath|gcc", f) else "see the package's licence files"
            out.append((pkg, f, note))
    return out


def main(argv):
    if not argv or argv[0] not in ("npm", "python", "all"):
        print(__doc__)
        return 2
    rows = []
    if argv[0] in ("npm", "all"):
        rows += [("npm", n, v, l) for n, v, l in npm()]
    site = argv[1] if argv[0] in ("python", "all") and len(argv) > 1 and not argv[1].startswith("--") else None
    libs = []
    if site:
        rows += [("python", n, v, l) for n, v, l in python(site)]
        rows.append(("python", "cpython", sys.version.split()[0], "PSF-2.0"))
        libs = bundled_libs(site)
    bad = [r for r in rows if not allowed(r[3]) and r[1] not in EXCEPTIONS]
    for kind, n, v, l in rows:
        mark = "ok" if allowed(l) else ("exception" if n in EXCEPTIONS else "NOT ALLOWED")
        print(f"{kind:7} {n:32} {v:12} {l:28} {mark}")
    for pkg, f, note in libs:
        print(f"inside  {pkg:32} {f:40} {note}")
    if "--md" in argv:
        md = argv[argv.index("--md") + 1]
        with open(md, "w", encoding="utf-8") as h:
            h.write("# Third-party licences beyond Rust\n\nWritten by `scripts/licences.py` (0.9.10). The Rust crates are checked by `cargo deny` (deny.toml). The family's rule is MIT, BSD, Apache or MPL; the accepted exceptions are the owner's decisions, recorded in NOTICE.\n\n")
            h.write("| Kind | Package | Version | Licence | Status |\n| --- | --- | --- | --- | --- |\n")
            for kind, n, v, l in rows:
                st = "allowed" if allowed(l) else (f"exception: {EXCEPTIONS[n]}" if n in EXCEPTIONS else "**not allowed**")
                h.write(f"| {kind} | {n} | {v} | {l} | {st} |\n")
            if libs:
                h.write("\n**Compiled libraries inside the Python packages** (on the platform this page was written on; the release job checks the Windows runtime itself):\n\n| Package | Library | Licence |\n| --- | --- | --- |\n")
                for pkg, f, note in libs:
                    h.write(f"| {pkg} | {f} | {note} |\n")
    if bad:
        print("\nNot allowed and not an accepted exception:")
        for r in bad:
            print(f"  {r[0]} {r[1]} {r[2]}: {r[3]}")
        return 1
    print(f"\n{len(rows)} packages: every licence allowed or an accepted exception.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
