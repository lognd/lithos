"""Shared helpers for the spec gate scripts (stdlib only; scripts run as `python3 -I`).

Loaded by each gate through an explicit sys.path entry for this directory (`-I` drops the
script directory from sys.path, so no module is picked up from the working directory).
"""
import os
import re

CODE_RE = re.compile(r'(?<![A-Za-z0-9_])([CQGHFRTMP]\d{5})(?![A-Za-z0-9_])')
FENCE_RE = re.compile(r'^\s*(`{3,}|~{3,})(.*)$')
LETTERS = 'QGCHFRTMP'
PRODUCT_DIRS = ('quartzite', 'galena', 'cuprite', 'hematite', 'fluorite', 'lithos')
LETTER_OWNER = {'Q': 'quartzite', 'G': 'galena', 'C': 'cuprite', 'H': 'hematite', 'F': 'fluorite',
                'R': 'lithos', 'T': 'lithos', 'M': 'lithos', 'P': 'lithos'}
# CODES.md section -> code letters it may hold
SECTION_LETTERS = {'quartzite': 'Q', 'galena': 'G', 'cuprite': 'C', 'hematite': 'H', 'fluorite': 'F',
                   'regolith': 'R', 'tools': 'M', 'testing': 'T', 'producers': 'P'}
TEXT_EXT = ('.md', '.tsv', '.py', '.toml', '.txt', '.json', '.ebnf')


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def read_text(path):
    """Read a file as UTF-8, replacing undecodable bytes."""
    with open(path, 'rb') as f:
        return f.read().decode('utf-8', errors='replace')


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def rel(path, root):
    """Path relative to root with forward slashes."""
    return os.path.relpath(path, root).replace('\\', '/')


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def walk_files(root, exts=('.md',)):
    """Sorted list of files under root with one of exts (dirs starting with '.' skipped)."""
    out = []
    for d, ds, fs in os.walk(root):
        ds[:] = sorted(x for x in ds if not x.startswith('.') and x != '__pycache__')
        for f in sorted(fs):
            if f.endswith(exts):
                out.append(os.path.join(d, f))
    return out


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def fence_lines(text):
    """Yield (lineno, line, in_fence, fence_tag) for each line; fence marker lines report in_fence=None."""
    fence = None  # (char, len, tag)
    for n, line in enumerate(text.split('\n'), 1):
        m = FENCE_RE.match(line)
        if m:
            mark = m.group(1)
            if fence is None:
                fence = (mark[0], len(mark), m.group(2).strip())
                yield n, line, None, fence[2]
                continue
            if mark[0] == fence[0] and len(mark) >= fence[1] and not m.group(2).strip():
                tag = fence[2]
                fence = None
                yield n, line, None, tag
                continue
        yield n, line, fence is not None, fence[2] if fence else None


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def split_row(line):
    """Split a markdown table row on unescaped pipes, outside inline code is not special-cased
    (CODES.md escapes pipes inside cells as \\|)."""
    s = line.strip()
    if s.startswith('|'):
        s = s[1:]
    if s.endswith('|') and not s.endswith('\\|'):
        s = s[:-1]
    cells, cur, i = [], [], 0
    while i < len(s):
        c = s[i]
        if c == '\\' and i + 1 < len(s) and s[i + 1] == '|':
            cur.append('\\|')
            i += 2
            continue
        if c == '|':
            cells.append(''.join(cur).strip())
            cur = []
        else:
            cur.append(c)
        i += 1
    cells.append(''.join(cur).strip())
    return cells


ACTIVE_ROW = re.compile(r'^\| `([A-Z]\d{5}) ([a-z0-9_]+)` \|')
RETIRED_ROW = re.compile(r'^\| `([A-Z]\d{5})` \| `([^`]*)` \|')


class Registry:
    """The code registry as CODES.md states it."""

    # frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
    def __init__(self):
        self.active = {}      # code -> dict(slug, section, meaning, tier, defining, cases, line)
        self.retired = {}     # code -> dict(slug, status, note, line)
        self.contents = {}    # section -> stated count
        self.order = []       # (section, code) in file order
        self.problems = []    # (line, kind, text) parse-level problems
        self.sections = []

    # frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
    def all_codes(self):
        """Every registered code, active and retired."""
        s = set(self.active)
        s.update(self.retired)
        return s

    # frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
    def slug_of(self, code):
        """Slug of a code, or None when unknown, vacant or slugless."""
        if code in self.active:
            return self.active[code]['slug']
        if code in self.retired:
            sl = self.retired[code]['slug']
            return None if sl in ('-', '') else sl
        return None


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def parse_codes(path):
    """Parse CODES.md into a Registry, collecting row problems."""
    reg = Registry()
    sec = None
    text = read_text(path)
    for n, line in enumerate(text.split('\n'), 1):
        if line.startswith('## '):
            sec = line[3:].strip()
            reg.sections.append(sec)
            continue
        m = re.match(r'^- \[([^\]]+)\]\(#[^)]*\) \((\d+) codes\)', line)
        if m and sec == 'Contents':
            reg.contents[m.group(1)] = int(m.group(2))
            continue
        if not line.startswith('| `'):
            continue
        m = ACTIVE_ROW.match(line)
        if m and sec in SECTION_LETTERS:
            cells = split_row(line)
            code, slug = m.group(1), m.group(2)
            row = {'slug': slug, 'section': sec, 'line': n, 'meaning': cells[1] if len(cells) > 1 else '',
                   'tier': cells[2] if len(cells) > 2 else '', 'defining': cells[3] if len(cells) > 3 else '',
                   'cases': cells[4] if len(cells) > 4 else '', 'ncells': len(cells)}
            if code in reg.active or code in reg.retired:
                reg.problems.append((n, 'duplicate_code', code))
            else:
                reg.active[code] = row
            reg.order.append((sec, code))
            continue
        m = RETIRED_ROW.match(line)
        if m and sec and sec.startswith('Retired'):
            cells = split_row(line)
            code = m.group(1)
            row = {'slug': m.group(2), 'status': cells[2] if len(cells) > 2 else '',
                   'note': cells[3] if len(cells) > 3 else '', 'line': n}
            if code in reg.active or code in reg.retired:
                reg.problems.append((n, 'duplicate_code', code))
            else:
                reg.retired[code] = row
            continue
        reg.problems.append((n, 'unparsed_row', line[:80]))
    return reg


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def case_paths(cell):
    """Case paths of a CODES.md conformance cell (`a`; `b` joined by ';')."""
    out = []
    for span in re.findall(r'`(conformance/[^`]*)`', cell):
        out.extend(x.strip() for x in span.split(';') if x.strip())
    return out
