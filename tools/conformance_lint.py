#!/usr/bin/env python3
"""Conformance lint (lithos 11.11, 14.1.7): the case tree against the code registry.

usage: python3 -I tools/conformance_lint.py <spec dir> <conformance dir> [--allow-missing] [--json] [--list]

Registry: <spec dir>/CODES.md (active rows and their case paths). Card stanzas: every `code = "X"` in a
```toml fence of <spec dir>/*/cards/CARDS.md and lithos 11.11.

Fails (exit 1) on:
  missing                   an active code with no case directory (`<code>_<slug>` or `__<qualifier>`) in
                            any emitter directory; for `R26345 erasure_violated` its `__<fault>` and
                            differential cases count (11.11 Coverage)
  role_path_missing         a path a role code's CODES row lists (`;`-joined) with no directory
  differential_required_missing  a v0 differential case of 11.11 (N14-L73) absent or a stub
  stub_named_by_card        a stub case whose code a card stanza names, unless that stanza itself says
                            status = "stub" (the hematite v0.5 cards do; 11.11 does not say)
  unregistered_code         a case dir whose code is not an active registry row
  bad_case_name             not `<code>_<slug>` or `<code>_<slug>__<lower_snake qualifier>`
  dir_not_emitter           directory rules 1 and 2 (L6-D6): a product emitter lives under that product;
                            kernel, runner, cli, producer, registry, conformance under the owner of the
                            code letter (lithos/ for R T M P, the product for C Q G H F); never a C Q G H F
                            code under lithos/
  expect_missing, toml_invalid, card_missing
  stanza checks (schema 1 key table): unknown_key, schema_not_1, missing_key, code_mismatch,
  slug_mismatch, stage_mismatch (not the code's first digit), bad_emitter, bad_kind, bad_status,
  stub_only_key (tier, section, top-level message_contains on a full case),
  refuse_missing / accept_missing (dirs or tables of a full diagnostic case), stub_has_workspace,
  entry_shape (at, message_contains, witness; entry 1 without code/slug, later entries with them),
  entry_slug_mismatch, at_invalid, at_file_missing, at_out_of_range (line or column past the file),
  inject_missing (defect), differential_workspace_missing (a/ b/), run_missing, bad_edit, flags_missing
Warnings: refuse_over_40_lines (a refusing source longer than 40 lines; 11.11 lets a card say why),
  differential_extra (a differential dir not in the v0 list).
--allow-missing turns `missing`, `role_path_missing` and `differential_required_missing` into counts
only, for a corpus still being written. Prints full / stub / missing per code letter and `SUMMARY {..}`.
"""
import json
import os
import re
import sys

try:
    import tomllib
except ImportError:  # Python < 3.11
    tomllib = None

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _speclib as L  # noqa: E402
import _log  # noqa: E402

LOG = _log.get('tools')
ERR = _log.get_err('tools.err')

KEYS = {'schema', 'code', 'slug', 'emitter', 'stage', 'emitter_stage', 'verb', 'args', 'also_allow', 'kind',
        'inject', 'build', 'run', 'refuse', 'accept', 'status', 'edit', 'flags', 'tier', 'section',
        'message_contains', 'exit', 'ledger', 'diagnostic'}
KINDS = {'diagnostic', 'report', 'slice', 'differential', 'defect'}
STEPS = {'syntax', 'names', 'carry_io', 'type_spine', 'relation_check', 'ledger_join', 'registry', 'conformance'}
PRODUCTS = ('quartzite', 'galena', 'cuprite', 'hematite', 'fluorite')
OTHER_EMITTERS = {'producer', 'runner', 'cli', 'registry', 'conformance'}
REQUIRED_DIFF = ('qz_g1_rename', 'qz_g1_noclaims', 'gln_foc_noclaims', 'cup_esc_a_noclaims',
                 'hem_enclosure_noclaims', 'flu_loop_noclaims', 'tour_rename')
EDITS = {'a', 'a_aliases', 'b', 'c', 'e'}
CASE_NAME = re.compile(r'^([A-Z]\d{5})_([a-z0-9_]+?)(?:__([a-z0-9_]+))?$')
# compare/, debt/, numeric/ are vector directories of the 11.11 layout, not cases.
NON_CASE = {'reports', 'hash', 'compare', 'debt', 'numeric', 'slice_bldc', 'differential'}
AT_RE = re.compile(r'^(.+):(\d+):(\d+)$')


# frob:tests tools/tests/test_conformance_lint.py::ConformanceLint.test_differential_and_defect
def card_codes(spec):
    """Codes declared by toml blocks in the case cards, except blocks that declare themselves stubs."""
    codes = set()
    files = [f for f in L.walk_files(spec, ('.md',)) if os.path.basename(f) == 'CARDS.md']
    files.append(os.path.join(spec, 'lithos', '11_testing', '11_11_conformance_suite.md'))
    for f in files:
        if not os.path.isfile(f):
            continue
        block, stubbed = set(), False
        for _n, line, in_fence, tag in list(L.fence_lines(L.read_text(f))) + [(0, '', False, '')]:
            if in_fence and tag == 'toml':
                m = re.match(r'\s*code\s*=\s*"([A-Z]\d{5})"', line)
                if m:
                    block.add(m.group(1))
                stubbed = stubbed or bool(re.match(r'\s*status\s*=\s*"stub"', line))
            else:
                if not stubbed:
                    codes |= block
                block, stubbed = set(), False
    return codes


# frob:tests tools/tests/test_conformance_lint.py::ConformanceLint.test_differential_and_defect
def emitter_ok(e):
    """True when an emitter is a product, a known other or kernel(<step>)."""
    if e in PRODUCTS or e in OTHER_EMITTERS:
        return True
    m = re.match(r'^kernel\(([a-z_]+)\)$', e or '')
    return bool(m and m.group(1) in STEPS)


# frob:tests tools/tests/test_conformance_lint.py::ConformanceLint.test_differential_and_defect
def expected_dirs(code, emitter):
    """Conformance directories a case of this code may live in."""
    if emitter in PRODUCTS:
        return {emitter}
    return {L.LETTER_OWNER[code[0]]}


# frob:tests tools/tests/test_conformance_lint.py::ConformanceLint.test_differential_and_defect
def load_toml(path, err):
    """Parse a TOML file, reporting failure through err."""
    if tomllib is None:
        err('toml_invalid', '%s: tomllib unavailable (Python >= 3.11 needed)' % path)
        return None
    try:
        with open(path, 'rb') as f:
            return tomllib.load(f)
    except Exception as e:  # noqa: BLE001 - any parse failure is the finding
        LOG.debug('toml parse failed: %s: %r', path, e)
        err('toml_invalid', '%s: %s' % (path, str(e).split('\n')[0]))
        return None


# frob:tests tools/tests/test_conformance_lint.py::ConformanceLint.test_differential_and_defect
def count_lines(path):
    """Lines of a file, split on newline."""
    with open(path, 'rb') as f:
        return f.read().decode('utf-8', errors='replace').split('\n')


# frob:tests tools/tests/test_conformance_lint.py::ConformanceLint.test_differential_and_defect
def check_at(case, ws, at, err, where):
    """Check that an at position names a real line and column."""
    m = AT_RE.match(at) if isinstance(at, str) else None
    if not m:
        err('at_invalid', '%s at %r' % (where, at))
        return
    p = os.path.join(case, ws, *m.group(1).split('/'))
    if not os.path.isfile(p):
        err('at_file_missing', '%s at %s' % (where, at))
        return
    lines = count_lines(p)
    if lines and lines[-1] == '':
        lines = lines[:-1]
    ln, col = int(m.group(2)), int(m.group(3))
    if ln < 1 or ln > len(lines) or col < 1 or col > len(lines[ln - 1]) + 1:
        err('at_out_of_range', '%s at %s (file has %d lines)' % (where, at, len(lines)))


# frob:tests tools/tests/test_conformance_lint.py::ConformanceLint.test_differential_and_defect
def check_case(case, rel, reg, st, err, warn, dir_name=None, differential=False):
    """Check one conformance case directory against expect.toml schema 1."""
    exp = os.path.join(case, 'expect.toml')
    if not os.path.isfile(os.path.join(case, 'card.md')):
        err('card_missing', rel)
    if not os.path.isfile(exp):
        err('expect_missing', rel)
        return None
    t = load_toml(exp, err)
    if t is None:
        return None
    for k in t:
        if k not in KEYS:
            err('unknown_key', '%s %s' % (rel, k))
    if t.get('schema') != 1:
        err('schema_not_1', '%s schema=%r' % (rel, t.get('schema')))
    kind = t.get('kind', 'diagnostic')
    status = t.get('status', 'full')
    if kind not in KINDS:
        err('bad_kind', '%s %r' % (rel, kind))
    if status not in ('full', 'stub'):
        err('bad_status', '%s %r' % (rel, status))
    for k in ('code', 'slug', 'emitter', 'stage'):
        if k not in t:
            err('missing_key', '%s %s' % (rel, k))
    code, slug, emitter = t.get('code'), t.get('slug'), t.get('emitter')
    if emitter is not None and not emitter_ok(emitter):
        err('bad_emitter', '%s %r' % (rel, emitter))
    if isinstance(code, str) and re.match(r'^[A-Z]\d{5}$', code):
        if t.get('stage') != int(code[1]):
            err('stage_mismatch', '%s stage=%r code %s' % (rel, t.get('stage'), code))
        if code in reg.active and slug != reg.active[code]['slug']:
            err('slug_mismatch', '%s slug=%r registered %s' % (rel, slug, reg.active[code]['slug']))
    if dir_name is not None:
        m = CASE_NAME.match(os.path.basename(case))
        if m and code is not None and m.group(1) != code:
            err('code_mismatch', '%s code=%r' % (rel, code))
        if m and code == m.group(1) and slug is not None and m.group(2) != slug:
            err('slug_mismatch', '%s dir slug %s, stanza slug %r' % (rel, m.group(2), slug))
        if isinstance(code, str) and code[:1] in L.LETTER_OWNER and isinstance(emitter, str):
            want = expected_dirs(code, emitter)
            if dir_name not in want or (code[0] in 'CQGHF' and dir_name == 'lithos'):
                err('dir_not_emitter', '%s emitter %s wants %s/' % (rel, emitter, '/'.join(sorted(want))))
    has_ws = [d for d in ('refuse', 'accept', 'a', 'b') if os.path.isdir(os.path.join(case, d))]
    if status == 'stub':
        # a stub differential case may hold its a/ b/ workspaces and golden.txt (11.11: it stays a
        # stub until `lithos check` passes on a/); refuse/ and accept/ are never allowed in a stub
        if kind == 'differential':
            has_ws = [d for d in has_ws if d not in ('a', 'b')]
        if has_ws:
            err('stub_has_workspace', '%s has %s' % (rel, ', '.join(has_ws)))
        return t
    for k in ('tier', 'section'):
        if k in t:
            err('stub_only_key', '%s %s' % (rel, k))
    if 'message_contains' in t:
        err('stub_only_key', '%s message_contains' % rel)
    if kind == 'differential' or differential:
        gone = [d + '/' for d in ('a', 'b') if not os.path.isdir(os.path.join(case, d))]
        if gone:
            err('differential_workspace_missing', '%s %s' % (rel, ' '.join(gone)))
        if not isinstance(t.get('run'), dict):
            err('run_missing', rel)
        if t.get('edit') not in EDITS:
            err('bad_edit', '%s %r' % (rel, t.get('edit')))
        if t.get('edit') == 'e' and not t.get('flags'):
            err('flags_missing', rel)
        return t
    if kind == 'slice' and not isinstance(t.get('run'), dict):
        err('run_missing', rel)
    if kind in ('diagnostic', 'defect'):
        if kind == 'defect' and not t.get('inject'):
            err('inject_missing', rel)
        if not os.path.isdir(os.path.join(case, 'refuse')):
            err('refuse_missing', '%s refuse/' % rel)
        if kind == 'diagnostic' and not os.path.isdir(os.path.join(case, 'accept')):
            err('accept_missing', '%s accept/' % rel)
        entries = t.get('refuse')
        if not isinstance(entries, list) or not entries:
            err('refuse_missing', '%s [[refuse]]' % rel)
            entries = []
        for i, e in enumerate(entries, 1):
            where = '%s refuse[%d]' % (rel, i)
            if not isinstance(e, dict):
                err('entry_shape', where)
                continue
            if not isinstance(e.get('message_contains'), list) or not all(isinstance(x, str) for x in e['message_contains']):
                err('entry_shape', '%s message_contains' % where)
            if not isinstance(e.get('witness'), dict):
                err('entry_shape', '%s witness' % where)
            if i == 1 and ('code' in e or 'slug' in e):
                err('entry_shape', '%s entry 1 repeats code or slug' % where)
            if i > 1:
                if 'code' not in e or 'slug' not in e:
                    err('entry_shape', '%s needs code and slug' % where)
                elif e['code'] not in reg.active or reg.active[e['code']]['slug'] != e['slug']:
                    err('entry_slug_mismatch', '%s %s %s' % (where, e.get('code'), e.get('slug')))
            if 'at' not in e:
                err('entry_shape', '%s at' % where)
            elif os.path.isdir(os.path.join(case, 'refuse')):
                check_at(case, 'refuse', e['at'], err, where)
        if kind == 'diagnostic' and not isinstance(t.get('accept'), dict):
            err('accept_missing', '%s [accept]' % rel)
        elif kind == 'diagnostic' and not isinstance(t['accept'].get('allow'), list):
            err('entry_shape', '%s accept.allow' % rel)
        src = os.path.join(case, 'refuse', 'src')
        if os.path.isdir(src):
            for f in L.walk_files(src, ('',)):
                lines = count_lines(f)
                n = len(lines) - (1 if lines and lines[-1] == '' else 0)
                if n > 40:
                    warn('refuse_over_40_lines', '%s %s (%d lines)' % (rel, L.rel(f, case), n))
    return t


# frob:tests tools/tests/test_conformance_lint.py::ConformanceLint.test_differential_and_defect
def main(argv):
    """Run the conformance corpus lint; return the exit code."""
    args = [a for a in argv if not a.startswith('--')]
    if len(args) != 2:
        LOG.info(__doc__)
        return 2
    spec, conf = args
    allow_missing, as_json, show = '--allow-missing' in argv, '--json' in argv, '--list' in argv
    reg = L.parse_codes(os.path.join(spec, 'CODES.md'))
    cards = card_codes(spec)
    fails, warns, msgs = {}, {}, []

    def err(kind, msg):
        fails[kind] = fails.get(kind, 0) + 1
        msgs.append('ERROR %s %s' % (kind, msg))

    def warn(kind, msg):
        warns[kind] = warns.get(kind, 0) + 1
        msgs.append('WARN %s %s' % (kind, msg))

    found = {}   # code -> list of (dir, status, rel)
    ncases = 0
    for d in L.PRODUCT_DIRS:
        base = os.path.join(conf, d)
        if not os.path.isdir(base):
            continue
        for name in sorted(os.listdir(base)):
            case = os.path.join(base, name)
            if not os.path.isdir(case) or name.startswith('_') or name.startswith('.') or name in NON_CASE:
                continue
            rel = '%s/%s' % (d, name)
            m = CASE_NAME.match(name)
            if not m or (name.count('__') > 1):
                err('bad_case_name', rel)
                continue
            code = m.group(1)
            if code not in reg.active:
                err('unregistered_code', '%s (%s)' % (rel, 'retired' if code in reg.retired else 'not in CODES.md'))
                continue
            ncases += 1
            t = check_case(case, rel, reg, None, err, warn, dir_name=d)
            status = (t or {}).get('status', 'full')
            found.setdefault(code, []).append((d, status, rel, m.group(3)))
    # differential cases
    diff_dir = os.path.join(conf, 'lithos', 'differential')
    diffs = {}
    if os.path.isdir(diff_dir):
        for name in sorted(os.listdir(diff_dir)):
            case = os.path.join(diff_dir, name)
            if os.path.isdir(case):
                ncases += 1
                t = check_case(case, 'lithos/differential/' + name, reg, None, err, warn, differential=True)
                diffs[name] = (t or {}).get('status', 'full') if t else None
                if name not in REQUIRED_DIFF:
                    warns['differential_extra'] = warns.get('differential_extra', 0) + 1
    req_missing = [n for n in REQUIRED_DIFF if diffs.get(n) != 'full']
    # coverage
    counts = {}
    missing = []
    for code, row in sorted(reg.active.items()):
        c = counts.setdefault(code[0], {'full': 0, 'stub': 0, 'missing': 0})
        cases = found.get(code, [])
        if code == 'R26345' and diffs:
            cases = cases + [('lithos', 'full', 'differential', None)]
        if not cases:
            c['missing'] += 1
            missing.append(code)
            continue
        c['full' if any(s == 'full' for _, s, _, _ in cases) else 'stub'] += 1
        if code in cards and all(s == 'stub' for _, s, _, _ in cases):
            err('stub_named_by_card', '%s %s' % (code, row['slug']))
        paths = L.case_paths(row['cases'])
        if len(paths) > 1:
            for p in paths:
                rest = p[len('conformance/'):].rstrip('/')
                if not os.path.isdir(os.path.join(conf, *rest.split('/'))):
                    if allow_missing:
                        warns['role_path_missing'] = warns.get('role_path_missing', 0) + 1
                    else:
                        err('role_path_missing', p)
    if missing and not allow_missing:
        fails['missing'] = len(missing)
    if req_missing and not allow_missing:
        fails['differential_required_missing'] = len(req_missing)
        msgs.append('ERROR differential_required_missing %s' % ' '.join(req_missing))
    totals = {k: sum(c[k] for c in counts.values()) for k in ('full', 'stub', 'missing')}
    report = {'cases': ncases, 'counts': counts, 'totals': totals, 'differential_required_missing': len(req_missing),
              'warnings': warns, 'fails': fails}
    if as_json:
        LOG.info(json.dumps(report, indent=1, sort_keys=True))
        for m in msgs:
            ERR.info(m)
    else:
        LOG.info('case dirs %d; codes full %d stub %d missing %d; v0 differential cases missing or stub %d' % (
            ncases, totals['full'], totals['stub'], totals['missing'], len(req_missing)))
        for letter in L.LETTERS:
            if letter in counts:
                c = counts[letter]
                LOG.info('  %s full %4d stub %4d missing %4d' % (letter, c['full'], c['stub'], c['missing']))
        for m in msgs:
            LOG.info(m)
        if show:
            for code in missing:
                LOG.info('missing %s %s' % (code, reg.active[code]['slug']))
        LOG.info('WARNINGS %s' % json.dumps(warns, sort_keys=True))
    LOG.info('SUMMARY %s' % json.dumps(fails, sort_keys=True))
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
