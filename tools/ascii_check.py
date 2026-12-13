#!/usr/bin/env python3
"""ASCII, em dash and fence check.

usage: python3 -I tools/ascii_check.py <dir> [--list]

Over every text file under <dir> (.md .tsv .py .toml .txt .json .ebnf):
  non_ascii   bytes outside 0x00-0x7F (counted per byte; an em dash is three bytes but one em_dash)
  em_dash     U+2014 and U+2013 (en dash); write `--`
  ctrl        control bytes other than TAB, LF and a CR before LF
  odd_fences  .md files whose ``` / ~~~ fences do not close (counted per file)
  bad_utf8    files that are not valid UTF-8
Prints `ascii N em_dash N ctrl N odd_fences N bad_utf8 N files N` and `SUMMARY {..}`; exit 1 unless all zero.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _speclib as L  # noqa: E402
import _log  # noqa: E402

LOG = _log.get('tools')


# frob:tests tools/tests/test_ascii_links.py::Ascii.test_bad_utf8
def check_file(path):
    """Count the ASCII-rule violations of one file and locate them."""
    with open(path, 'rb') as f:
        b = f.read()
    res = {'non_ascii': 0, 'em_dash': 0, 'ctrl': 0, 'odd_fences': 0, 'bad_utf8': 0}
    where = []
    try:
        text = b.decode('utf-8')
    except UnicodeDecodeError:
        res['bad_utf8'] = 1
        text = b.decode('utf-8', errors='replace')
    for n, line in enumerate(text.split('\n'), 1):
        for col, ch in enumerate(line, 1):
            o = ord(ch)
            if ch in '\u2014\u2013':
                res['em_dash'] += 1
                where.append((n, col, 'em_dash'))
            if o > 127:
                res['non_ascii'] += len(ch.encode('utf-8'))
                if ch not in '\u2014\u2013':
                    where.append((n, col, 'non_ascii U+%04X' % o))
            elif (o < 32 and ch != '\t' and not (ch == '\r' and col == len(line))) or o == 127:
                res['ctrl'] += 1
                where.append((n, col, 'ctrl 0x%02x' % o))
    if path.endswith('.md'):
        open_fence = None
        for n, line, in_fence, _tag in L.fence_lines(text):
            if in_fence is None:
                open_fence = n if open_fence is None else None
        if open_fence is not None:
            res['odd_fences'] = 1
            where.append((open_fence, 1, 'fence opened here never closes'))
    return res, where


# frob:tests tools/tests/test_ascii_links.py::Ascii.test_bad_utf8
def main(argv):
    """Run the ASCII check over a directory; return the exit code."""
    if not argv or argv[0].startswith('-'):
        LOG.info(__doc__)
        return 2
    root = argv[0]
    show = '--list' in argv
    tot = {'non_ascii': 0, 'em_dash': 0, 'ctrl': 0, 'odd_fences': 0, 'bad_utf8': 0}
    files = L.walk_files(root, L.TEXT_EXT)
    for p in files:
        res, where = check_file(p)
        for k, v in res.items():
            tot[k] += v
        if show:
            for n, col, what in where:
                LOG.info('%s:%d:%d %s' % (L.rel(p, root), n, col, what))
    LOG.info('ascii %d em_dash %d ctrl %d odd_fences %d bad_utf8 %d files %d' % (
        tot['non_ascii'], tot['em_dash'], tot['ctrl'], tot['odd_fences'], tot['bad_utf8'], len(files)))
    fails = {k: v for k, v in sorted(tot.items()) if v}
    LOG.info('SUMMARY %s' % json.dumps(fails, sort_keys=True))
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
