"""The action plan of the slice case fixture (lithos 14.5.6): prep.py under conformance/."""
import importlib.util
import unittest
from pathlib import Path

PREP = Path(__file__).resolve().parents[2] / "conformance/lithos/_fixtures/slice_prep/prep.py"


def load_prep():
    """The fixture as a module, loaded from its path and leaving no bytecode behind."""
    spec = importlib.util.spec_from_file_location("slice_prep", PREP)
    module = importlib.util.module_from_spec(spec)
    exec(compile(PREP.read_bytes(), str(PREP), "exec"), module.__dict__)
    return module


class PlanTest(unittest.TestCase):
    prep = load_prep()

    def argvs(self, steps, key):
        actions = self.prep.plan(steps, "lithos", key)
        return [a.__name__ if callable(a) else " ".join(a[-2:]) for a in actions]

    def test_base_then_check_commits_after_each_step(self):
        self.assertEqual(
            self.argvs(["base", "check"], "aarch64-macos"),
            ["write_manifest", "lithos init", "add -A", "-m prep: base",
             "lithos check", "add -A", "-m prep: check"])

    def test_base_updates_the_engine_on_x86_64_linux(self):
        self.assertIn("engine:feldspar-stats --release", self.argvs(["base"], "x86_64-linux"))

    def test_unknown_and_empty_step_lists_are_refused(self):
        for steps, message in ((["base", "nope"], "unknown step nope"), ([], "no step given")):
            with self.assertRaisesRegex(self.prep.PrepError, message):
                self.prep.plan(steps, "lithos", "x86_64-linux")


if __name__ == "__main__":
    unittest.main()
