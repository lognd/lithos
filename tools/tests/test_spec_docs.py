"""docs/spec pages carry a Status line and are reachable from the docs index.

Mirrors the frob rules DOC003 (doc-status-header) and DOC007 (orphan-doc-page) for docs/spec,
which frob.toml excludes from the frob run; this test is what keeps the tree clean.
A link to a directory reaches its README.md, or else its first markdown file in name order.
"""
import os
import re
import subprocess
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
VOCAB = ('current', 'draft', 'historical', 'generated')
LINK = re.compile(r'(?<!!)\[[^\]]*\]\(\s*(<[^>]*>|[^()\s]*(?:\([^()\s]*\)[^()\s]*)*)')
FENCE = re.compile(r'^\s*(```|~~~)')


def tracked_md():
    out = subprocess.run(['git', 'ls-files', '*.md'], cwd=ROOT, capture_output=True, check=True)
    return sorted(p for p in out.stdout.decode().split('\n') if p and not p.startswith(('archive/', 'board_study/')))


def read(rel):
    with open(os.path.join(ROOT, rel), encoding='utf-8') as fh:
        return fh.read().split('\n')


def status_of(lines):
    """The Status value in the header block after the first title, or None."""
    i = next((k for k, l in enumerate(lines) if l.startswith('# ')), None)
    if i is None:
        return None
    for l in lines[i + 1:i + 8]:
        m = re.match(r'(?:> )?(?:\*\*)?Status:?(?:\*\*)?:?\s*(.*)', l)
        if m:
            return m.group(1).split('|')[0].strip()
    return None


def targets(rel, lines, md):
    base = os.path.dirname(rel)
    fenced = False
    for l in lines:
        if FENCE.match(l):
            fenced = not fenced
        if fenced:
            continue
        for m in LINK.finditer(re.sub(r'`[^`]*`', '', l)):
            t = m.group(1).strip('<>').split('#')[0]
            if not t or re.match(r'[a-z]+:', t):
                continue
            p = os.path.normpath(os.path.join(base, t)).replace('\\', '/')
            if p in md:
                yield p
            else:
                kids = sorted(k for k in md if os.path.dirname(k) == p)
                if p + '/README.md' in md:
                    yield p + '/README.md'
                elif kids:
                    yield kids[0]


class SpecDocs(unittest.TestCase):
    def test_every_spec_page_has_a_status_in_the_vocabulary(self):
        bad = []
        for rel in tracked_md():
            if rel.startswith('docs/spec/'):
                s = status_of(read(rel))
                if s is None or not (s in VOCAB or s.startswith('superseded-by')):
                    bad.append((rel, s))
        self.assertEqual(bad, [])

    def test_every_spec_page_is_reachable_from_the_docs_index(self):
        md = set(tracked_md())
        seen = set()
        todo = ['docs/README.md'] + [p for p in md if not p.startswith('docs/')]
        while todo:
            p = todo.pop()
            if p in seen:
                continue
            seen.add(p)
            todo.extend(targets(p, read(p), md))
        orphans = sorted(p for p in md if p.startswith('docs/spec/') and p not in seen)
        self.assertEqual(orphans, [])


if __name__ == '__main__':
    unittest.main()
