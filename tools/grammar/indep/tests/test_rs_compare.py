"""Tests of indep/rs_compare.py (strict-gate report vs regolith-syntax probe output)."""
import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import rs_compare as rc  # noqa: E402

REPORT = ('file\tline\ttag\tpassed\texpected_fail\tfar_line\texpected_tokens\treason\n'
          'a\\b.md\t10\tquartzite\t1\t\t11\t\';\' \'after\'\t\n'
          'a\\b.md\t20\tgalena\t0\t\t23\tR10204 keyword_foreign: `task`\towner\n'
          'conformance/x/refuse/src/main.qz\t0\tquartzite\t0\tR10207\t2\t\'after\' \'x\'\towner\n')


class Compare(unittest.TestCase):
    def test_parse_report(self):
        rows = rc.parse_report(REPORT)
        self.assertEqual(rows[('a/b.md', 10)]['strict'], ('OK', None))
        self.assertEqual(rows[('a/b.md', 20)]['strict'], ('R10204', 3))   # block-relative line
        self.assertEqual(rows[('conformance/x/refuse/src/main.qz', 0)]['strict'], ('OK', None))

    def test_classify(self):
        self.assertEqual(rc.classify(('OK', None), ('OK', None)), 'agree_clean')
        self.assertEqual(rc.classify(('R10204', 3), ('R10204', 3)), 'agree_code_line')
        self.assertEqual(rc.classify(('R10204', 3), ('R10204', 4)), 'agree_code_other_line')
        self.assertEqual(rc.classify(('R10211', 3), ('OK', None)), 'gate_only_refuses')
        self.assertEqual(rc.classify(('OK', None), ('R10201', 1)), 'rs_only_refuses')
        self.assertEqual(rc.classify(('R10212', 1), ('R10201', 1)), 'both_refuse_differ')

    def test_parse_probe(self):
        out = 'p1\tOK\t-\t-\np2\tR10201\t3:7\terror\n'
        self.assertEqual(rc.parse_probe(out), {'p1': ('OK', None), 'p2': ('R10201', 3)})

    def test_main_with_fake_probe(self):
        with tempfile.TemporaryDirectory() as root:
            def w(rel, text):
                p = os.path.join(root, *rel.split('/'))
                os.makedirs(os.path.dirname(p), exist_ok=True)
                with open(p, 'w', encoding='utf-8', newline='\n') as f:
                    f.write(text)
            w('docs/spec/x.md', '# x\n\n```quartzite\nfn a;\n```\n\n```galena\nmodule m;\n```\n')
            w('conformance/c/accept/src/main.qz', 'fn a;\n')
            w('report.tsv', 'file\tline\ttag\tpassed\texpected_fail\tfar_line\texpected_tokens\treason\n'
                            'x.md\t3\tquartzite\t1\t\t4\t\t\n'
                            'x.md\t7\tgalena\t0\t\t8\tR10211 terminator_mismatch: x\tcst\n'
                            'conformance/c/accept/src/main.qz\t0\tquartzite\t1\t\t1\t\t\n')
            # fake probe: every file is clean except a galena one, which gets R10201 on line 1
            w('probe.py', 'import sys\nfor ln in sys.stdin:\n    p = ln.rstrip("\\n").split("\\t")\n'
                          '    if len(p) == 2:\n        print(p[1] + ("\\tR10201\\t1:1\\terror" if p[1].endswith(".gln") '
                          'else "\\tOK\\t-\\t-"))\n')
            buf = io.StringIO()
            with redirect_stdout(buf):
                rc_ = rc.main(['x', root, os.path.join(root, 'report.tsv'), os.path.join(root, 'probe.py'), '--list'])
            out = buf.getvalue()
        self.assertEqual(rc_, 0)
        self.assertIn('"fence.agree_clean": 1', out)
        self.assertIn('"corpus.agree_clean": 1', out)
        self.assertIn('"fence.both_refuse_differ": 1', out)


if __name__ == '__main__':
    unittest.main()
