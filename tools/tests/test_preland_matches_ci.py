import pathlib, re, unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
PINNED = [
    "cargo fmt --all --check",
    "cargo clippy --workspace --all-targets --locked -- -D warnings",
    "cargo doc --workspace --no-deps --locked",
    "cargo nextest run --profile ci --workspace --locked",
    "cargo deny --locked check",
    "cargo shear",
    "cargo run --locked -q -p lithos-conformance -- lint conformance",
    "uvx --from actionlint-py==1.7.12.25 actionlint",
    "uvx zizmor==1.33.1 --offline .github",
    "uvx typos==1.50.3",
]

class PrelandMatchesCi(unittest.TestCase):
    def test_every_pinned_command_is_in_ci_and_in_preland(self):
        ci = (ROOT / ".github/workflows/ci.yml").read_text()
        sh = (ROOT / "tools/preland.sh").read_text()
        for cmd in PINNED:
            self.assertIn(cmd, ci, "ci.yml no longer has: " + cmd)
            self.assertIn(cmd, sh, "preland.sh lacks: " + cmd)

    def test_every_python_gate_in_ci_is_in_preland(self):
        ci = (ROOT / ".github/workflows/ci.yml").read_text()
        sh = (ROOT / "tools/preland.sh").read_text()
        for m in re.findall(r"python3 -I (tools/\S+\.py[^\n\\]*)", ci):
            self.assertIn(m.strip(), sh, "preland.sh lacks gate: " + m)
