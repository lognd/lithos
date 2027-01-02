import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _fixture import make_spec, run  # noqa: E402


class Gates(unittest.TestCase):
    def test_runs_every_gate_and_fails_on_any(self):
        rc, out = run('gates.py', make_spec())
        for name in ('codes_lint', 'codes_index', 'link_check', 'ascii_check', 'keywords_check', 'reference_grammar'):
            self.assertIn(name + ' rc=', out)
        self.assertEqual(rc, 1, out)  # the fixture has no keyword registry
        self.assertIn('codes_lint rc=0 SUMMARY {}', out)

    def test_usage_without_spec_dir(self):
        rc, out = run('gates.py')
        self.assertEqual(rc, 2)
        self.assertIn('usage:', out)


if __name__ == '__main__':
    unittest.main()
