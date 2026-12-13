"""Test of the lithos addition to the imported check_grammar.py: `corpus_blocks` (ticket QCF4TWP).

check_grammar.py runs its gate at import time, so the function is lifted out of its source with `ast`.
Run: python -I -m unittest discover -s tools/grammar/tests -t tools/grammar/tests
"""
import ast
import os
import re
import tempfile
import unittest

SRC = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'check_grammar.py')


def load():
    with open(SRC, encoding='utf-8') as fh:
        tree = ast.parse(fh.read())
    keep = [n for n in tree.body if (isinstance(n, ast.FunctionDef) and n.name == 'corpus_blocks')
            or (isinstance(n, ast.Assign) and any(getattr(t, 'id', '') == 'EXT_TAG' for t in n.targets))]
    ns = {'os': os, 're': re}
    exec(compile(ast.Module(body=keep, type_ignores=[]), SRC, 'exec'), ns)
    return ns['corpus_blocks']


def w(root, rel, text):
    p = os.path.join(root, *rel.split('/'))
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)


class CorpusBlocks(unittest.TestCase):
    def test_expectations(self):
        cb = load()
        with tempfile.TemporaryDirectory() as tmp:
            c = os.path.join(tmp, 'conformance')
            w(c, 'lithos/R10204_x/expect.toml', 'schema = 1\ncode = "R10204"\nstage = 1\n[[refuse]]\nat = "src/main.qz:2:1"\n')
            w(c, 'lithos/R10204_x/refuse/src/main.qz', 'fn a;\nmodule m;\n')
            w(c, 'lithos/R10204_x/refuse/src/other.gln', 'module m;\n')
            w(c, 'lithos/R10204_x/accept/src/main.qz', 'fn a;\n')
            w(c, 'quartzite/Q20001_y/expect.toml', 'schema = 1\ncode = "Q20001"\nstage = 2\n[[refuse]]\nat = "src/main.qz:1:1"\n')
            w(c, 'quartzite/Q20001_y/refuse/src/main.qz', 'fn a;\n')
            w(c, 'quartzite/_examples/valid/a.qzp', 'bus b { }\n')
            w(c, 'quartzite/_examples/valid/notes.md', 'x\n')
            got = {b['file']: (b['tag'], b['card_refuse_code'], b['refuse_line']) for b in cb(c)}
        self.assertEqual(got, {
            'conformance/lithos/R10204_x/accept/src/main.qz': ('quartzite', None, None),
            'conformance/lithos/R10204_x/refuse/src/main.qz': ('quartzite', 'R10204', 2),
            'conformance/lithos/R10204_x/refuse/src/other.gln': ('galena', None, None),
            'conformance/quartzite/Q20001_y/refuse/src/main.qz': ('quartzite', None, None),
            'conformance/quartzite/_examples/valid/a.qzp': ('qzp', None, None),
        })


if __name__ == '__main__':
    unittest.main()
