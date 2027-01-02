#!/usr/bin/env python3
"""Grammar gate of the reference of 1.0: the examples of its pages, read with the closed grammar of page 02.

usage: python3 -I tools/reference_grammar.py <spec dir> [--list]

Every fenced block tagged `quartzite`, `cuprite` or `qzp` in a page below <spec dir>/<product>/1.0/ has to be accepted by
the grammar of quartzite/1.0/02_grammar.md. The verdict is that of the reader beside this page, ref/grammar_random.py.
tools/grammar/check_grammar.py reads the old grammar and leaves these pages out.
  quartzite   a program (`.qz`)
  cuprite     a board (`.cup`); a part file (`.cupp`) when it begins with `facet`
  qzp         a fact file
A text that is wrong on purpose, or a piece of one, has the tag `text`.
Fails (exit 1) on:
  refused      a block that the grammar refuses; the place is a line and column of the page
  no_grammar   pages with such blocks, but no page 02 or no reader beside it
  no_verdict   the reader did not answer for every block
Prints `pages N blocks N refused N` and `SUMMARY {..}`; --list prints every block. Without a folder 1.0 it passes.
"""
import json
import os
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _speclib as L  # noqa: E402
import _log  # noqa: E402

LOG = _log.get('tools')

GRAMMAR = 'quartzite/1.0/02_grammar.md'
READER = 'quartzite/1.0/ref/grammar_random.py'
TAGS = {'quartzite': '.qz', 'cuprite': '.cup', 'qzp': '.qzp'}
VERDICT = re.compile(r'^(\S+): (accepted|refused at (\d+):(\d+))$', re.M)
PART_FILE = re.compile(r'(?:\s|//[^\n]*\n)*facet\b')


# frob:tests tools/tests/test_reference.py::Grammar.test_accepts_and_refuses
def pages(spec):
    """The markdown files below a folder `1.0`, relative to the spec directory."""
    out = [L.rel(p, spec) for p in L.walk_files(spec, ('.md',))]
    return [r for r in out if '/1.0/' in '/' + r]


# frob:tests tools/tests/test_reference.py::Grammar.test_accepts_and_refuses
def blocks(text):
    """(line of the first line of the text, indentation, extension, text) of each block with a tag of TAGS."""
    out, start, body = [], 0, None
    for n, line, in_fence, tag in L.fence_lines(text):
        if in_fence is None and body is None:
            start, body, indent = n + 1, [], len(line) - len(line.lstrip())
        elif in_fence is None:
            if tag in TAGS:
                source = '\n'.join(x[indent:] if not x[:indent].strip() else x for x in body)
                ext = '.cupp' if tag == 'cuprite' and PART_FILE.match(source) else TAGS[tag]
                out.append((start, indent, ext, source))
            body = None
        elif body is not None:
            body.append(line)
    return out


# frob:tests tools/tests/test_reference.py::Grammar.test_accepts_and_refuses
def verdicts(spec, found):
    """{number of the block: None, or (line, column) at which the grammar stops}, and what the reader said on stderr."""
    reader, page = (os.path.abspath(os.path.join(spec, *x.split('/'))) for x in (READER, GRAMMAR))
    out, said = {}, ''
    with tempfile.TemporaryDirectory() as d:
        names = []
        for i, (_page, _line, _indent, ext, source) in enumerate(found):
            names.append('%d%s' % (i, ext))
            with open(os.path.join(d, names[-1]), 'w', encoding='utf-8', newline='\n') as f:
                f.write(source)
        for k in range(0, len(names), 200):  # the length of a command line has a limit
            p = subprocess.run([sys.executable, '-I', reader, '--page', page, '--verdict'] + names[k:k + 200],
                               cwd=d, capture_output=True, text=True, encoding='utf-8')
            said += p.stderr
            for m in VERDICT.finditer(p.stdout):
                out[int(m.group(1).split('.')[0])] = (int(m.group(3)), int(m.group(4))) if m.group(3) else None
    return out, said


# frob:tests tools/tests/test_reference.py::Grammar.test_accepts_and_refuses
def main(argv):
    """Read every block of the pages of 1.0; return the exit code."""
    if not argv or argv[0].startswith('-'):
        LOG.info(__doc__)
        return 2
    spec, show = argv[0], '--list' in argv
    names, fails = pages(spec), {}
    found = [(r,) + b for r in names for b in blocks(L.read_text(os.path.join(spec, *r.split('/'))))]
    if found and not all(os.path.isfile(os.path.join(spec, *x.split('/'))) for x in (GRAMMAR, READER)):
        fails['no_grammar'] = 1
        LOG.info('ERROR no_grammar %s or %s is not there' % (GRAMMAR, READER))
        found = []
    answers, said = verdicts(spec, found) if found else ({}, '')
    for i, (page, line, indent, _ext, source) in enumerate(found):
        if i not in answers:
            fails['no_verdict'] = fails.get('no_verdict', 0) + 1
            LOG.info('ERROR no_verdict %s:%d' % (page, line))
        elif answers[i]:
            row, column = answers[i]
            fails['refused'] = fails.get('refused', 0) + 1
            LOG.info('ERROR refused %s:%d:%d %s' % (page, line + row - 1, column + indent, (source.split('\n') + [''])[row - 1].strip()))
        elif show:
            LOG.info('accepted %s:%d' % (page, line))
    if 'no_verdict' in fails:
        LOG.info(said.strip()[-800:])
    LOG.info('pages %d blocks %d refused %d' % (len(names), len(found), fails.get('refused', 0)))
    LOG.info('SUMMARY %s' % json.dumps(fails, sort_keys=True))
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
