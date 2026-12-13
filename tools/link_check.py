#!/usr/bin/env python3
"""Relative link check for markdown.

usage: python3 -I tools/link_check.py <dir> [--no-anchors] [--list]

Every inline link `[text](target)` in a .md file under <dir>, outside fenced blocks and inline
code spans, whose target is not absolute (`http:`, `https:`, `mailto:`) must resolve:
  missing_file    the path (relative to the linking file) names no file or directory
  escapes_root    the path leaves <dir>
  missing_anchor  `#frag` names no heading slug (GitHub rules: lowercase, punctuation other than
                  `-` and `_` dropped, spaces to `-`, `-1`, `-2` .. for repeats) and no `<a id=..>`
                  / `<a name=..>` in the target file (anchors are checked in .md targets only)
Prints `links N ok N missing_file N missing_anchor N escapes_root N` and `SUMMARY {..}`.
"""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _speclib as L  # noqa: E402
import _log  # noqa: E402

LOG = _log.get('tools')

LINK_RE = re.compile(r'(?<!!)\[(?:[^\[\]]|\[[^\[\]]*\])*\]\(\s*(<[^>]*>|[^()\s]*(?:\([^()\s]*\)[^()\s]*)*)(?:\s+"[^"]*")?\s*\)')
IMG_RE = re.compile(r'!\[(?:[^\[\]])*\]\(\s*([^)\s]+)')
ANCHOR_TAG = re.compile(r'<a\s+(?:id|name)="([^"]+)"', re.I)


# frob:tests tools/tests/test_ascii_links.py::Links.test_links
def strip_code_spans(line):
    """Blank out inline code spans (backtick runs of equal length)."""
    out, i = [], 0
    while i < len(line):
        if line[i] == '`':
            j = i
            while j < len(line) and line[j] == '`':
                j += 1
            ticks = line[i:j]
            k = line.find(ticks, j)
            while k != -1 and k + len(ticks) < len(line) and line[k + len(ticks)] == '`':
                k = line.find(ticks, k + len(ticks) + 1)
            if k == -1:
                out.append(line[i:j])
                i = j
                continue
            out.append(' ' * (k + len(ticks) - i))
            i = k + len(ticks)
        else:
            out.append(line[i])
            i += 1
    return ''.join(out)


# frob:tests tools/tests/test_ascii_links.py::Links.test_links
def gh_slug(heading):
    """GitHub heading anchor slug."""
    h = heading.strip().lower()
    h = re.sub(r'<[^>]+>', '', h)
    h = re.sub(r'\[([^\]]*)\]\([^)]*\)', r'\1', h)  # link text only
    h = h.replace('`', '')
    h = re.sub(r'[^\w\- ]', '', h)
    return h.replace(' ', '-')


_anchor_cache = {}


# frob:tests tools/tests/test_ascii_links.py::Links.test_links
def anchors_of(path):
    """Anchors a markdown file defines, cached."""
    if path in _anchor_cache:
        return _anchor_cache[path]
    seen, out = {}, set()
    for _n, line, in_fence, _tag in L.fence_lines(L.read_text(path)):
        if in_fence:
            continue
        for m in ANCHOR_TAG.finditer(line):
            out.add(m.group(1))
        m = re.match(r'^(#{1,6})\s+(.*?)\s*#*\s*$', line)
        if m:
            s = gh_slug(m.group(2))
            k = seen.get(s, 0)
            out.add(s if k == 0 else '%s-%d' % (s, k))
            seen[s] = k + 1
    _anchor_cache[path] = out
    return out


# frob:tests tools/tests/test_ascii_links.py::Links.test_links
def links_in(text):
    """Yield (line, target) for links outside code."""
    for n, line, in_fence, _tag in L.fence_lines(text):
        if in_fence is not False:
            continue
        clean = strip_code_spans(line)
        for rx in (LINK_RE, IMG_RE):
            for m in rx.finditer(clean):
                yield n, m.group(1).strip('<>')


# frob:tests tools/tests/test_ascii_links.py::Links.test_links
def main(argv):
    """Run the relative link check; return the exit code."""
    if not argv or argv[0].startswith('-'):
        LOG.info(__doc__)
        return 2
    root = os.path.abspath(argv[0])
    check_anchors = '--no-anchors' not in argv
    show = '--list' in argv
    tot = {'links': 0, 'ok': 0, 'external': 0, 'missing_file': 0, 'missing_anchor': 0, 'escapes_root': 0}
    for path in L.walk_files(root, ('.md',)):
        for n, target in links_in(L.read_text(path)):
            tot['links'] += 1
            if re.match(r'^[a-z][a-z0-9+.-]*:', target, re.I):
                tot['external'] += 1
                continue
            file_part, _, frag = target.partition('#')
            dest = path if not file_part else os.path.normpath(os.path.join(os.path.dirname(path), file_part))
            kind = None
            if not (dest == root or dest.startswith(root + os.sep)):
                kind = 'escapes_root'
            elif not os.path.exists(dest):
                kind = 'missing_file'
            elif frag and check_anchors and dest.endswith('.md') and os.path.isfile(dest):
                if frag not in anchors_of(dest) and frag.lower() not in anchors_of(dest):
                    kind = 'missing_anchor'
            if kind:
                tot[kind] += 1
                if show:
                    LOG.info('%s:%d %s %s' % (L.rel(path, root), n, kind, target))
            else:
                tot['ok'] += 1
    LOG.info('links %d ok %d external %d missing_file %d missing_anchor %d escapes_root %d' % (
        tot['links'], tot['ok'], tot['external'], tot['missing_file'], tot['missing_anchor'], tot['escapes_root']))
    fails = {k: tot[k] for k in ('missing_file', 'missing_anchor', 'escapes_root') if tot[k]}
    LOG.info('SUMMARY %s' % json.dumps(fails, sort_keys=True))
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
