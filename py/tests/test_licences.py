"""The licence check of what the app ships beyond Rust (0.9.10, scripts/licences.py)."""
import importlib.util
import os
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("licences", os.path.join(HERE, "..", "..", "scripts", "licences.py"))
lic = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lic)


class Licences(unittest.TestCase):
    def test_expressions(self):
        self.assertTrue(lic.allowed("MIT"))
        self.assertTrue(lic.allowed("Apache-2.0 OR BSD-2-Clause"))
        self.assertTrue(lic.allowed("BSD-3-Clause AND 0BSD AND MIT AND Zlib AND CC0-1.0"))
        self.assertFalse(lic.allowed("GPL-3.0-only"))
        self.assertFalse(lic.allowed("MIT AND GPL-2.0"))
        self.assertTrue(lic.allowed("GPL-2.0 OR MIT"))

    def test_metadata(self):
        self.assertEqual(lic.py_licence("Name: a\nLicense-Expression: MIT\n\nbody"), "MIT")
        self.assertEqual(lic.py_licence("Name: a\nClassifier: License :: OSI Approved :: BSD License\n\n"), "BSD")
        self.assertEqual(lic.py_licence("Name: a\nLicense: Apache Software License\n\n"), "Apache-2.0")

    def test_npm_packages_are_allowed(self):
        root = os.path.join(HERE, "..", "..")
        rows = lic.npm(root)
        self.assertTrue(any(n == "solid-js" for n, _, _ in rows))
        self.assertTrue(all(lic.allowed(l) or n in lic.EXCEPTIONS for n, _, l in rows), rows)


if __name__ == "__main__":
    unittest.main()
