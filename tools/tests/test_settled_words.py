"""N14-M276: the settled words stand in every program of the cases and the examples.

The old spellings are answered by the front end with the new words (registry near misses), so
no source under conformance/ or examples/ may still write them.
"""
import os
import re
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OLD = [
    ('take on a board path', re.compile(r'\bboard\.[\w.<>\[\]*]+?\.take\(')),
    ('supervise root with Watchdog', re.compile(r'\bsupervise (?:root|name): Watchdog\(')),
    ('fault call', re.compile(r'(?<![\w.])fault\((?=\.[a-z_]+\)|c\))')),
    ('dormant list', re.compile(r'\bdormant (?=\[)')),
]


def sources():
    for base in ('conformance', 'examples'):
        for d, dd, ff in os.walk(os.path.join(ROOT, base)):
            for f in ff:
                if f.endswith(('.qz', '.qzp')):
                    yield os.path.join(d, f)


class SettledWords(unittest.TestCase):
    def test_no_old_word_in_a_program(self):
        hits = []
        for p in sources():
            with open(p, encoding='utf-8', errors='replace') as fh:
                for n, line in enumerate(fh, 1):
                    for name, rx in OLD:
                        if rx.search(line):
                            hits.append('%s:%d %s' % (os.path.relpath(p, ROOT), n, name))
        self.assertEqual(hits[:10], [], '%d old words, first ten shown' % len(hits))


if __name__ == '__main__':
    unittest.main()
