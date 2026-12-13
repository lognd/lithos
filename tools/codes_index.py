#!/usr/bin/env python3
"""Code index generator (the generated parts of CODES.md, a registry TSV, and an explain lookup).

usage: python3 -I tools/codes_index.py check   <spec dir> [--diff]
       python3 -I tools/codes_index.py tsv     <spec dir> <out.tsv> [--conformance <dir>]
       python3 -I tools/codes_index.py explain <spec dir> <code>

The per-product registry TOML files of lithos 4.11 and the nov14 R1 registry TSV were not delivered,
so CODES.md is the registry of record. `check` re-renders, from the parsed rows, the Contents list (counts
recomputed from the rows) and every table (rows sorted by code; the retired table in its own order) and
compares the result with CODES.md line for line; any difference fails (a stale count, an unsorted row,
a row the parser cannot read). `tsv` writes one row per code: code, slug, status (`active` or the
retired table status), section, tier, meaning (`\\|` unescaped), defining (link targets, `;`-joined),
cases (`;`-joined); with --conformance a `case_status` column (full, stub, missing; `-` for retired
numbers) read from `<dir>/<case path>/expect.toml`. `explain` prints one code's row, as `lithos explain`
would from the same data.
"""
import difflib
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _speclib as L  # noqa: E402
import _log  # noqa: E402

LOG = _log.get('tools')

ACTIVE_HEADER = ['| code and slug | meaning | tier | defining section | conformance case |', '|---|---|---|---|---|']


# frob:tests tools/tests/test_codes_index.py::CodesIndex.test_check_finds_stale_contents
def render(lines, reg):
    """CODES.md with Contents counts and section tables regenerated from reg."""
    counts = {}
    for sec, _code in reg.order:
        counts[sec] = counts.get(sec, 0) + 1
    out, sec, i = [], None, 0
    while i < len(lines):
        line = lines[i]
        if line.startswith('## '):
            sec = line[3:].strip()
        m = re.match(r'^- \[([^\]]+)\]\((#[^)]*)\) \((\d+) codes\)$', line)
        if m and sec == 'Contents':
            out.append('- [%s](%s) (%d codes)' % (m.group(1), m.group(2), counts.get(m.group(1), 0)))
            i += 1
            continue
        if sec in L.SECTION_LETTERS and line == ACTIVE_HEADER[0]:
            out.extend(ACTIVE_HEADER)
            i += 2
            while i < len(lines) and lines[i].startswith('|'):
                i += 1
            codes = sorted(c for s, c in reg.order if s == sec)
            for c in codes:
                r = reg.active[c]
                out.append('| `%s %s` | %s | %s | %s | %s |' % (c, r['slug'], r['meaning'], r['tier'], r['defining'], r['cases']))
            continue
        out.append(line)
        i += 1
    return out


# frob:tests tools/tests/test_codes_index.py::CodesIndex.test_case_status_column
def unesc(s):
    """Undo the markdown table escape of a pipe."""
    return s.replace('\\|', '|')


# frob:tests tools/tests/test_codes_index.py::CodesIndex.test_case_status_column
def link_targets(cell):
    """Semicolon-joined link targets of a table cell, or "-"."""
    return ';'.join(re.findall(r'\]\(([^)]+)\)', cell)) or '-'


# frob:tests tools/tests/test_codes_index.py::CodesIndex.test_case_status_column
def case_status(conf, cases_cell):
    """Best conformance status of a row: full, stub or missing."""
    paths = L.case_paths(cases_cell)
    if not paths:
        return 'missing'
    best = 'missing'
    for p in paths:
        exp = os.path.join(conf, *p[len('conformance/'):].rstrip('/').split('/'), 'expect.toml')
        if os.path.isfile(exp):
            stub = re.search(r'^status\s*=\s*"stub"', L.read_text(exp), re.M)
            st = 'stub' if stub else 'full'
            if st == 'full' or best == 'missing':
                best = st
    return best


# frob:tests tools/tests/test_codes_index.py::CodesIndex.test_case_status_column
def main(argv):
    """Run the check, tsv or explain verb; return the exit code."""
    if len(argv) < 2 or argv[0] not in ('check', 'tsv', 'explain'):
        LOG.info(__doc__)
        return 2
    verb, spec = argv[0], argv[1]
    path = os.path.join(spec, 'CODES.md')
    reg = L.parse_codes(path)
    if verb == 'check':
        lines = L.read_text(path).split('\n')
        new = render(lines, reg)
        head = ('rows %d (active %d, retired %d); parse problems %d' % (
            len(reg.active) + len(reg.retired), len(reg.active), len(reg.retired), len(reg.problems)))
        if new == lines and not reg.problems:
            LOG.info(head + '; regenerated index equals CODES.md')
            LOG.info('SUMMARY {}')
            return 0
        diff = list(difflib.unified_diff(lines, new, 'CODES.md', 'regenerated', lineterm='', n=0))
        changed = sum(1 for d in diff if d.startswith('-') and not d.startswith('---'))
        LOG.info(head + '; regenerated index differs in %d lines' % changed)
        if '--diff' in argv:
            for d in diff:
                LOG.info(d[:240])
        LOG.info('SUMMARY {"index_differs": %d}' % changed)
        return 1
    if verb == 'explain':
        code = argv[2]
        if code in reg.active:
            r = reg.active[code]
            LOG.info('%s %s (%s, %s): %s' % (code, r['slug'], r['section'], r['tier'], unesc(r['meaning'])))
            LOG.info('defined in: %s' % link_targets(r['defining']))
            LOG.info('case: %s' % ';'.join(L.case_paths(r['cases'])))
            return 0
        if code in reg.retired:
            r = reg.retired[code]
            LOG.info('%s %s: %s; %s' % (code, r['slug'], r['status'], unesc(r['note']).replace('`', '')))
            return 0
        LOG.info('%s: not a registered number' % code)
        return 1
    out = argv[2]
    conf = argv[argv.index('--conformance') + 1] if '--conformance' in argv else None
    cols = ['code', 'slug', 'status', 'section', 'tier', 'meaning', 'defining', 'cases'] + (['case_status'] if conf else [])
    rows = []
    for code in sorted(reg.active):
        r = reg.active[code]
        row = [code, r['slug'], 'active', r['section'], r['tier'], unesc(r['meaning']), link_targets(r['defining']),
               ';'.join(L.case_paths(r['cases']))]
        if conf:
            row.append(case_status(conf, r['cases']))
        rows.append(row)
    for code in sorted(reg.retired):
        r = reg.retired[code]
        row = [code, r['slug'], r['status'], '-', '-', unesc(r['note']).replace('`', ''), '-', '-'] + (['-'] if conf else [])
        rows.append(row)
    with open(out, 'w', encoding='utf-8', newline='\n') as f:
        f.write('\t'.join(cols) + '\n')
        for row in rows:
            f.write('\t'.join(x.replace('\t', ' ') for x in row) + '\n')
    LOG.info('wrote %s: %d rows' % (out, len(rows)))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
