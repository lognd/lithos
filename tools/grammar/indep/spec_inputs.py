"""Inputs of the grammar runner: spec fences, `//~` annotations, registry tables, case expectations."""
import os
import re
import sys

import peg

sys.path.append(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
import _log  # noqa: E402

LOG = _log.get_err('tools.err')

FENCE_OPEN = re.compile(r'^( *)(`{3,}|~{3,})\s*([^\s`]*)\s*$')
ANNOT = re.compile(r'//~\s*([A-Z]\d{5})\b')
SOURCE_TAGS = {'quartzite': ('quartzite', False), 'qzp': ('quartzite', True), 'galena': ('galena', False),
               'cuprite': ('cuprite', False), 'hematite': ('hematite', False), 'fluorite': ('fluorite', False)}
EXT = {'.qz': ('quartzite', False), '.qzp': ('quartzite', True), '.qzf': ('quartzite', True),
       '.gln': ('galena', False), '.cup': ('cuprite', False), '.hem': ('hematite', False),
       '.flu': ('fluorite', False)}
PRODUCTS = ('quartzite', 'galena', 'cuprite', 'hematite', 'fluorite')


class Fence:
    """A fenced block: tag, first content line, text (indent removed)."""
    def __init__(self, tag, line, text):
        self.tag, self.line, self.text = tag, line, text   # line: 1-based line of the first content line


# frob:tests tools/grammar/indep/tests/test_inputs.py::Fences.test_fences_and_lines
def fences(md):
    """Every fenced block of a markdown text."""
    out, lines, i = [], md.split('\n'), 0
    while i < len(lines):
        m = FENCE_OPEN.match(lines[i])
        if not m:
            i += 1
            continue
        indent, mark, tag = len(m.group(1)), m.group(2), m.group(3)
        body, j = [], i + 1
        close = re.compile(r'^ *' + re.escape(mark[0]) + '{%d,}\\s*$' % len(mark))
        while j < len(lines) and not close.match(lines[j]):
            ln = lines[j]
            k = 0
            while k < indent and k < len(ln) and ln[k] == ' ':
                k += 1
            body.append(ln[k:])
            j += 1
        out.append(Fence(tag, i + 2, '\n'.join(body) + '\n' if body else ''))
        i = j + 1
    return out


# frob:tests tools/grammar/indep/tests/test_inputs.py::Fences.test_annotation
def annotation(text):
    """The first `//~ <code>` of a source text: (code, line), else None."""
    for n, ln in enumerate(text.split('\n'), 1):
        m = ANNOT.search(ln)
        if m:
            return m.group(1), n
    return None


# frob:tests tools/grammar/indep/tests/test_inputs.py::Registry.test_product_of
def product_of_tag(tag):
    """(product, profile) of a fence tag, else None."""
    return SOURCE_TAGS.get(tag)


# frob:tests tools/grammar/indep/tests/test_inputs.py::Registry.test_product_of
def product_of_ext(ext):
    """(product, profile) of a file extension, else None."""
    return EXT.get(ext)


# frob:tests tools/grammar/indep/tests/test_inputs.py::Registry.test_tables_program_vs_profile
def load_rows(tsv):
    """keywords.tsv text -> list of row dicts."""
    lines = [ln for ln in tsv.split('\n') if ln.strip()]
    hdr = lines[0].split('\t')
    return [dict(zip(hdr, ln.split('\t'))) for ln in lines[1:]]


# frob:tests tools/grammar/indep/tests/test_inputs.py::Registry.test_tables_program_vs_profile
def build_tables(rows, product, profile):
    """The registry Tables of one product file (profile adds the qzp heads)."""
    def mine(r, prod):
        if r.get('product') != prod:
            return False
        if 'qzp' in r.get('introducer', '').split('|') and not profile:
            return False
        return True
    own = [r for r in rows if mine(r, 'kernel') or mine(r, product)]
    sets = {k: set() for k in ('HEAD', 'HEAD2', 'NAMELESS', 'LEAD', 'FOREIGN_HEAD', 'CLAUSE', 'QUAL')}
    near = {}
    for r in own:
        pos, w = r.get('position'), r.get('word', '')
        if pos == 'head':
            sets['HEAD'].add(w)
            if r.get('naming') in ('nameless', 'either'):
                sets['NAMELESS'].add(w)
        elif pos == 'head2':
            sets['HEAD2'].add(' '.join(w.split()))
        elif pos == 'lead':
            sets['LEAD'].add(w)
        elif pos in ('clause', 'callee'):
            sets['CLAUSE'].add(w)
        elif pos == 'qualifier':
            sets['QUAL'].add(w)
        nm = [x.strip() for x in r.get('near_miss', '').split('|') if x.strip()]
        if nm:
            near.setdefault(w, set()).update(nm)
    for r in rows:
        if r.get('product') in PRODUCTS and r['product'] != product and r.get('position') == 'head' \
                and 'qzp' not in r.get('introducer', '').split('|'):
            if r['word'] not in sets['HEAD']:
                sets['FOREIGN_HEAD'].add(r['word'])
    return peg.Tables(sets, near)


def parse_expect(text):
    """The top-level keys and the first [[refuse]] `at` of an expect.toml (schema 1)."""
    try:
        import tomllib
        d = tomllib.loads(text)
        refs = d.get('refuse') or []
        return {'code': d.get('code'), 'stage': d.get('stage'), 'kind': d.get('kind', 'diagnostic'),
                'at': refs[0].get('at') if refs else None}
    except Exception as e:   # malformed toml: fall back to a line scan
        LOG.warning('expect.toml parse failed, scanning lines: %s', e)
        out = {'code': None, 'stage': None, 'kind': 'diagnostic', 'at': None}
        for ln in text.split('\n'):
            m = re.match(r'\s*(code|stage|kind|at)\s*=\s*"?([^"]*)"?', ln)
            if m and out.get(m.group(1)) in (None, 'diagnostic'):
                v = m.group(2).strip()
                out[m.group(1)] = int(v) if m.group(1) == 'stage' and v.isdigit() else v
        return out


def expectation(rel, case_rel, expect, peg_codes):
    """(kind, code, line, col) for one corpus source file.
    kind: accept | refuse (a PEG code at a position) | stage1_other (a stage-1 code the PEG does not
    select: CST check or product step-6 code; the shared parse may refuse or accept)."""
    if expect is None or case_rel is None:
        return ('accept', None, None, None)
    inner = rel[len(case_rel):].lstrip('/')
    if not inner.startswith('refuse/'):
        return ('accept', None, None, None)
    if expect.get('stage') != 1:
        return ('accept', None, None, None)
    at = expect.get('at') or ''
    m = re.match(r'^(.*):(\d+):(\d+)$', at)
    target = m and m.group(1) == inner[len('refuse/'):]
    if not target:
        return ('accept', None, None, None)
    if expect.get('code') in peg_codes:
        return ('refuse', expect['code'], int(m.group(2)), int(m.group(3)))
    return ('stage1_other', expect.get('code'), int(m.group(2)), int(m.group(3)))


# frob:tests tools/grammar/indep/tests/test_inputs.py::Cases.test_line_col
def line_col(text, pos):
    """1-based (line, column) of offset pos."""
    line = text.count('\n', 0, pos) + 1
    col = pos - (text.rfind('\n', 0, pos) + 1) + 1
    return line, col
