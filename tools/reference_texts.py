#!/usr/bin/env python3
"""The texts of codes that wait for a crate: <spec dir>/<product>/1.0/TEXTS.tsv (code, slug, text, page).

usage: python3 -I tools/reference_texts.py <spec dir> [<code> | <code>=<page> ..]

The row of a code in CODES.md is the form of the message that a crate prints: `<name>` is a place that the crate fills with
`.arg("name", ..)`. So a page of 1.0 cannot change the text of a code that a crate prints already; it puts the new one into
TEXTS.tsv. With codes this program moves their texts into CODES.md and into the table of codes of quartzite (s32) or
cuprite (7.18), and takes them out of TEXTS.tsv. Do it in the change in which the crate learns the new places. Without a
code it prints what waits.
Two pages can have two texts for one code, for two cases of it. `Q45302=05` takes the text of page 05, and the other one waits
on: then the crate prints the text of the row in both cases until the pages agree on one.
Where the old row says that a code is a fixed `report`, or names its emitter, these words stay in front of the text.
Fails (exit 1) on a code that has no row in TEXTS.tsv or in CODES.md, or several texts and no page behind it, and changes
nothing then.
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _speclib as L  # noqa: E402
import _log  # noqa: E402

LOG = _log.get('tools')

S32 = 'quartzite/06_diagnostics/s32_error_codes'


# frob:tests tools/tests/test_reference.py::Texts.test_what_waits
def waiting(spec):
    """{code: [(table, slug, text, page), ..]} of every TEXTS.tsv."""
    out = {}
    for product in L.PRODUCT_DIRS:
        path = os.path.join(spec, product, '1.0', 'TEXTS.tsv')
        for line in L.read_text(path).split('\n')[1:] if os.path.isfile(path) else []:
            if line:
                code, slug, text, page = line.split('\t')
                out.setdefault(code, []).append((path, slug, text, page))
    return out


# frob:tests tools/tests/test_reference.py::Texts.test_a_text_moves
def meaning(old, text):
    """The cell of CODES.md: the words that the registry reads there beside the text, then the text."""
    words = '; '.join(dict.fromkeys(re.findall(r'fixed `report`|emitter `[^`]*`', old)))
    if not words:
        return text
    spans = [x if i % 2 else re.sub(r'(?<!\\)"', r'\\"', x) for i, x in enumerate(text.split('`'))]
    return '%s; template: "%s"' % (words, '`'.join(spans))


# frob:tests tools/tests/test_reference.py::Texts.test_a_text_moves
def tables(spec, code):
    """[(file, number of the cell with the text)] for a code: CODES.md and the table of its product."""
    out = [(os.path.join(spec, 'CODES.md'), 1)]
    if code[0] == 'Q':
        out += [(p, 1) for p in L.walk_files(os.path.join(spec, *S32.split('/')), ('.md',)) if '\n| `%s ' % code in L.read_text(p)]
    elif code[0] == 'C':
        out.append((os.path.join(spec, 'cuprite', '7_18_diagnostics.md'), 2))
    return out


# frob:tests tools/tests/test_reference.py::Texts.test_a_text_moves
def move(spec, code, text):
    """{file: its new text}, or None when CODES.md has no row of the code."""
    out = {}
    for path, cell in tables(spec, code):
        lines = L.read_text(path).split('\n')
        at = [i for i, line in enumerate(lines) if re.match(r'\| `%s(?: \w+)?` \|' % code, line)]
        if not at:
            if not out:
                return None
            continue
        cells = [c.strip() for c in re.split(r'(?<!\\)\|', lines[at[0]].strip()[1:-1])]
        new = re.sub(r'(?<!\\)\|', r'\\|', text)
        cells[cell] = meaning(cells[cell], new) if path.endswith('CODES.md') else new
        lines[at[0]] = '| %s |' % ' | '.join(cells)
        out[path] = '\n'.join(lines)
    return out


# frob:tests tools/tests/test_reference.py::Texts.test_two_texts_of_a_code
def pick(rows, word):
    """The row of TEXTS.tsv that `Q45302` or `Q45302=05` means, or what is wrong with the word."""
    code, _, page = word.partition('=')
    mine = [r for r in rows.get(code, ()) if not page or re.match(r'%s(?![0-9a-z])' % re.escape(page), r[3])]
    if len(mine) == 1:
        return mine[0]
    if mine:
        return 'has %d texts, say which: %s' % (len(mine), ' or '.join('%s=%s' % (code, r[3].split('_')[0]) for r in mine))
    return 'has no row in TEXTS.tsv'


# frob:tests tools/tests/test_reference.py::Texts.test_what_waits
def main(argv):
    """Print what waits, or move the texts of some codes; return the exit code."""
    if not argv or argv[0].startswith('-'):
        LOG.info(__doc__)
        return 2
    spec, asked = argv[0], list(dict.fromkeys(argv[1:]))
    rows, wrong = waiting(spec), 0
    for code, (_table, slug, text, page) in [(c, r) for c in sorted(rows) for r in rows[c]] if not asked else ():
        LOG.info('%s %s (%s): %s' % (code, slug, page, text))
    for word in asked:
        row = pick(rows, word)
        if not isinstance(row, str) and move(spec, word[:6], row[2]) is None:
            row = 'has no row in CODES.md'
        if isinstance(row, str):
            wrong += 1
            LOG.info('ERROR %s %s' % (word[:6], row))
    for word in asked if not wrong else ():
        table, slug, text, page = pick(rows, word)
        files = move(spec, word[:6], text)
        files[table] = '\n'.join(x for x in L.read_text(table).split('\n') if x != '\t'.join((word[:6], slug, text, page)))
        for path, new in files.items():
            with open(path, 'w', encoding='utf-8', newline='\n') as f:
                f.write(new)
    LOG.info('texts that wait: %d' % sum(map(len, waiting(spec).values())))
    return 1 if wrong else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
