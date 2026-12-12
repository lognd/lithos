import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _fixture import write, run  # noqa: E402


def tree(files):
    d = tempfile.mkdtemp(prefix='specfx_')
    for k, v in files.items():
        write(d, k, v)
    return d


class Ascii(unittest.TestCase):
    def test_clean(self):
        rc, out = run('ascii_check.py', tree({'a.md': '# a\n\n```text\nx -- y\n```\n', 'k.tsv': 'a\tb\n'}))
        self.assertEqual(rc, 0, out)
        self.assertIn('ascii 0 em_dash 0 ctrl 0 odd_fences 0 bad_utf8 0 files 2', out)

    def test_em_dash_non_ascii_ctrl(self):
        rc, out = run('ascii_check.py', tree({'a.md': 'x \u2014 y \u00e9\x07\n'}), '--list')
        self.assertEqual(rc, 1)
        self.assertIn('ascii 5 em_dash 1 ctrl 1', out)
        self.assertIn('a.md:1:3 em_dash', out)
        self.assertIn('non_ascii U+00E9', out)

    def test_crlf_is_not_ctrl(self):
        rc, out = run('ascii_check.py', tree({'a.md': 'x\r\ny\r\n'}))
        self.assertEqual(rc, 0, out)

    def test_odd_fence(self):
        rc, out = run('ascii_check.py', tree({'a.md': '```toml\nx\n````\n\n```\n'}), '--list')
        self.assertEqual(rc, 1)
        self.assertIn('odd_fences 1', out)
        self.assertIn('a.md:5:1 fence opened here never closes', out)

    def test_bad_utf8(self):
        d = tree({})
        with open(os.path.join(d, 'b.md'), 'wb') as f:
            f.write(b'ok \xff\n')
        rc, out = run('ascii_check.py', d)
        self.assertIn('bad_utf8 1', out)


class Links(unittest.TestCase):
    def test_links(self):
        d = tree({
            'a.md': '# Title One\n\n## Rules: the `x` part\n\n## Rules: the `x` part\n\n<a id="n14-l1"></a> row\n'
                    '[ok](b/c.md) [ok2](#title-one) [ok3](#rules-the-x-part-1) [ok4](b/c.md#deep) [ok5](#n14-l1)\n'
                    '[ext](https://x.org/y) [dir](b/) [img](b/c.md)\n'
                    '`[not](nope.md)` and\n```\n[not](nope.md)\n```\n',
            'b/c.md': '### Deep\n[up](../a.md#rules-the-x-part) [bad](../zz.md) [badanc](../a.md#nope) [out](../../x.md)\n',
        })
        rc, out = run('link_check.py', d, '--list')
        self.assertEqual(rc, 1, out)
        self.assertIn('links 12 ok 8 external 1 missing_file 1 missing_anchor 1 escapes_root 1', out)
        self.assertIn('b/c.md:2 missing_anchor ../a.md#nope', out)

    def test_parens_in_target_and_no_anchor_mode(self):
        d = tree({'a.md': '[x](b_(1).md) [y](b_(1).md#nope)\n', 'b_(1).md': 'hi\n'})
        rc, out = run('link_check.py', d, '--no-anchors')
        self.assertEqual(rc, 0, out)


if __name__ == '__main__':
    unittest.main()
