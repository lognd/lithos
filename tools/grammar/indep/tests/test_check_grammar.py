"""End-to-end test of check_grammar.py on a fixture repo (temp dir; nothing reads docs/spec)."""
import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import run_corpus as check_grammar  # noqa: E402

GRAMMAR = '''# g

```peg
EOF     := !/[\\s\\S]/
WORD    := /[A-Za-z][A-Za-z0-9_]*/
STRING  := /"[^"\\n]*"/
file    := entry* EOF
entry   := <HEAD> name ";" | "s" STRING ";" | refusal
refusal := refuse_foreign
name    := refuse_under | WORD
refuse_under   := /_[a-z]+/                    // R10106 name_case_invalid
refuse_foreign := <FOREIGN_HEAD> ^/[ \\t]+/ WORD  // R10204 keyword_foreign
```
'''

HDR = 'product\tword\tclass\tposition\tintroducer\tarity\tbody_kind\tparams\tmeaning\tguess\tnear_miss\tsection\ttier\tnaming\n'
TSV = HDR + 'quartzite\tfn\tP\thead\t-\t-\t-\t-\tm\tg\t\ts\tv0\tnamed\n' \
          + 'galena\tmodule\tP\thead\t-\t-\t-\t-\tm\tg\t\ts\tv0\tnamed\n'
CODES = '| `R10106 name_case_invalid` | x |\n| `R10204 keyword_foreign` | y |\n'
SPEC_MD = '# ex\n\n```quartzite\nfn a;\n```\n\n```quartzite\nfn b;\nmodule m; //~ R10204 keyword_foreign\n```\n' \
          '\n```quartzite\nfn ;\n```\n'
EXPECT = 'schema = 1\ncode = "R10106"\nslug = "name_case_invalid"\nstage = 1\n[[refuse]]\nat = "src/main.qz:2:4"\n'


def w(root, rel, text):
    p = os.path.join(root, *rel.split('/'))
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)


class EndToEnd(unittest.TestCase):
    def test_run(self):
        with tempfile.TemporaryDirectory() as root:
            w(root, check_grammar.GRAMMAR, GRAMMAR)
            w(root, check_grammar.KEYWORDS, TSV)
            w(root, check_grammar.CODES, CODES)
            w(root, 'docs/spec/lithos/x.md', SPEC_MD)
            case = 'conformance/lithos/R10106_name_case_invalid/'
            w(root, case + 'expect.toml', EXPECT)
            w(root, case + 'refuse/src/main.qz', 'fn a;\nfn _b;\n')
            w(root, case + 'accept/src/main.qz', 'fn a;\nfn b;\n')
            md = os.path.join(root, 'out.md')
            buf = io.StringIO()
            with redirect_stdout(buf):
                rc = check_grammar.main(['x', root, '--jobs', '1', '--md', md, '--list'])
            out = buf.getvalue()
            self.assertIn('"fence.pass": 2', out)
            self.assertIn('"fence.refused": 1', out)
            self.assertIn('"corpus.pass": 2', out)
            self.assertIn('"grammar_findings": 0', out)
            self.assertEqual(rc, 1)
            self.assertIn('x.md:13', out)   # first content line of the fence
            self.assertTrue(os.path.exists(md))


if __name__ == '__main__':
    unittest.main()
