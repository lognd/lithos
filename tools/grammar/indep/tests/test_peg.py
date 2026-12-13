"""Tests of tools/grammar/peg.py: the grammar loader, closure checks, interpreter, refusals.

Fixtures are inline grammar strings; nothing here reads docs/spec.
Run: python -I -m unittest discover -s tools/grammar/tests -t tools/grammar/tests
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import peg  # noqa: E402


def tables(**kw):
    t = {k: set(v) for k, v in kw.items()}
    return peg.Tables(t)


class Loader(unittest.TestCase):
    def test_rules_continuations_comments(self):
        g = peg.load_grammar('''
// header comment
a   := "x" b   // trailing note
     | "y"
b   := /[0-9]+/  // R10101 lexical_invalid
''')
        self.assertEqual(list(g.rules), ['a', 'b'])
        self.assertEqual(g.notes['a'], 'trailing note')
        self.assertIn('R10101', g.notes['b'])
        self.assertEqual(g.rules['a'][0], 'choice')

    def test_regex_with_escaped_slash_and_class_slash(self):
        g = peg.load_grammar(r'A := /[\/^]x|a\/b/ "q"' + '\n' + r'B := /[/]/' + '\n')
        self.assertEqual(g.rules['A'][0], 'seq')
        self.assertEqual(g.rules['A'][1][0], ('re', r'[\/^]x|a\/b'))
        self.assertEqual(g.rules['B'], ('re', '[/]'))

    def test_prefix_postfix_tables(self):
        g = peg.load_grammar('r := !^"." &<HEAD> x* [y] (x | y)+\nx := "x"\ny := "y"\n')
        seq = g.rules['r']
        self.assertEqual(seq[1][0], ('not', ('notrivia', ('lit', '.'))))
        self.assertEqual(seq[1][1], ('and', ('table', 'HEAD')))
        self.assertEqual(seq[1][2], ('star', ('ref', 'x')))
        self.assertEqual(seq[1][3], ('opt', ('ref', 'y')))
        self.assertEqual(seq[1][4][0], 'plus')

    def test_postfix_question_recorded(self):
        g = peg.load_grammar('r := "a" ("b")? "c"\n')
        self.assertEqual(g.rules['r'][1][1], ('opt', ('lit', 'b')))
        self.assertEqual(g.postfix_q, ['r'])

    def test_extract_peg_fence(self):
        md = 'intro\n\n```peg\nfile := "a"\n```\n\n```text\nx := y\n```\n'
        self.assertEqual(peg.extract_peg(md).strip(), 'file := "a"')


class Closure(unittest.TestCase):
    def test_undefined_and_unreachable(self):
        g = peg.load_grammar('file := a zz\na := "a"\norphan := "o"\n')
        f = g.check_closure('file', set())
        kinds = {(x[0], x[1]) for x in f}
        self.assertIn(('undefined', 'zz'), kinds)
        self.assertIn(('unreachable', 'orphan'), kinds)

    def test_undefined_table(self):
        g = peg.load_grammar('file := <NOPE>\n')
        f = g.check_closure('file', {'HEAD'})
        self.assertIn(('undefined_table', 'NOPE'), {(x[0], x[1]) for x in f})

    def test_left_recursion_direct_indirect_nullable(self):
        g = peg.load_grammar('file := a\na := b "x" | "y"\nb := [c] a\nc := "c"\n')
        lr = [x for x in g.check_closure('file', set()) if x[0] == 'left_recursion']
        self.assertTrue(lr)
        g2 = peg.load_grammar('file := "a" file | "b"\n')
        self.assertFalse([x for x in g2.check_closure('file', set()) if x[0] == 'left_recursion'])

    def test_left_recursion_through_predicate(self):
        g = peg.load_grammar('file := !file "a"\n')
        self.assertTrue([x for x in g.check_closure('file', set()) if x[0] == 'left_recursion'])

    def test_nullable_loop(self):
        g = peg.load_grammar('file := ["a"]*\n')
        self.assertTrue([x for x in g.check_closure('file', set()) if x[0] == 'nullable_repeat'])


class Interp(unittest.TestCase):
    G = '''
file   := entry* EOF
EOF    := !/[\\s\\S]/
WORD   := /[A-Za-z][A-Za-z0-9_]*/
NUM    := /[0-9]+/ [UNIT]
UNIT   := /[a-z]+/
entry  := "let" WORD "=" NUM ";" | "if" "(" ")" ";" | <HEAD> WORD ";" | "a" "." ^"b" ";"
'''

    def parser(self, **tb):
        return peg.Parser(peg.load_grammar(self.G), tables(**tb) if tb else tables(HEAD={'fn'}))

    def test_trivia_skipped_in_syntactic_not_lexical(self):
        p = self.parser()
        self.assertTrue(p.parse('let  x = 10mm ;  // c\n').ok)
        self.assertFalse(p.parse('let x = 10 mm;').ok)   # NUM is lexical: no trivia before UNIT

    def test_word_boundary_on_terminals(self):
        p = self.parser()
        self.assertFalse(p.parse('letx = 1;').ok)
        self.assertTrue(p.parse('if();').ok)

    def test_notrivia_prefix(self):
        p = self.parser()
        self.assertTrue(p.parse('a .b;').ok)
        self.assertFalse(p.parse('a. b;').ok)

    def test_table_words_and_head2(self):
        g = peg.load_grammar('file := (<HEAD2> | <HEAD>) /[a-z]+/ ";"\n')
        p = peg.Parser(g, tables(HEAD={'fn', 'pure'}, HEAD2={'pure fn'}))
        self.assertTrue(p.parse('pure \t fn f;').ok)
        self.assertTrue(p.parse('fn f;').ok)
        self.assertFalse(p.parse('fnx f;').ok)

    def test_ordered_choice_commits(self):
        g = peg.load_grammar('file := (a | ab) "c"\na := "a"\nab := "a" "b"\n')
        p = peg.Parser(g, tables())
        self.assertFalse(p.parse('a b c').ok)   # `a` taken, `ab` never tried after "c" fails
        self.assertTrue(p.parse('a c').ok)

    def test_farthest_failure_and_expected(self):
        p = self.parser()
        r = p.parse('let x = ;')
        self.assertFalse(r.ok)
        self.assertEqual(r.farthest, len('let x = '))
        self.assertTrue(r.expected)

    def test_tree(self):
        p = self.parser()
        r = p.parse('fn f;')
        names = [n.name for n in r.tree.walk()]
        self.assertIn('entry', names)
        self.assertEqual(r.tree.find('entry')[0].start, 0)
        self.assertEqual(repr(r.tree.find('entry')[0]), 'entry[0:5]')


class Refusals(unittest.TestCase):
    G = '''
file    := entry* EOF
EOF     := !/[\\s\\S]/
entry   := "x" name ";" | refusal
refusal := refuse_head
name    := refuse_under | /[a-z]+/
refuse_under := /_[a-z]+/          // R10106 name_case_invalid
refuse_head  := /[a-z]+/ ^/[ \\t]+/ /[a-z]+/   // near<HEAD>: R10212 keyword_near_miss, else R10201 syntax_unexpected
'''

    def test_refusal_never_matches_in_accept(self):
        p = peg.Parser(peg.load_grammar(self.G), tables(HEAD={'module'}))
        r = p.parse('x _a;')
        self.assertFalse(r.ok)

    def test_diagnose_selects_refusal(self):
        p = peg.Parser(peg.load_grammar(self.G), tables(HEAD={'module'}))
        d = p.diagnose('x a;\nx _ab;\n')
        self.assertEqual((d.code, d.pos), ('R10106', 7))
        self.assertIn('R10106 name_case_invalid @7', repr(d))

    def test_near_miss(self):
        p = peg.Parser(peg.load_grammar(self.G), tables(HEAD={'module'}))
        d = p.diagnose('modle m;\n')
        self.assertEqual(d.code, 'R10212')
        d = p.diagnose('zzzzz m;\n')
        self.assertEqual(d.code, 'R10201')

    def test_no_candidate_is_syntax_unexpected_at_f(self):
        p = peg.Parser(peg.load_grammar(self.G), tables(HEAD={'module'}))
        d = p.diagnose('x a b c d e f')
        self.assertEqual(d.code, 'R10201')

    def test_edit_distance(self):
        self.assertEqual(peg.osa('module', 'modlue'), 1)
        self.assertEqual(peg.osa('module', 'modle'), 1)
        self.assertEqual(peg.osa('abc', 'xyz'), 3)

    def test_near_miss_rules(self):
        nm = peg.near_miss('modle', {'module', 'model'}, {})
        self.assertEqual(sorted(nm), ['model', 'module'])
        self.assertEqual(peg.near_miss('fx', {'fn'}, {}), [])
        self.assertEqual(peg.near_miss('task', {'tsk_x'}, {'tsk_x': {'task'}}), ['tsk_x'])


class ErrorTokens(unittest.TestCase):
    def test_error_tokens(self):
        sre = r'"(?:[^"\\\n]|\\["\\n])*"'
        self.assertIsNone(peg.first_error_token('a = "ok"; // caf\n', sre))
        self.assertEqual(peg.first_error_token('a = 1;\r b', sre), 6)
        self.assertEqual(peg.first_error_token('a = "x\\q";', sre), 4)
        self.assertEqual(peg.first_error_token('a\x01', sre), 1)
        self.assertIsNone(peg.first_error_token('// "\n', sre))
        self.assertIsNone(peg.first_error_token('a = "\xe9";', sre))      # inside a string: legal
        self.assertEqual(peg.first_error_token('a \xe9;', sre), 2)           # outside: error token
        self.assertEqual(peg.first_error_token('a = "\r";', sre), 5)         # lone CR: everywhere


if __name__ == '__main__':
    unittest.main()
