import json
import os
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _fixture import make_spec, write, run  # noqa: E402

CARDS = '# cards\n\n```toml\n# case: conformance/quartzite/Q00001_alpha_bad/\nschema = 1\ncode = "Q00001"\n```\n'

FULL = """schema = 1
code = "Q00001"
slug = "alpha_bad"
emitter = "quartzite"
stage = 0
[[refuse]]
at = "src/main.qz:2:5"
message_contains = ["x"]
witness = {}
[[refuse]]
code = "R10101"
slug = "lexical_invalid"
at = "src/main.qz:1:1"
message_contains = []
witness = {}
[accept]
allow = []
"""


def stub(code, slug, emitter, stage):
    return ('schema = 1\nkind = "diagnostic"\nstatus = "stub"\ncode = "%s"\nslug = "%s"\nstage = %d\nemitter = "%s"\n'
            'tier = "v0"\nsection = "a.md"\nmessage_contains = []\n') % (code, slug, stage, emitter)


def corpus(spec, cases):
    """cases: {relative case dir: expect.toml text or None for 'no expect'}; full cases get refuse/ accept/."""
    c = os.path.join(spec, 'conformance')
    os.makedirs(c, exist_ok=True)
    for rel, text in cases.items():
        if text is not None:
            write(c, rel + '/expect.toml', text)
        write(c, rel + '/card.md', 'card\n')
        if text is not None and 'status = "stub"' not in text and 'kind = "differential"' not in text:
            write(c, rel + '/refuse/lithos.toml', '[package]\n')
            write(c, rel + '/refuse/src/main.qz', 'line one\nline two\n')
            write(c, rel + '/accept/lithos.toml', '[package]\n')
            write(c, rel + '/accept/src/main.qz', 'line one\n')
    return c


REQUIRED_DIFF = ('qz_g1_rename', 'qz_g1_noclaims', 'gln_foc_noclaims', 'cup_esc_a_noclaims',
                 'hem_enclosure_noclaims', 'flu_loop_noclaims', 'tour_rename')
DIFF = ('schema = 1\nkind = "differential"\ncode = "R10101"\nslug = "lexical_invalid"\nemitter = "conformance"\n'
        'stage = 1\nedit = "%s"\n[run]\nverb = "build release"\n')


def add_differentials(c, names=REQUIRED_DIFF):
    for n in names:
        write(c, 'lithos/differential/%s/expect.toml' % n, DIFF % ('a' if 'rename' in n else 'b'))
        write(c, 'lithos/differential/%s/card.md' % n, 'card\n')
        write(c, 'lithos/differential/%s/a/lithos.toml' % n, '\n')
        write(c, 'lithos/differential/%s/b/lithos.toml' % n, '\n')
    return c


def good_cases():
    return {
        'quartzite/Q00001_alpha_bad': FULL,
        'quartzite/Q00002_beta_bad': stub('Q00002', 'beta_bad', 'quartzite', 0),
        'galena/Q00002_beta_bad': stub('Q00002', 'beta_bad', 'galena', 0),
        'lithos/R10101_lexical_invalid': stub('R10101', 'lexical_invalid', 'kernel(syntax)', 1),
        '_fixtures/boards': None,
    }


def lint(spec, conf, *args):
    rc, out = run('conformance_lint.py', spec, conf, '--json', *args)
    return rc, json.loads(out[:out.rindex('SUMMARY')]), out


class ConformanceLint(unittest.TestCase):
    def setUp(self):
        self.spec = make_spec({'quartzite/cards/CARDS.md': CARDS})

    def tearDown(self):
        shutil.rmtree(self.spec, ignore_errors=True)

    def test_good_corpus(self):
        rc, r, out = lint(self.spec, add_differentials(corpus(self.spec, good_cases())))
        self.assertEqual(rc, 0, out)
        self.assertEqual(r['differential_required_missing'], 0)
        self.assertEqual(r['counts']['Q'], {'full': 1, 'stub': 1, 'missing': 0})
        self.assertEqual(r['counts']['R'], {'full': 0, 'stub': 1, 'missing': 0})
        self.assertEqual(r['cases'], 11)  # 4 diagnostic + 7 differential

    def test_missing_code_and_role_path(self):
        cases = good_cases()
        del cases['lithos/R10101_lexical_invalid']
        del cases['galena/Q00002_beta_bad']
        rc, r, out = lint(self.spec, add_differentials(corpus(self.spec, cases)))
        self.assertEqual(rc, 1)
        self.assertEqual(r['counts']['R']['missing'], 1)
        self.assertEqual(r['fails'], {'missing': 1, 'role_path_missing': 1})
        rc, r, out = lint(self.spec, os.path.join(self.spec, 'conformance'), '--allow-missing')
        self.assertEqual(r['fails'], {}, out)

    def test_stub_named_by_card_fails(self):
        cases = good_cases()
        cases['quartzite/Q00001_alpha_bad'] = stub('Q00001', 'alpha_bad', 'quartzite', 0)
        rc, r, out = lint(self.spec, add_differentials(corpus(self.spec, cases)))
        self.assertEqual(r['fails'], {'stub_named_by_card': 1}, out)

    def test_declared_stub_stanza_and_vector_dirs(self):
        write(self.spec, 'quartzite/cards/CARDS.md', CARDS.replace('schema = 1\n', 'schema = 1\nstatus = "stub"\n'))
        cases = good_cases()
        cases['quartzite/Q00001_alpha_bad'] = stub('Q00001', 'alpha_bad', 'quartzite', 0)
        c = add_differentials(corpus(self.spec, cases))
        for d in ('compare', 'debt', 'numeric'):
            write(c, 'lithos/%s/vectors.json' % d, '{}\n')
        rc, r, out = lint(self.spec, c)
        self.assertEqual(r['fails'], {}, out)

    def test_stanza_errors(self):
        bad = (FULL.replace('stage = 0', 'stage = 3').replace('slug = "alpha_bad"', 'slug = "alpha_good"')
               .replace('emitter = "quartzite"', 'emitter = "quartzite"\ncolour = "red"')
               .replace('at = "src/main.qz:2:5"', 'at = "src/main.qz:9:1"')
               .replace('code = "R10101"\nslug = "lexical_invalid"', 'code = "R10101"\nslug = "wrong"'))
        cases = good_cases()
        cases['quartzite/Q00001_alpha_bad'] = bad
        rc, r, out = lint(self.spec, corpus(self.spec, cases))
        f = r['fails']
        for k in ('stage_mismatch', 'slug_mismatch', 'unknown_key', 'at_out_of_range', 'entry_slug_mismatch'):
            self.assertIn(k, f, out)

    def test_dir_rules(self):
        cases = good_cases()
        cases['galena/Q00001_alpha_bad'] = FULL  # emitter quartzite under galena/
        cases['lithos/Q00001_alpha_bad__x'] = FULL.replace('"quartzite"', '"kernel(ledger_join)"')  # Q code under lithos
        cases['quartzite/Q00009_ghost'] = stub('Q00009', 'ghost', 'quartzite', 0)  # unregistered
        cases['quartzite/Q00003_old_one'] = stub('Q00003', 'old_one', 'quartzite', 0)  # retired
        cases['quartzite/Q00001_alpha_bad__Bad'] = FULL
        rc, r, out = lint(self.spec, corpus(self.spec, cases))
        f = r['fails']
        self.assertEqual(f.get('dir_not_emitter'), 2, out)
        self.assertEqual(f.get('unregistered_code'), 2, out)
        self.assertEqual(f.get('bad_case_name'), 1, out)

    def test_full_case_shape(self):
        cases = good_cases()
        c = corpus(self.spec, cases)
        shutil.rmtree(os.path.join(c, 'quartzite/Q00001_alpha_bad/accept'))
        os.remove(os.path.join(c, 'quartzite/Q00002_beta_bad/card.md'))
        write(c, 'lithos/R10101_lexical_invalid/refuse/src/x.qz', 'x\n')
        write(c, 'galena/Q00002_beta_bad/expect.toml', 'schema = 1\ncode = "Q00002"\nslug = [\n')
        rc, r, out = lint(self.spec, c)
        f = r['fails']
        self.assertEqual(f.get('accept_missing'), 1, out)
        self.assertEqual(f.get('card_missing'), 1, out)
        self.assertEqual(f.get('stub_has_workspace'), 1, out)
        self.assertEqual(f.get('toml_invalid'), 1, out)

    def test_differential_and_defect(self):
        cases = good_cases()
        cases['lithos/differential/qz_g1_flags'] = DIFF % 'e'
        c = add_differentials(corpus(self.spec, cases), REQUIRED_DIFF[1:])
        write(c, 'lithos/differential/qz_g1_noclaims/expect.toml', 'status = "stub"\n' + (DIFF % 'b'))
        cases = good_cases()
        write(c, 'quartzite/Q00002_beta_bad/expect.toml',
              'schema = 1\nkind = "defect"\ncode = "Q00002"\nslug = "beta_bad"\nemitter = "quartzite"\nstage = 0\n'
              '[[refuse]]\nat = "src/main.qz:1:1"\nmessage_contains = []\nwitness = {}\n')
        write(c, 'quartzite/Q00002_beta_bad/refuse/src/main.qz', 'x\n')
        rc, r, out = lint(self.spec, c)
        f = r['fails']
        self.assertEqual(f.get('differential_workspace_missing'), 1, out)
        self.assertEqual(f.get('flags_missing'), 1, out)
        self.assertEqual(f.get('inject_missing'), 1, out)
        self.assertEqual(r['differential_required_missing'], 2)  # one absent, one stub
        self.assertEqual(f.get('differential_required_missing'), 2, out)

    def test_stub_differential_may_hold_workspaces(self):
        c = add_differentials(corpus(self.spec, good_cases()))
        d = 'lithos/differential/qz_g1_rename'
        write(c, d + '/expect.toml', 'status = "stub"\n' + (DIFF % 'a'))
        write(c, d + '/a/lithos.toml', 'x\n')
        write(c, d + '/b/lithos.toml', 'x\n')
        rc, r, out = lint(self.spec, c)
        self.assertIsNone(r['fails'].get('stub_has_workspace'), out)
        write(c, d + '/refuse/x.qz', 'x\n')
        rc, r, out = lint(self.spec, c)
        self.assertEqual(r['fails'].get('stub_has_workspace'), 1, out)

    def test_long_refuse_source_warns(self):
        c = add_differentials(corpus(self.spec, good_cases()))
        write(c, 'quartzite/Q00001_alpha_bad/refuse/src/main.qz', 'abcdef\n' * 41)
        rc, r, out = lint(self.spec, c)
        self.assertEqual(rc, 0, out)
        self.assertEqual(r['warnings'].get('refuse_over_40_lines'), 1)


if __name__ == '__main__':
    unittest.main()
