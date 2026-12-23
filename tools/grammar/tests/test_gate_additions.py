"""Productions and checks of decision N14-L442 and the two quartzite checks of N14-Q182.

Run: python -I -m unittest discover -s tools/grammar/tests -t tools/grammar/tests
"""
import os
import sys
import unittest

TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, TOOLS)
import cst_checks  # noqa: E402
import peg  # noqa: E402

SPEC = os.path.join(TOOLS, '..', '..', 'docs', 'spec', 'lithos')
TABLES = {'HEAD': {'fn', 'task', 'static'}, 'HEAD2': {'anytime fn'}, 'NAMELESS': set(), 'LEAD': set(),
          'CLAUSE': {'bound', 'budget', 'sat', 'realization', 'every', 'from'}, 'QUAL': {'shared'},
          'FOREIGN_HEAD': set(), 'UNIT': None}


def grammar():
    with open(os.path.join(SPEC, '03_syntax', 'grammar.ebnf.md'), encoding='utf-8') as fh:
        rules, _ = peg.load(fh.read())
    return rules


class Productions(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rules = grammar()

    def parses(self, src):
        return peg.Matcher(self.rules, TABLES).run('file', src)[0]

    def test_derived(self):
        for src in ('fn f() { loop bound 8 { x = 1; } s }',
                    'fn f(ok: hbool) { hardened if ok { } }',
                    'task t() { static y: A<q15> filter(h) realization(.df1) = 0A; }',
                    'task t() { static y: A<q15> wrap filter(h) = 0A; }',
                    'anytime fn r(x: f32) -> f32 step budget 3us { x }',
                    'mux l: shared A<q15> from ia every 1ms;'):
            self.assertTrue(self.parses(src), src)

    def test_still_refused(self):
        for src in ('fn f() { hardened while ok { } }',
                    'task t() { static y: A<q15> wrap = 0A; }',
                    'fn r(x: f32) -> f32 step { x }'):
            self.assertFalse(self.parses(src), src)


class Checks(unittest.TestCase):
    def codes(self, src, product='quartzite'):
        root = peg.TreeMatcher(grammar(), TABLES).run_tree('file', src)
        units = cst_checks.load_units(os.path.join(SPEC, 'registry', 'units.tsv'))
        found = cst_checks.check(root, src, TABLES['HEAD'] | TABLES['HEAD2'], frozenset(), frozenset(), units,
                                 product=product)
        return [c[0].split()[0] for c in found]

    def test_noreturn_set(self):
        self.assertIn('Q10339', self.codes('fn f(v: u8) -> u8!noreturn { v }'))
        self.assertNotIn('Q10339', self.codes('fn f(v: u8) -> noreturn { v } // u8!noreturn'))

    def test_retired_ohm_spellings_are_left_to_stage_2(self):
        for tok in ('220R', '4k7'):
            src = f'fn f() {{ g({tok}); }}'
            self.assertEqual(self.codes(src), [], tok)
            self.assertNotEqual(self.codes(src, 'galena'), [], tok)


if __name__ == '__main__':
    unittest.main()
