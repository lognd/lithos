"""Test of the lithos addition to check_grammar.py: `load_facts`, the <FACT> table loader (ticket PK3D574, N14-L354).

check_grammar.py runs its gate at import time, so the function is lifted out of its source with `ast`.
Run: python -I -m unittest discover -s tools/grammar/tests -t tools/grammar/tests
"""
import ast
import csv
import os
import tempfile
import unittest

SRC = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'check_grammar.py')


def load():
    with open(SRC, encoding='utf-8') as fh:
        tree = ast.parse(fh.read())
    keep = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == 'load_facts']
    ns = {'os': os, 'csv': csv}
    exec(compile(ast.Module(body=keep, type_ignores=[]), SRC, 'exec'), ns)
    return ns['load_facts']


class LoadFacts(unittest.TestCase):
    def test_absent_file_is_empty(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(load()(os.path.join(tmp, 'facts.tsv')), {})

    def test_rows_join_every_product_unless_scoped(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = os.path.join(tmp, 'facts.tsv')
            with open(p, 'w', encoding='utf-8', newline='\n') as f:
                f.write('word\targs\tadmits\tgroup\trepeat\tmeaning\tsection\ttier\n'
                        'rw\t0\tregister|regmap_entry\taccess\tonce\taccess\tlithos 3.6\tv0\n'
                        'ro\t0\tregister|regmap_entry\taccess\tonce\taccess\tlithos 3.6\tv0\n')
            self.assertEqual(load()(p), {'kernel': {'rw', 'ro'}})
            with open(p, 'w', encoding='utf-8', newline='\n') as f:
                f.write('product\tword\targs\n'
                        'quartzite\tlatched\t0\n'
                        '\tw1c\t0\n')
            self.assertEqual(load()(p), {'quartzite': {'latched'}, 'kernel': {'w1c'}})


if __name__ == '__main__':
    unittest.main()
