"""Compare the strict grammar gate (tools/grammar/check_grammar.py --report) with regolith-syntax.

    python -I tools/grammar/indep/rs_compare.py <repo_root> <strict_report.tsv> <probe_exe> [--md OUT] [--list]

The strict report must come from `check_grammar.py docs/spec --corpus conformance --report <tsv>`.
<probe_exe> reads `<product>\\t<path>` lines on stdin and prints `<path>\\t<code|OK>\\t<line>:<col>\\t<level>`
per file (the first error-level diagnostic of `regolith_syntax::parse`).
Spec fences are written to a temp dir with their product's extension. Prints a SUMMARY line.
"""
import json
import os
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import spec_inputs as si  # noqa: E402
sys.path.append(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
import _log  # noqa: E402

LOG = _log.get('tools')

CODE_AT = re.compile(r'^([A-Z]\d{5}) ')
# codes the strict gate takes from its CST checks (cst_checks.py), not from the PEG
CST_CODES = {'R10106', 'R10211', 'R10201', 'R10102', 'R10320', 'R10103', 'R25313'}


def parse_report(text):
    """(file, block_line) -> row; row['strict'] = (code, block-relative line) or ('OK', None)."""
    out = {}
    lines = text.split('\n')
    hdr = lines[0].split('\t')
    for ln in lines[1:]:
        if not ln.strip():
            continue
        r = dict(zip(hdr, ln.split('\t')))
        f = r['file'].replace('\\', '/')
        line = int(r['line'])
        m = CODE_AT.match(r.get('expected_tokens', ''))
        r['strict'] = (m.group(1), int(r['far_line']) - line) if m else ('OK', None)
        out[(f, line)] = r
    return out


# frob:tests tools/grammar/indep/tests/test_rs_compare.py::Compare.test_parse_probe
def parse_probe(text):
    """Probe output -> {path: (code or OK, line or None)}."""
    out = {}
    for ln in text.split('\n'):
        p = ln.split('\t')
        if len(p) >= 3:
            out[p[0]] = ('OK', None) if p[1] == 'OK' else (p[1], int(p[2].split(':')[0]))
    return out


# frob:tests tools/grammar/indep/tests/test_rs_compare.py::Compare.test_classify
def classify(strict, rs):
    """Agreement class of a strict-gate result and a regolith-syntax result."""
    if strict[0] == 'OK' and rs[0] == 'OK':
        return 'agree_clean'
    if strict[0] == rs[0]:
        return 'agree_code_line' if strict[1] == rs[1] else 'agree_code_other_line'
    if rs[0] == 'OK':
        return 'gate_only_refuses'
    if strict[0] == 'OK':
        return 'rs_only_refuses'
    return 'both_refuse_differ'


# frob:tests tools/grammar/indep/tests/test_rs_compare.py::Compare.test_main_with_fake_probe
def main(argv):
    """CLI entry; see the module docstring."""
    if len(argv) < 4:
        LOG.info(__doc__)
        return 2
    root, report, probe = os.path.abspath(argv[1]), argv[2], argv[3]
    md_out = argv[argv.index('--md') + 1] if '--md' in argv else None
    with open(report, encoding='utf-8') as fh:
        rows = parse_report(fh.read())
    tmp = tempfile.mkdtemp(prefix='rs_cmp_')
    ext_of = {'quartzite': '.qz', 'qzp': '.qzp', 'galena': '.gln', 'cuprite': '.cup', 'hematite': '.hem',
              'fluorite': '.flu'}
    feed, keyof, texts = [], {}, {}
    spec = os.path.join(root, 'docs', 'spec')
    for d, ds, fs in os.walk(spec):
        ds[:] = sorted(x for x in ds if x != '1.0')  # tools/reference_grammar.py reads those pages
        for f in sorted(fs):
            if not f.endswith('.md'):
                continue
            p = os.path.join(d, f)
            rel = os.path.relpath(p, spec).replace('\\', '/')
            with open(p, 'rb') as fh:
                md = fh.read().decode('utf-8', errors='surrogateescape')
            for fe in si.fences(md):
                if fe.tag not in ext_of:
                    continue
                key = (rel, fe.line - 1)
                if key not in rows:
                    continue
                path = os.path.join(tmp, 'b%05d%s' % (len(feed), ext_of[fe.tag]))
                with open(path, 'w', encoding='utf-8', errors='surrogateescape', newline='') as fh:
                    fh.write(fe.text.rstrip('\n'))
                feed.append('%s\t%s' % ('quartzite' if fe.tag == 'qzp' else fe.tag, path))
                keyof[path] = key
                texts[key] = fe.text
    for key in rows:
        if key[0].startswith('conformance/'):
            path = os.path.join(root, *key[0].split('/'))
            prod = si.product_of_ext(os.path.splitext(path)[1])
            if prod:
                feed.append('%s\t%s' % (prod[0], path))
                keyof[path] = key
    cmd = [sys.executable, '-I', probe] if probe.endswith('.py') else [probe]   # a .py probe: tests
    out = subprocess.run(cmd, input='\n'.join(feed) + '\n', capture_output=True, text=True,
                         encoding='utf-8', errors='replace').stdout
    rs = parse_probe(out)
    summary, listing = {}, []
    for path, key in keyof.items():
        if path not in rs:
            summary['probe_missing'] = summary.get('probe_missing', 0) + 1
            continue
        st = rows[key]['strict']
        c = classify(st, rs[path])
        kind = 'corpus' if key[0].startswith('conformance/') else 'fence'
        summary['%s.%s' % (kind, c)] = summary.get('%s.%s' % (kind, c), 0) + 1
        if c not in ('agree_clean', 'agree_code_line'):
            listing.append((c, key, st, rs[path]))
    if '--list' in argv:
        for c, key, st, r in sorted(listing):
            LOG.info('%s\t%s:%s\tgate %s\trs %s' % (c, key[0], key[1], st, r))
    if md_out:
        with open(md_out, 'w', encoding='utf-8', newline='\n') as fh:
            fh.write('# Strict gate vs regolith-syntax (generated by tools/grammar/indep/rs_compare.py)\n'
                     'Status: current\n\nSUMMARY `%s`\n\n| class | block (file:fence line, 0 = whole file) '
                     '| gate (code, line in block) | regolith-syntax |\n|---|---|---|---|\n'
                     % json.dumps(dict(sorted(summary.items()))))
            for c, key, st, r in sorted(listing):
                fh.write('| %s | %s:%s | %s %s | %s %s |\n' % (c, key[0], key[1], st[0], st[1] or '', r[0], r[1] or ''))
    LOG.info('SUMMARY ' + json.dumps(dict(sorted(summary.items()))))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
