"""touch_manifest_sources.sh touches every src/tests .rs that bakes CARGO_MANIFEST_DIR."""
import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "tools" / "touch_manifest_sources.sh"
OLD = 1_000_000_000


class TouchManifestSources(unittest.TestCase):
    def test_touches_only_manifest_dir_sources(self):
        sh = shutil.which("sh")
        if sh is None:
            self.skipTest("no sh")
        with tempfile.TemporaryDirectory() as d:
            root = pathlib.Path(d)
            files = {
                "crates/a/b/tests/golden.rs": 'env!("CARGO_MANIFEST_DIR")',
                "crates/a/b/src/lib.rs": 'env!("CARGO_MANIFEST_DIR")',
                "crates/a/c/tests/other.rs": "fn main() {}",
                "crates/a/c/src/lib.rs": "pub fn f() {}",
            }
            for rel, body in files.items():
                p = root / rel
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(body)
                os.utime(p, (OLD, OLD))
            r = subprocess.run([sh, str(SCRIPT), str(root)], capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            listed = sorted(r.stdout.split())
            self.assertEqual(listed, ["crates/a/b/src/lib.rs", "crates/a/b/tests/golden.rs"])
            for rel in files:
                touched = (root / rel).stat().st_mtime > OLD
                self.assertEqual(touched, rel in listed, rel)
            self.assertEqual((root / "crates/a/b/tests/golden.rs").read_text(), files["crates/a/b/tests/golden.rs"])

    def test_preland_uses_it(self):
        sh = (ROOT / "tools" / "preland.sh").read_text()
        self.assertIn("tools/touch_manifest_sources.sh", sh)


if __name__ == "__main__":
    unittest.main()
