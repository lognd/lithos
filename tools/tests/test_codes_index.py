import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _fixture import make_spec, run, write, CODES_MD  # noqa: E402


def read_lines(p):
    with open(p, encoding='utf-8') as f:
        return f.read().splitlines()


class CodesIndex(unittest.TestCase):
    def test_check_roundtrip_clean(self):
        rc, out = run('codes_index.py', 'check', make_spec())
        self.assertEqual(rc, 0, out)
        self.assertIn('rows 5 (active 3, retired 2); parse problems 0; regenerated index equals CODES.md', out)

    def test_check_finds_stale_contents(self):
        rc, out = run('codes_index.py', 'check', make_spec(codes=CODES_MD.replace('(2 codes)', '(4 codes)')), '--diff')
        self.assertEqual(rc, 1)
        self.assertIn('-- [quartzite](#quartzite) (4 codes)', out)
        self.assertIn('+- [quartzite](#quartzite) (2 codes)', out)

    def test_check_finds_unsorted_rows(self):
        swapped = CODES_MD.replace(
            "| `Q00001 alpha_bad` | alpha \\| beta | v0 | [a.md](a.md) | `conformance/quartzite/Q00001_alpha_bad/` |\n", '')
        swapped = swapped.replace(
            "| `R10101 lexical_invalid`",
            "| `R10101 lexical_invalid`")
        swapped = swapped.replace(
            "## regolith", "| `Q00001 alpha_bad` | alpha \\| beta | v0 | [a.md](a.md) | `conformance/quartzite/Q00001_alpha_bad/` |\n\n## regolith")
        # Q00001 now sits after Q00002 in the quartzite table
        rc, out = run('codes_index.py', 'check', make_spec(codes=swapped))
        self.assertEqual(rc, 1, out)

    def test_tsv_and_explain(self):
        spec = make_spec()
        out_tsv = os.path.join(tempfile.mkdtemp(), 'reg.tsv')
        rc, out = run('codes_index.py', 'tsv', spec, out_tsv)
        self.assertEqual(rc, 0, out)
        lines = read_lines(out_tsv)
        self.assertEqual(lines[0], 'code\tslug\tstatus\tsection\ttier\tmeaning\tdefining\tcases')
        self.assertEqual(len(lines), 6)
        self.assertIn('Q00002\tbeta_bad\tactive\tquartzite\tv0.5\tbeta\ta.md\tconformance/quartzite/Q00002_beta_bad/;conformance/galena/Q00002_beta_bad/', lines)
        self.assertIn('Q00003\told_one\tretired\t-\t-\tretired -> Q00001 alpha_bad\t-\t-', lines)
        rc, out = run('codes_index.py', 'explain', spec, 'Q00003')
        self.assertIn('Q00003 old_one: retired', out)
        rc, out = run('codes_index.py', 'explain', spec, 'Q00001')
        self.assertIn('Q00001 alpha_bad (quartzite, v0): alpha | beta', out)

    def test_case_status_column(self):
        spec = make_spec()
        c = os.path.join(spec, 'conformance')
        write(c, 'quartzite/Q00001_alpha_bad/expect.toml', 'schema = 1\n')
        write(c, 'lithos/R10101_lexical_invalid/expect.toml', 'schema = 1\nstatus = "stub"\n')
        out_tsv = os.path.join(tempfile.mkdtemp(), 'reg.tsv')
        rc, out = run('codes_index.py', 'tsv', spec, out_tsv, '--conformance', c)
        lines = read_lines(out_tsv)
        self.assertTrue(lines[0].endswith('\tcase_status'))
        st = {l.split('\t')[0]: l.split('\t')[-1] for l in lines[1:]}
        self.assertEqual(st, {'Q00001': 'full', 'Q00002': 'missing', 'R10101': 'stub', 'Q00003': '-', 'C53105': '-'})


if __name__ == '__main__':
    unittest.main()
