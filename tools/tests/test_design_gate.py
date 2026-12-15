"""The design models stay free of capability and CI timeout errors (grimble CAP, CI)."""
import json
import os
import shutil
import subprocess
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


@unittest.skipUnless(shutil.which("grimble"), "grimble is not installed")
class DesignGate(unittest.TestCase):
    def test_no_capability_or_ci_error(self):
        out = subprocess.run(["grimble", "check", "--only", "CAP,CI", "--json"],
                             cwd=ROOT, capture_output=True, check=False).stdout
        found = json.loads(out)["data"]["findings"]
        self.assertEqual([f["message"] for f in found if f["severity"] == "error"], [])


if __name__ == "__main__":
    unittest.main()
