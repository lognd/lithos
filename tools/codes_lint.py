#!/usr/bin/env python3
"""Codes lint (R1): every diagnostic code cited in the spec is registered in CODES.md, cites carry
their slug, and CODES.md itself is well formed.

usage: python3 -I tools/codes_lint.py <spec dir> [--baseline N] [--allow-unregistered REL]... [--list KIND] [--json]

A cite is `<letter><5 digits>` (letters C Q G H F R T M P) not glued to a word character. Each
cite is classified:
  slugged   followed by its registered slug: `X12345 slug`, `X12345` `slug`, or the next table cell
  data      inside a fenced block and inside double quotes (a TOML or JSON key value: `code = "X12345"`,
            `allow = ["X12345"]`, `"code":"X12345"`); the schema keeps the slug in a sibling key
  vacant    a vacant number (CODES.md retired table, slug `-`): it has no slug to cite
  bare      every other cite of a registered code (the R1 bare-cite count)
  unregistered  the code is in no CODES.md table
  slug_mismatch `X12345 other_slug` inside one backtick span where other_slug is not the code's slug
CODES.md itself is scanned too. Unregistered cites and slug mismatches in an --allow-unregistered file (default
lithos/registry/RENUMBER.md, the allocation record, which lists next-free numbers and slugs never
allocated) are counted, not failed.

Fails (exit 1) on: unregistered cites outside allowed files, slug mismatches, registry problems
(duplicate code, duplicate slug within a letter among active codes, a code in the wrong section,
a defining-section link that resolves to no file, a defining section (file, or the .md files of a
linked directory) that never mentions the code,
a Contents count that differs from the rows, a meaning cell cut mid-clause (an open code span, quote or
parenthesis, or a prefix of its 4.11 row that stops inside a clause), a malformed or mismatched case path), and, with
--baseline N, a bare count above N. Prints one `SUMMARY {..}` line of failure counts ({} = pass).
"""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _speclib as L  # noqa: E402
import _log  # noqa: E402

LOG = _log.get('tools')
ERR = _log.get_err('tools.err')

CASE_PATH = re.compile(r'^conformance/([a-z]+)/([A-Z]\d{5})_([a-z0-9_]+)/$')
DEFAULT_ALLOW = ('lithos/registry/RENUMBER.md',)
KERNEL_ROWS = 'lithos/04_regolith/4_11_diagnostic_registry.md'
MD_LINK = re.compile(r'\[((?:[^\[\]]|\[[^\]]*\])*)\]\([^)]*\)')


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_meaning_cut_inside_a_quote_paren_or_code_span_fails
def left_open(text):
    """True when a code span, quoted string or parenthesis is never closed."""
    spans = text.split('`')
    prose = ''.join(spans[::2]).replace('\\"', '')
    return len(spans) % 2 == 0 or prose.count('"') % 2 == 1 or prose.count('(') > prose.count(')')


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_meaning_cut_short_of_its_4_11_row_fails
def cut_short(cell, source):
    """True when the cell stops inside a clause of its 4.11 row (links compared as their text)."""
    cell, source = MD_LINK.sub(r'\1', cell), MD_LINK.sub(r'\1', source)
    if len(source) <= len(cell) or not source.startswith(cell):
        return False
    rest = source[len(cell):]
    return not (rest.startswith((';', ':')) or (cell.endswith('.') and rest.startswith(' ')))


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_meaning_cut_short_of_its_4_11_row_fails
def kernel_meanings(spec):
    """code -> meaning cell of its 4.11 row; empty when the file is absent."""
    path = os.path.join(spec, KERNEL_ROWS)
    out = {}
    if os.path.isfile(path):
        for line in L.read_text(path).split('\n'):
            m = L.ACTIVE_ROW.match(line)
            if m:
                out[m.group(1)] = L.split_row(line)[1]
    return out


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def defining_files(spec, cell):
    """Files named by the links of a defining-section cell."""
    out = []
    for target in re.findall(r'\]\(([^)#\s]+)(?:#[^)]*)?\)', cell):
        p = os.path.normpath(os.path.join(spec, target))
        if os.path.isdir(p):
            out.extend(L.walk_files(p, ('.md',)))
        elif os.path.isfile(p):
            out.append(p)
    return out


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def check_registry(reg, spec=None):
    """Registry well-formedness errors of CODES.md."""
    errs = []
    cache = {}
    if spec:
        sources = kernel_meanings(spec)
        for code, row in sorted(reg.active.items()):
            if left_open(row['meaning']) or cut_short(row['meaning'], sources.get(code, '')):
                errs.append(('registry_meaning_cut', 'CODES.md:%d %s ..%s' % (row['line'], code, row['meaning'][-40:])))
        for code, row in sorted(reg.active.items()):
            files = defining_files(spec, row['defining'])
            if not files:
                errs.append(('registry_defining_link', 'CODES.md:%d %s %s' % (row['line'], code, row['defining'][:80])))
                continue
            if not any(code in cache.setdefault(f, L.read_text(f)) for f in files):
                errs.append(('registry_defining_section_silent', 'CODES.md:%d %s not in %s' % (row['line'], code, row['defining'][:80])))
    for n, kind, text in reg.problems:
        errs.append(('registry_' + kind, 'CODES.md:%d %s' % (n, text)))
    seen = {}
    for code, row in sorted(reg.active.items()):
        letter = code[0]
        want = L.SECTION_LETTERS.get(row['section'])
        if want and letter != want:
            errs.append(('registry_wrong_section', 'CODES.md:%d %s in section %s' % (row['line'], code, row['section'])))
        key = (letter, row['slug'])
        if key in seen:
            errs.append(('registry_duplicate_slug', 'CODES.md:%d %s %s also %s' % (row['line'], code, row['slug'], seen[key])))
        seen[key] = code
        if row['tier'] not in ('v0', 'v0.5', 'v1'):
            errs.append(('registry_bad_tier', 'CODES.md:%d %s tier %r' % (row['line'], code, row['tier'])))
        paths = L.case_paths(row['cases'])
        if not paths:
            errs.append(('registry_no_case_path', 'CODES.md:%d %s' % (row['line'], code)))
        for p in paths:
            m = CASE_PATH.match(p)
            if not m or m.group(2) != code or m.group(3) != row['slug'] or m.group(1) not in L.PRODUCT_DIRS:
                errs.append(('registry_case_path', 'CODES.md:%d %s %s' % (row['line'], code, p)))
                continue
            # directory rule 2: R T M P codes live under lithos/ unless a product emits them (rule 1);
            # C Q G H F codes live under a product directory, never lithos/ (rule 5)
            if letter in 'CQGHF' and m.group(1) == 'lithos':
                errs.append(('registry_case_dir', 'CODES.md:%d %s under lithos/' % (row['line'], code)))
        if len(paths) != len(set(paths)):
            errs.append(('registry_case_path_dup', 'CODES.md:%d %s' % (row['line'], code)))
    counts = {}
    for sec, code in reg.order:
        counts[sec] = counts.get(sec, 0) + 1
    for sec, stated in sorted(reg.contents.items()):
        if counts.get(sec, 0) != stated:
            errs.append(('registry_contents_count', '%s: Contents says %d, table has %d' % (sec, stated, counts.get(sec, 0))))
    for sec in L.SECTION_LETTERS:
        if sec in counts and sec not in reg.contents:
            errs.append(('registry_contents_missing', sec))
    return errs


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def classify(line, m, in_fence, reg):
    """Classify one code citation on a line."""
    code = m.group(1)
    if code not in reg.all_codes():
        return 'unregistered', None
    after = line[m.end():]
    slug = reg.slug_of(code)
    # one backtick span `X12345 word`
    span = re.match(r' ([a-z0-9_]+)`', after)
    opened = m.start() > 0 and line[m.start() - 1] == '`'
    if slug is None:
        if code in reg.retired:
            if opened and span and code in reg.retired:
                return 'slugged', None
            return 'vacant', None
    else:
        if re.match(r'`? `?' + re.escape(slug) + r'(?![a-z0-9_])', after):
            return 'slugged', None
        if re.match(r'`? *\| *`?' + re.escape(slug) + r'(?![a-z0-9_])', after):
            return 'slugged', None
        if opened and span and span.group(1) != slug:
            return 'slug_mismatch', span.group(1)
    if in_fence and m.start() > 0 and line[m.start() - 1] == '"' and after.startswith('"'):
        return 'data', None
    return 'bare', None


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def scan(spec, reg, allow):
    """Classify every code citation in the spec markdown."""
    res = {'cites': 0, 'by_kind': {}, 'bare_by_file': {},
           'items': {'bare': [], 'unregistered': [], 'unregistered_allowed': [], 'slug_mismatch_allowed': [], 'slug_mismatch': [], 'vacant': [], 'retired_cite': []}}
    for path in L.walk_files(spec, ('.md',)):
        r = L.rel(path, spec)
        for n, line, in_fence, _tag in L.fence_lines(L.read_text(path)):
            if in_fence is None:
                continue
            for m in L.CODE_RE.finditer(line):
                res['cites'] += 1
                kind, extra = classify(line, m, in_fence, reg)
                where = '%s:%d %s' % (r, n, m.group(1))
                if kind in ('unregistered', 'slug_mismatch') and r in allow:
                    kind += '_allowed'
                res['by_kind'][kind] = res['by_kind'].get(kind, 0) + 1
                if kind == 'bare':
                    res['bare_by_file'][r] = res['bare_by_file'].get(r, 0) + 1
                if kind in res['items']:
                    res['items'][kind].append(where + (' (wrote %s, registered %s)' % (extra, reg.slug_of(m.group(1))) if extra else ''))
                code = m.group(1)
                if code in reg.retired and reg.retired[code]['status'] in ('retired', 'dropped') \
                        and r not in ('CODES.md', 'DECISIONS.md') and not r.startswith('lithos/registry/'):
                    res['items']['retired_cite'].append(where)
    return res


# frob:tests tools/tests/test_codes_lint.py::CodesLint.test_bare_cites_counted_and_baseline
def main(argv):
    """Run the code citation lint; return the exit code."""
    args = list(argv)
    if not args or args[0].startswith('-'):
        LOG.info(__doc__)
        return 2
    spec = args.pop(0)
    baseline, allow, lists, as_json = None, [], [], False
    while args:
        a = args.pop(0)
        if a == '--baseline':
            baseline = int(args.pop(0))
        elif a == '--allow-unregistered':
            allow.append(args.pop(0))
        elif a == '--list':
            lists.append(args.pop(0))
        elif a == '--json':
            as_json = True
        else:
            ERR.info('unknown argument %s' % a)
            return 2
    if not allow:
        allow = list(DEFAULT_ALLOW)
    codes_md = os.path.join(spec, 'CODES.md')
    if not os.path.isfile(codes_md):
        ERR.info('no CODES.md under %s' % spec)
        return 2
    reg = parse_registry = L.parse_codes(codes_md)
    reg_errs = check_registry(parse_registry, spec)
    res = scan(spec, reg, set(allow))
    fails = {}
    for kind, _ in reg_errs:
        fails[kind] = fails.get(kind, 0) + 1
    for kind in ('unregistered', 'slug_mismatch'):
        if res['by_kind'].get(kind):
            fails[kind] = res['by_kind'][kind]
    bare = res['by_kind'].get('bare', 0)
    if baseline is not None and bare > baseline:
        fails['bare_over_baseline'] = bare - baseline
    statuses = {}
    for row in reg.retired.values():
        statuses[row['status']] = statuses.get(row['status'], 0) + 1
    report = {
        'registry_rows': len(reg.active) + len(reg.retired), 'active': len(reg.active),
        'retired_table': len(reg.retired), 'retired_by_status': statuses,
        'cites': res['cites'], 'by_kind': res['by_kind'], 'bare': bare, 'baseline': baseline,
        'retired_cites_in_text': len(res['items']['retired_cite']),
        'bare_by_file': dict(sorted(res['bare_by_file'].items(), key=lambda kv: (-kv[1], kv[0]))),
        'fails': fails,
    }
    if as_json:
        LOG.info(json.dumps(report, indent=1, sort_keys=True))
    else:
        LOG.info('registry rows %d (active %d, retired table %d %s)' % (
            report['registry_rows'], report['active'], report['retired_table'], statuses))
        LOG.info('cites %d: %s' % (res['cites'], ' '.join('%s=%d' % kv for kv in sorted(res['by_kind'].items()))))
        LOG.info('bare cites %d%s' % (bare, '' if baseline is None else ' (baseline %d)' % baseline))
        for f, c in list(report['bare_by_file'].items())[:15]:
            LOG.info('  bare %5d %s' % (c, f))
        LOG.info('cites of retired/dropped codes outside CODES, DECISIONS, registry/: %d' % report['retired_cites_in_text'])
    err = ERR if as_json else LOG
    for kind, text in reg_errs:
        err.info('ERROR %s %s' % (kind, text))
    for kind in ('unregistered', 'slug_mismatch'):
        for it in res['items'][kind]:
            err.info('ERROR %s %s' % (kind, it))
    for kind in lists:
        for it in res['items'].get(kind, []):
            LOG.info('%s %s' % (kind, it))
    LOG.info('SUMMARY %s' % json.dumps(fails, sort_keys=True))
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
