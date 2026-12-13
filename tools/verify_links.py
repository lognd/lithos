#!/usr/bin/env python3
"""Verification-link resolver for the grimble use-case model and V-model.

usage: python3 -I tools/verify_links.py [<root>] [--list] [--verbs] [--files F ..]

Why: grimble 0.533.4 does not check that a `verified_by ... for step.variant` selector resolves,
never checks ambient selectors, counts any existing file as evidence, and `grimble trace` prints
`[verified]` for a scenario whose every selector is missing (COMMS/frob_friction.md). This script
is the check the model is held to (ticket ~0ZHN9E8). Default files: design/requirements.grmb and
design/usecases/*.grmb under <root> (default: the repository holding this script).

Each `verified_by "SEL"` selector is classified:
  test       `path.rs::name` and the file holds `fn name` under a `#[test]` attribute
  case       a full conformance case: `conformance/**/expect.toml` (or its directory), not a stub
  stub       a conformance case with `status = "stub"`: a placeholder that is never run, so it
             needs the planned marker like a missing selector
  file       an existing file that is neither (not evidence; an error)
  missing    the file, or the test fn in it, does not exist
A selector that is not `test` or `case` must carry the marker `// planned: <reason>` on the line
before it (the form `grimble fmt` keeps) or at the end of its line; a resolving selector must not
carry one (stale marker). `verified_by manual` is an error (no manual passes in this model).

Further checks:
  arm_unverified   a scenario arm `step => { variant => .. }` with no `verified_by .. for step.variant`
  ref_missing      a `ref "path#anchor"` / `ref "path::symbol"` / `ref "path"` that does not resolve
  marker_orphan    a `// planned` line not followed by a verified_by
`--verbs` prints the coverage of the core [0.1] verbs (lithos 10.1 Verb index by tier and
Per-compiler surface): a verb is covered when some `step` doc comment of design/usecases holds a
backticked span equal to the verb or starting with the verb and a space.
Prints `selectors N test N case N planned N ...` and `SUMMARY {..}`; exits 1 on any error.
Note: `case` means the case directory exists; it does not mean the case passes (no product binary
runs it yet). Nothing here runs a test.
"""
import glob
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import link_check  # noqa: E402
import _log  # noqa: E402

LOG = _log.get('tools')

VB_RE = re.compile(r'^\s*verified_by\s+(?:"([^"]*)"(?:\s+for\s+([\w.]+))?|(manual)\b)')
PLANNED_RE = re.compile(r'(?:^\s*|;\s*)//\s*planned:\s*(\S.*)$')
REF_RE = re.compile(r'^\s*ref\s+"([^"]*)"\s*;')
SCEN_RE = re.compile(r'^\s*scenario\s+(\w+)\b')
PUSH_RE = re.compile(r'([A-Za-z_]\w*\.[A-Za-z_]\w*)\s*=>\s*\{')
ARM_RE = re.compile(r'^\s*([A-Za-z_]\w*)\s*=>')
STEP_RE = re.compile(r'^\s*step\s+([\w.]+)')
TICK_RE = re.compile(r'`([^`]+)`')

# The core [0.1] verbs: lithos 10.1 Verb index by tier (the core rows and the two evidence
# verbs pulled into core), and the 10.1 Per-compiler surface of the two 0.1 products.
CORE_VERBS = [
    'lithos init', 'lithos init --member', 'lithos check', 'lithos check --readonly',
    'lithos check --release', 'lithos check --ladder', 'lithos derive', 'lithos derive --stale',
    'lithos derive --relock', 'lithos lock', 'lithos unlock', 'lithos update', 'lithos sync',
    'lithos fmt', 'lithos fmt --check', 'lithos show', 'lithos show --expiring', 'lithos explain',
    'lithos why', 'lithos view', 'lithos diff', 'lithos key new', 'lithos seal', 'lithos adopt',
    'lithos rebind', 'lithos test --level sim', 'lithos test --accept', 'lithos identify',
    'cup check', 'cup check --compare kicad:', 'cup check --compare kicad_pcb:', 'cup export kicad',
    'qz check', 'qz build', 'qz build --release', 'qz flash', 'qz pin', 'qz test --bringup',
    'qz show', 'qz explain', 'qz profile', 'qz accept',
]

CODE_SYM = r'\b(?:fn|struct|enum|trait|mod|type|const|static|macro_rules!)\s+%s\b'


# frob:tests tools/tests/test_verify_links.py::VerifyLinks.test_classify
def classify(root, sel):
    """Return (kind, detail) for one selector."""
    path, _, item = sel.partition('::')
    full = os.path.join(root, *path.split('/'))
    if path.startswith('conformance/'):
        cand = full if os.path.basename(full) == 'expect.toml' else os.path.join(full, 'expect.toml')
        if os.path.isfile(cand) and not item:
            with open(cand, encoding='utf-8', errors='replace') as f:
                if re.search(r'^status\s*=\s*"stub"', f.read(), re.M):
                    return 'stub', 'conformance stub: no inputs, never run (lithos 11.11)'
            return 'case', ''
    if not os.path.exists(full):
        return 'missing', 'no file %s' % path
    if not item:
        return 'file', 'exists but is not a test fn or a conformance case'
    if not path.endswith('.rs') or not os.path.isfile(full):
        return 'missing', 'item selector on a non-Rust file'
    with open(full, encoding='utf-8', errors='replace') as f:
        lines = f.read().split('\n')
    for i, line in enumerate(lines):
        if re.search(r'\bfn\s+%s\s*[(<]' % re.escape(item), line):
            j = i - 1
            while j >= 0 and (lines[j].strip().startswith('#[') or lines[j].strip().startswith('///')
                              or lines[j].strip().startswith('//')):
                if lines[j].strip().startswith('#[test]'):
                    return 'test', ''
                j -= 1
            return 'file', 'fn %s is not a #[test]' % item
    return 'missing', 'no fn %s in %s' % (item, path)


# frob:tests tools/tests/test_verify_links.py::VerifyLinks.test_ref
def check_ref(root, ref):
    """Return '' when a ref resolves, else the reason."""
    if '#' in ref:
        path, anchor = ref.split('#', 1)
    else:
        path, anchor = ref, ''
    path, _, sym = path.partition('::')
    full = os.path.join(root, *path.split('/'))
    if not os.path.isfile(full):
        return 'no file %s' % path
    if anchor and anchor not in link_check.anchors_of(full):
        return 'no anchor #%s in %s' % (anchor, path)
    if sym:
        with open(full, encoding='utf-8', errors='replace') as f:
            if not re.search(CODE_SYM % re.escape(sym), f.read()):
                return 'no symbol %s in %s' % (sym, path)
    return ''


# frob:tests tools/tests/test_verify_links.py::VerifyLinks.test_arms
def strip_comment(line):
    """The line without a `//` comment that starts outside a string."""
    q = False
    for i, c in enumerate(line):
        if c == '"':
            q = not q
        elif not q and line.startswith('//', i):
            return line[:i]
    return line


# frob:tests tools/tests/test_verify_links.py::VerifyLinks.test_arms
def scan_file(root, path):
    """Return (selectors, errors, step_docs) of one .grmb file."""
    rel = os.path.relpath(path, root).replace(os.sep, '/')
    with open(path, encoding='utf-8') as f:
        lines = f.read().split('\n')
    sels, errs, step_docs = [], [], {}
    scen, stack, depth, arms, fors, doc = None, [], 0, [], set(), []
    pending = None  # (lineno, reason) of a `// planned` line awaiting its clause

    def close_scenario():
        for (ln, step, var) in arms:
            if '%s.%s' % (step, var) not in fors:
                errs.append((rel, ln, 'arm_unverified', '%s: %s.%s has no verified_by .. for' % (scen, step, var)))

    for n, line in enumerate(lines, 1):
        s = line.strip()
        if s.startswith('///'):
            doc.append(s[3:].strip())
            continue
        m = STEP_RE.match(line)
        if m:
            step_docs[m.group(1)] = ' '.join(doc)
        if s and not s.startswith('//'):
            doc = []
        pm = PLANNED_RE.search(line)
        code = strip_comment(line)
        vb = VB_RE.match(line)
        if pm and not vb:
            if pending:
                errs.append((rel, pending[0], 'marker_orphan', 'planned marker not followed by verified_by'))
            pending = (n, pm.group(1))
            continue
        if vb:
            reason = pm.group(1) if pm else (pending[1] if pending else None)
            pending = None
            if vb.group(3):
                errs.append((rel, n, 'manual', 'verified_by manual is not evidence in this model'))
                continue
            sel, pair = vb.group(1), vb.group(2)
            kind, why = classify(root, sel)
            sels.append({'file': rel, 'line': n, 'sel': sel, 'for': pair, 'kind': kind,
                         'planned': reason, 'why': why})
            if kind in ('test', 'case'):
                if reason is not None:
                    errs.append((rel, n, 'stale_marker', '%s resolves (%s) but is marked planned' % (sel, kind)))
            elif kind == 'file':
                errs.append((rel, n, 'not_evidence', '%s: %s' % (sel, why)))
            elif reason is None:
                errs.append((rel, n, 'unresolved_unmarked', '%s: %s' % (sel, why)))
            if scen and pair:
                fors.add(pair)
            continue
        if pending and s:
            errs.append((rel, pending[0], 'marker_orphan', 'planned marker not followed by verified_by'))
            pending = None
        rm = REF_RE.match(line)
        if rm:
            why = check_ref(root, rm.group(1))
            if why:
                errs.append((rel, n, 'ref_missing', why))
        sm = SCEN_RE.match(line)
        if sm and depth == 0:
            scen, stack, arms, fors = sm.group(1), [], [], set()
        if scen:
            am = ARM_RE.match(code)
            if am and stack and '.' not in am.group(1):
                arms.append((n, stack[-1][0], am.group(1)))
            for pm2 in PUSH_RE.finditer(code):
                stack.append((pm2.group(1), depth + code[:pm2.end()].count('{') - code[:pm2.end()].count('}')))
        depth += code.count('{') - code.count('}')
        while stack and depth < stack[-1][1]:
            stack.pop()
        if scen and depth == 0 and ('}' in code or s.endswith(';')):
            close_scenario()
            scen, stack, arms, fors = None, [], [], set()
    return sels, errs, step_docs


# frob:tests tools/tests/test_verify_links.py::VerifyLinks.test_verbs
def verb_coverage(step_docs):
    """Return {verb: [actor steps]} over the core [0.1] verbs (system steps do not count)."""
    spans = [(st, t.strip()) for st, d in step_docs.items() if not st.startswith('system.')
             for t in TICK_RE.findall(d)]
    out = {}
    for v in CORE_VERBS:
        out[v] = sorted({st for st, t in spans if t == v or t.startswith(v + ' ') or
                         (v.endswith(':') and t.startswith(v))})
    return out


# frob:tests tools/tests/test_verify_links.py::VerifyLinks.test_cli
def main(argv):
    """Scan the model files, print counts and findings, return the exit code."""
    head = argv[:argv.index('--files')] if '--files' in argv else argv
    pos = [a for a in head if not a.startswith('--')]
    root = os.path.abspath(pos[0]) if pos else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    if '--files' in argv:
        files = [os.path.abspath(f) for f in argv[argv.index('--files') + 1:]]
    else:
        files = [os.path.join(root, 'design', 'requirements.grmb')]
        files += sorted(glob.glob(os.path.join(root, 'design', 'usecases', '*.grmb')))
        files = [f for f in files if os.path.isfile(f)]
    sels, errs, docs = [], [], {}
    for f in files:
        s, e, d = scan_file(root, f)
        sels += s
        errs += e
        if os.sep + 'usecases' + os.sep in f or '/usecases/' in f.replace(os.sep, '/'):
            docs.update(d)
    count = {k: sum(1 for x in sels if x['kind'] == k) for k in ('test', 'case', 'stub', 'file', 'missing')}
    planned = sum(1 for x in sels if x['planned'] is not None and x['kind'] not in ('test', 'case'))
    uniq = {x['sel'] for x in sels}
    uniq_ok = {x['sel'] for x in sels if x['kind'] in ('test', 'case')}
    LOG.info('selectors %d resolving %d (test %d case %d) planned %d (stub %d missing %d) file %d; '
          'distinct %d resolving %d' % (len(sels), count['test'] + count['case'], count['test'], count['case'],
                                        planned, count['stub'], count['missing'], count['file'], len(uniq),
                                        len(uniq_ok)))
    if '--list' in argv:
        for x in sels:
            LOG.info('%s:%d %-7s %s%s%s' % (x['file'], x['line'], x['kind'], x['sel'],
                                          (' for ' + x['for']) if x['for'] else '',
                                          ('  [planned: %s]' % x['planned']) if x['planned'] else ''))
    summ = {}
    for (f, n, k, msg) in errs:
        summ[k] = summ.get(k, 0) + 1
        LOG.info('%s:%d %s %s' % (f, n, k, msg))
    if '--verbs' in argv:
        cov = verb_coverage(docs)
        hit = [v for v in CORE_VERBS if cov[v]]
        LOG.info('verbs %d covered %d' % (len(CORE_VERBS), len(hit)))
        for v in CORE_VERBS:
            LOG.info('  %-32s %s' % (v, ', '.join(cov[v]) if cov[v] else 'NOT MODELLED'))
        summ_v = {'verbs': len(CORE_VERBS), 'covered': len(hit)}
    else:
        summ_v = {}
    LOG.info('SUMMARY ' + json.dumps(dict(summ, **({'verbs_uncovered': summ_v['verbs'] - summ_v['covered']}
                                                if summ_v and summ_v['verbs'] != summ_v['covered'] else {})),
                                  sort_keys=True))
    return 1 if errs else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
