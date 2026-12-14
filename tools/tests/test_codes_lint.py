import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _fixture import make_spec, run, CODES_MD  # noqa: E402


def report(spec, *extra):
    rc, out = run('codes_lint.py', spec, '--json', *extra)
    js = out[:out.rindex('SUMMARY')]
    return rc, json.loads(js), out


class CodesLint(unittest.TestCase):
    def test_clean_fixture_passes(self):
        rc, r, out = report(make_spec())
        self.assertEqual(rc, 0, out)
        self.assertEqual(r['registry_rows'], 5)
        self.assertNotIn('registry_case_path', out)  # role code: two paths joined by ';' in one span
        self.assertEqual(r['active'], 3)
        self.assertEqual(r['bare'], 0)
        self.assertIn('SUMMARY {}', out)

    def test_bare_cites_counted_and_baseline(self):
        spec = make_spec({'b.md': 'Q00001 alone, and R10101.\nQ00002 beta_bad is fine.\n'})
        rc, r, out = report(spec)
        self.assertEqual(rc, 0, out)
        self.assertEqual(r['bare'], 2)
        self.assertEqual(r['bare_by_file'], {'b.md': 2})
        rc, r, out = report(spec, '--baseline', '1')
        self.assertEqual(rc, 1)
        self.assertEqual(r['fails'], {'bare_over_baseline': 1})

    def test_table_cell_slug_and_fenced_data_not_bare(self):
        spec = make_spec({'b.md': '| `Q00001` | `alpha_bad` | x |\n\n```toml\ncode = "Q00002"\nallow = ["R10101"]\n```\n'
                                  '```json\n{"code":"Q00001","slug":"alpha_bad"}\n```\n'})
        rc, r, out = report(spec)
        self.assertEqual(r['bare'], 0, out)
        self.assertEqual(r['by_kind'].get('data'), 3)

    def test_quoted_code_outside_fence_is_bare(self):
        rc, r, out = report(make_spec({'b.md': 'write code = "Q00002" here\n'}))
        self.assertEqual(r['bare'], 1)

    def test_unregistered_fails_except_allowed_file(self):
        rc, r, out = report(make_spec({'b.md': 'see `Q99999 nope`\n'}))
        self.assertEqual(rc, 1)
        self.assertEqual(r['fails'], {'unregistered': 1})
        rc, r, out = report(make_spec({'lithos/registry/RENUMBER.md': 'next free: `Q99999`\n'}))
        self.assertEqual(rc, 0, out)
        self.assertEqual(r['by_kind']['unregistered_allowed'], 1)

    def test_slug_mismatch_fails(self):
        rc, r, out = report(make_spec({'b.md': 'see `Q00001 alpha_good`\n'}))
        self.assertEqual(rc, 1)
        self.assertEqual(r['fails'], {'slug_mismatch': 1})
        self.assertIn('wrote alpha_good, registered alpha_bad', out)
        rc, r, out = report(make_spec({'lithos/registry/RENUMBER.md': '`Q00001 never_allocated` was never allocated\n'}))
        self.assertEqual(rc, 0, out)
        self.assertEqual(r['by_kind']['slug_mismatch_allowed'], 1)

    def test_vacant_and_retired(self):
        rc, r, out = report(make_spec({'b.md': '`C53105` is vacant; `Q00003 old_one` retired.\n'}))
        self.assertEqual(rc, 0, out)
        self.assertEqual(r['by_kind'].get('vacant'), 2)  # one in CODES.md
        self.assertEqual(r['bare'], 0)
        self.assertEqual(r['retired_cites_in_text'], 1)

    def test_word_glued_code_not_a_cite(self):
        rc, r, out = report(make_spec({'b.md': 'XQ00001 and Q000011 and Q00001x\n'}))
        self.assertEqual(r['bare'], 0)

    def test_contents_count_mismatch(self):
        rc, r, out = report(make_spec(codes=CODES_MD.replace('(2 codes)', '(4 codes)')))
        self.assertEqual(rc, 1)
        self.assertEqual(r['fails'], {'registry_contents_count': 1})

    def test_duplicate_slug_and_wrong_section_and_bad_case_path(self):
        bad = CODES_MD.replace('`Q00002 beta_bad` | beta', '`Q00002 alpha_bad` | beta') \
                      .replace('`R10101 lexical_invalid` | lex', '`Q10101 lexical_invalid` | lex')
        rc, r, out = report(make_spec(codes=bad))
        self.assertEqual(rc, 1)
        f = r['fails']
        self.assertEqual(f.get('registry_duplicate_slug'), 1, out)
        self.assertEqual(f.get('registry_wrong_section'), 1, out)
        # Q00002 paths still name beta_bad; Q10101 path names R10101 and sits under lithos/
        self.assertEqual(f.get('registry_case_path'), 3, out)

    def test_case_dir_rule_product_code_under_lithos(self):
        bad = CODES_MD.replace('conformance/quartzite/Q00001_alpha_bad/', 'conformance/lithos/Q00001_alpha_bad/')
        rc, r, out = report(make_spec(codes=bad))
        self.assertEqual(r['fails'], {'registry_case_dir': 1})

    def test_defining_section_must_mention_code(self):
        spec = make_spec({'a.md': '# Top\n\n`Q00001 alpha_bad` only.\n'})
        rc, r, out = report(spec)
        self.assertEqual(r['fails'], {'registry_defining_section_silent': 2}, out)
        rc, r, out = report(make_spec(codes=CODES_MD.replace('[a.md](a.md#top)', '[gone](gone.md)')))
        self.assertEqual(r['fails'], {'registry_defining_link': 1}, out)

    def test_meaning_cut_inside_a_quote_paren_or_code_span_fails(self):
        for cut in ('lex (see', 'lex; template: "a', 'lex `a'):
            rc, r, out = report(make_spec(codes=CODES_MD.replace('| lex |', '| %s |' % cut)))
            self.assertEqual(r['fails'].get('registry_meaning_cut'), 1, out)

    def test_meaning_cut_short_of_its_4_11_row_fails(self):
        def spec(row, meaning):
            return make_spec({'lithos/04_regolith/4_11_diagnostic_registry.md':
                              '| `R10101 lexical_invalid` | %s |\n' % row},
                             codes=CODES_MD.replace('| lex |', '| %s |' % meaning))
        for row, meaning in (('[10. T](x.md) prints the kind', '10. T prints the'),
                             ('lex, or not; not waivable', 'lex,')):
            rc, r, out = report(spec(row, meaning))
            self.assertEqual(r['fails'].get('registry_meaning_cut'), 1, out)
        for row, meaning in (('lex; template: "x"', 'lex'), ('lex. More.', 'lex.'), ('[a](b.md) lex', 'a lex')):
            rc, r, out = report(spec(row, meaning))
            self.assertNotIn('registry_meaning_cut', r['fails'], out)


if __name__ == '__main__':
    unittest.main()
