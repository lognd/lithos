"""Tests of tools/grammar/spec_inputs.py: fences, annotations, registry tables, case expectations."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import spec_inputs as si  # noqa: E402

HDR = 'product\tword\tclass\tposition\tintroducer\tarity\tbody_kind\tparams\tmeaning\tguess\tnear_miss\tsection\ttier\tnaming\n'


def row(p, w, pos, naming='-', intro='-', near=''):
    return '\t'.join([p, w, 'K', pos, intro, '-', '-', '-', 'm', 'guessable', near, 's', 'v0', naming]) + '\n'


TSV = HDR + ''.join([
    row('kernel', 'require', 'head', naming='either'),
    row('kernel', 'why', 'lead'),
    row('kernel', 'source', 'clause'),
    row('quartzite', 'fn', 'head', naming='named', near='func|function'),
    row('quartzite', 'pure fn', 'head2', naming='named'),
    row('quartzite', 'bus', 'head', naming='named', intro='qzp'),
    row('quartzite', 'out', 'qualifier'),
    row('quartzite', 'budget', 'callee'),
    row('galena', 'module', 'head', naming='named'),
    row('galena', 'fn', 'head', naming='named'),
])


class Fences(unittest.TestCase):
    def test_fences_and_lines(self):
        md = 'a\n\n```quartzite\nfn f() { }\n```\n\n  ```galena\n  module m { }\n  ```\n```text\nx\n```\n'
        fs = si.fences(md)
        self.assertEqual([(f.tag, f.line) for f in fs], [('quartzite', 4), ('galena', 8), ('text', 11)])
        self.assertEqual(fs[1].text, 'module m { }\n')

    def test_longer_fence_and_tilde(self):
        md = '````cuprite\n```\nx\n````\n~~~hematite\npart p { }\n~~~\n'
        fs = si.fences(md)
        self.assertEqual([f.tag for f in fs], ['cuprite', 'hematite'])
        self.assertEqual(fs[0].text, '```\nx\n')

    def test_annotation(self):
        self.assertEqual(si.annotation('a;\nfoo m; //~ R10212 keyword_near_miss\n'), ('R10212', 2))
        self.assertIsNone(si.annotation('a; // ~ x\n'))
        self.assertIsNone(si.annotation('a; //~ clean\n'))


class Registry(unittest.TestCase):
    def test_tables_program_vs_profile(self):
        rows = si.load_rows(TSV)
        t = si.build_tables(rows, 'quartzite', profile=False)
        self.assertEqual(t.sets['HEAD'], {'require', 'fn'})
        self.assertEqual(t.sets['HEAD2'], {'pure fn'})
        self.assertEqual(t.sets['NAMELESS'], {'require'})
        self.assertEqual(t.sets['LEAD'], {'why'})
        self.assertEqual(t.sets['CLAUSE'], {'source', 'budget'})
        self.assertEqual(t.sets['QUAL'], {'out'})
        self.assertEqual(t.sets['FOREIGN_HEAD'], {'module'})
        self.assertEqual(t.near['fn'], {'func', 'function'})
        tp = si.build_tables(rows, 'quartzite', profile=True)
        self.assertIn('bus', tp.sets['HEAD'])

    def test_product_of(self):
        self.assertEqual(si.product_of_ext('.qz'), ('quartzite', False))
        self.assertEqual(si.product_of_ext('.qzp'), ('quartzite', True))
        self.assertEqual(si.product_of_tag('qzp'), ('quartzite', True))
        self.assertEqual(si.product_of_tag('galena'), ('galena', False))
        self.assertIsNone(si.product_of_tag('text'))


class Cases(unittest.TestCase):
    EXP = 'schema = 1\ncode = "R10204"\nslug = "keyword_foreign"\nstage = 1\n[[refuse]]\nat = "src/main.qz:2:1"\n'

    def test_parse_expect(self):
        e = si.parse_expect(self.EXP)
        self.assertEqual((e['code'], e['stage'], e['at']), ('R10204', 1, 'src/main.qz:2:1'))

    def test_expectation(self):
        peg_codes = {'R10204', 'R10201'}
        e = si.parse_expect(self.EXP)
        self.assertEqual(si.expectation('c/R10204_k/refuse/src/main.qz', 'c/R10204_k', e, peg_codes),
                         ('refuse', 'R10204', 2, 1))
        self.assertEqual(si.expectation('c/R10204_k/refuse/src/other.qz', 'c/R10204_k', e, peg_codes),
                         ('accept', None, None, None))
        self.assertEqual(si.expectation('c/R10204_k/accept/src/main.qz', 'c/R10204_k', e, peg_codes),
                         ('accept', None, None, None))
        e2 = dict(e, code='Q10311', stage=1)
        self.assertEqual(si.expectation('c/Q/refuse/src/main.qz', 'c/Q', e2, peg_codes)[0], 'stage1_other')
        e3 = dict(e, code='Q20311', stage=2)
        self.assertEqual(si.expectation('c/Q/refuse/src/main.qz', 'c/Q', e3, peg_codes)[0], 'accept')
        self.assertEqual(si.expectation('c/x/src/main.qz', None, None, peg_codes)[0], 'accept')

    def test_line_col(self):
        self.assertEqual(si.line_col('ab\ncd', 4), (2, 2))
        self.assertEqual(si.line_col('ab\ncd', 0), (1, 1))


if __name__ == '__main__':
    unittest.main()
