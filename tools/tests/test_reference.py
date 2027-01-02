"""The tools of the reference of 1.0 on small folders: reference_grammar.py, reference_checks.py and reference_texts.py."""
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _fixture import write, run  # noqa: E402

# a reader with the options of ref/grammar_random.py: it accepts a text without the word `bad`
READER = '''import sys
page, files = sys.argv[2], sys.argv[4:]
assert sys.argv[1] == '--page' and open(page).read() and sys.argv[3] == '--verdict'
for f in files:
    t = open(f).read()
    i = t.find('bad')
    if 'silent' not in t:
        print(f + ': ' + ('accepted' if i < 0 else 'refused at %d:%d' % (t.count('\\n', 0, i) + 1, i - t.rfind('\\n', 0, i))))
'''
PAGE = '# 8. Pins\n\n```quartzite\nlet a = 1;\n```\n\n- in a list:\n  ```cuprite\n  board b rev a { }\n  ```\n\n```text\nbad\n```\n'


def tree(files, grammar=True):
    d = tempfile.mkdtemp(prefix='specfx_')
    for k, v in files.items():
        write(d, k, v)
    if grammar:
        write(d, 'quartzite/1.0/02_grammar.md', '# 2. The grammar\n')
        write(d, 'quartzite/1.0/ref/grammar_random.py', READER)
    return d


class Grammar(unittest.TestCase):
    def test_accepts_and_refuses(self):
        rc, out = run('reference_grammar.py', tree({'quartzite/1.0/08_pins.md': PAGE, 'quartzite/old.md': '```quartzite\nbad\n```\n'}), '--list')
        self.assertEqual(rc, 0, out)
        self.assertIn('accepted quartzite/1.0/08_pins.md:4', out)
        self.assertIn('pages 2 blocks 2 refused 0\nSUMMARY {}', out)
        page = PAGE.replace('rev a', 'bad').replace('let a = 1;', 'let a = 1;\nlet b = bad;')
        rc, out = run('reference_grammar.py', tree({'cuprite/1.0/01_board.md': page}))
        self.assertEqual(rc, 1, out)
        self.assertIn('ERROR refused cuprite/1.0/01_board.md:5:9 let b = bad;', out)
        self.assertIn('ERROR refused cuprite/1.0/01_board.md:10:11 board b bad { }', out)
        self.assertIn('SUMMARY {"refused": 2}', out)

    def test_a_block_without_an_answer(self):
        rc, out = run('reference_grammar.py', tree({'quartzite/1.0/08_pins.md': PAGE.replace('let a', 'silent')}))
        self.assertEqual(rc, 1, out)
        self.assertIn('ERROR no_verdict quartzite/1.0/08_pins.md:4', out)

    def test_without_page_02(self):
        rc, out = run('reference_grammar.py', tree({'quartzite/1.0/08_pins.md': PAGE}, grammar=False))
        self.assertEqual(rc, 1, out)
        self.assertIn('SUMMARY {"no_grammar": 1}', out)

    def test_without_the_folder(self):
        rc, out = run('reference_grammar.py', tree({'a.md': PAGE}, grammar=False))
        self.assertEqual((rc, out), (0, 'pages 0 blocks 0 refused 0\nSUMMARY {}\n'))


class Checks(unittest.TestCase):
    def checks(self, rows, files=None, *more):
        files = dict({'quartzite/1.0/08_pins.md': PAGE, 'quartzite/1.0/ref/checks.tsv': 'page\tcommand\tseconds\twants\n' + rows}, **(files or {}))
        d = tree(files, grammar=False)
        rc, out = run('reference_checks.py', d, *more)
        self.assertEqual(sorted(os.listdir(os.path.join(d, 'quartzite/1.0/ref'))),
                         sorted(os.path.basename(f) for f in files if '/ref/' in f))  # nothing is written into the tree
        return rc, out

    def test_all_pass(self):
        rc, out = self.checks('08\tpython3 -I a.py --check a.txt\t1\n08\tpython3 -I b.py\t1\t0 wrong$\n', {
            'quartzite/1.0/ref/a.py': 'import sys\nassert sys.argv[1:] == ["--check", "a.txt"] and open("../08_pins.md")\nopen("made", "w")\n',
            'quartzite/1.0/ref/b.py': 'open("made")\nprint("5 programs, 0 wrong")\n'})
        self.assertEqual(rc, 0, out)
        self.assertIn('pages 1 commands 2 failed 0\nSUMMARY {}', out)

    def test_a_status_and_an_output(self):
        rc, out = self.checks('08\tpython3 -I a.py\t1\n08\tpython3 -I b.py\t1\t 0 wrong$\n', {
            'quartzite/1.0/ref/a.py': 'raise SystemExit("line 7 differs")\n', 'quartzite/1.0/ref/b.py': 'print("5 programs, 10 wrong")\n'})
        self.assertEqual(rc, 1, out)
        self.assertIn('exit status 1; the end of its output:\n  | line 7 differs', out)
        self.assertIn('its output does not match  0 wrong$', out)
        self.assertIn('SUMMARY {"failed": 2}', out)

    def test_bad_tables(self):
        rc, out = self.checks('08\tpython3 -I a.py\n09\tpython3 -I a.py\t1\n08\tpython3 -I a.py\t61\n', {'quartzite/1.0/ref/a.py': ''}, '--list')
        self.assertEqual(rc, 1, out)
        for x in ('line 2 has not the columns', 'line 3: there is no page 09', 'page 08 has 61 seconds'):
            self.assertIn(x, out)
        rc, out = self.checks('08\tpython3 -I a.py\t1\n', {'quartzite/1.0/ref/a.py': ''}, '--page', 'quartzite/11')
        self.assertEqual(rc, 1, out)
        self.assertIn('no table has the page quartzite/11', out)

    @unittest.skipUnless(any(shutil.which(c) for c in ('cc', 'gcc', 'clang')) and os.name == 'posix', 'no C compiler')
    def test_a_program_in_c(self):
        rc, out = self.checks('08\tcc -O2 -o a a.c\t2\n08\t./a\t1\t^7$\n', {'quartzite/1.0/ref/a.c': '#include <stdio.h>\nint main(void) { puts("7"); return 0; }\n'})
        self.assertEqual(rc, 0, out)

    @unittest.skipUnless(os.name == 'posix', 'process groups')
    def test_too_slow(self):
        code = ('import importlib.util, os, sys, time\n'
                'spec = importlib.util.spec_from_file_location("reference_checks", %r)\n'
                'm = importlib.util.module_from_spec(spec)\nspec.loader.exec_module(m)\nbegin = time.monotonic()\n'
                'got = m.run(["python3", "-I", "-c", "import subprocess, sys; print(1, flush=True); '
                'subprocess.run([sys.executable, \'-I\', \'-c\', \'import time; time.sleep(60)\'])"], ".", 2)\n'
                'print(got, time.monotonic() - begin < 30)\n')
        d = tempfile.mkdtemp(prefix='specfx_')
        path = write(d, 'slow.py', code % os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'reference_checks.py'))
        p = subprocess.run([sys.executable, '-I', path], capture_output=True, text=True)
        self.assertEqual(p.stdout, "(None, '1\\n') True\n", p.stderr)


class Texts(unittest.TestCase):
    FILES = {
        'CODES.md': '# Codes\n\n| `Q34101 shared_outside` | old `<name>` | v0 | [a](a.md) | `c/` |\n'
                    '| `R25904 waiver_expired` | read after its date; a fixed `report` in plain `check`; template: "`<site>` is old" | v0 | [a](a.md) | `d/` |\n',
        'quartzite/06_diagnostics/s32_error_codes/04.md': '# 4\n\n| `Q34101 shared_outside` | old `<name>` | error | 3 | 21.1 | row |\n',
        'quartzite/1.0/TEXTS.tsv': 'code\tslug\ttext\tpage\nQ34101\tshared_outside\t`<x>` is shared: `a | b`\t11_sharing.md\n'
                                   'Q99999\tnowhere\tno row\t11_sharing.md\nR25904\twaiver_expired\t`<what>` is "over"\t18_rows.md\n'}

    def test_what_waits(self):
        rc, out = run('reference_texts.py', tree(self.FILES, grammar=False))
        self.assertEqual(rc, 0, out)
        self.assertIn('Q34101 shared_outside (11_sharing.md): `<x>` is shared: `a | b`\n', out)
        self.assertIn('texts that wait: 3', out)
        rc, out = run('reference_texts.py', tree({'a.md': ''}, grammar=False))
        self.assertEqual((rc, out), (0, 'texts that wait: 0\n'))

    def test_a_text_moves(self):
        d = tree(self.FILES, grammar=False)

        def read(name):
            with open(os.path.join(d, name), encoding='utf-8') as f:
                return f.read()
        rc, out = run('reference_texts.py', d, 'Q34101', 'Q99999', 'Q34102')
        self.assertEqual(rc, 1, out)
        self.assertIn('ERROR Q99999 has no row in CODES.md', out)
        self.assertIn('ERROR Q34102 has no row in TEXTS.tsv', out)
        self.assertEqual(read('CODES.md'), self.FILES['CODES.md'])
        rc, out = run('reference_texts.py', d, 'Q34101', 'R25904')
        self.assertEqual(rc, 0, out)
        self.assertIn('texts that wait: 1', out)
        self.assertIn('| `Q34101 shared_outside` | `<x>` is shared: `a \\| b` | v0 |', read('CODES.md'))
        self.assertIn('| fixed `report`; template: "`<what>` is \\"over\\"" | v0 |', read('CODES.md'))
        self.assertIn('| `Q34101 shared_outside` | `<x>` is shared: `a \\| b` | error |', read('quartzite/06_diagnostics/s32_error_codes/04.md'))
        self.assertEqual(read('quartzite/1.0/TEXTS.tsv'), 'code\tslug\ttext\tpage\nQ99999\tnowhere\tno row\t11_sharing.md\n')

    def test_two_texts_of_a_code(self):
        texts = 'code\tslug\ttext\tpage\nQ34101\tshared_outside\tone `<x>`\t05_layouts.md\nQ34101\tshared_outside\ttwo `<y>`\t05a_images.md\n'
        d = tree(dict(self.FILES, **{'quartzite/1.0/TEXTS.tsv': texts}), grammar=False)
        for word, says in (('Q34101', 'Q34101 has 2 texts, say which: Q34101=05 or Q34101=05a'), ('Q34101=0', 'Q34101 has no row in TEXTS.tsv')):
            rc, out = run('reference_texts.py', d, word)
            self.assertEqual(rc, 1, out)
            self.assertIn(says, out)
        rc, out = run('reference_texts.py', d, 'Q34101=05')
        self.assertEqual((rc, out), (0, 'texts that wait: 1\n'))
        with open(os.path.join(d, 'CODES.md'), encoding='utf-8') as f:
            self.assertIn('| `Q34101 shared_outside` | one `<x>` | v0 |', f.read())
        rc, out = run('reference_texts.py', d)
        self.assertEqual((rc, out), (0, 'Q34101 shared_outside (05a_images.md): two `<y>`\ntexts that wait: 1\n'))


if __name__ == '__main__':
    unittest.main()
