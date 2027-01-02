#!/usr/bin/env python3
"""Run every spec gate and print one `name rc=N` line each (any nonzero rc is a failure).

usage: python3 -I tools/gates.py <spec dir> [--conformance <dir>] [--baseline N] [--allow-missing] [-v]

Gates: codes_lint (R1; --baseline sets the bare-cite ceiling), codes_index check, link_check,
ascii_check, keywords_check, reference_grammar, and, with --conformance, conformance_lint. -v prints each gate's output.
Exit 1 when any gate fails.
"""
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _log  # noqa: E402

LOG = _log.get('tools')

HERE = os.path.dirname(os.path.abspath(__file__))


# frob:tests tools/tests/test_gates.py::Gates.test_runs_every_gate_and_fails_on_any
def main(argv):
    """Run every gate as a subprocess; return 1 if any failed."""
    if not argv or argv[0].startswith('-'):
        LOG.info(__doc__)
        return 2
    spec = argv[0]
    verbose = '-v' in argv
    lint = ['codes_lint.py', spec]
    if '--baseline' in argv:
        lint += ['--baseline', argv[argv.index('--baseline') + 1]]
    gates = [('codes_lint', lint), ('codes_index', ['codes_index.py', 'check', spec]),
             ('link_check', ['link_check.py', spec]), ('ascii_check', ['ascii_check.py', spec]),
             ('keywords_check', ['keywords_check.py', spec]), ('reference_grammar', ['reference_grammar.py', spec])]
    if '--conformance' in argv:
        conf = argv[argv.index('--conformance') + 1]
        gates.append(('conformance_lint', ['conformance_lint.py', spec, conf] +
                      (['--allow-missing'] if '--allow-missing' in argv else [])))
    bad = 0
    for name, cmd in gates:
        p = subprocess.run([sys.executable, '-I', os.path.join(HERE, cmd[0])] + cmd[1:],
                           capture_output=True, text=True, encoding='utf-8')
        summary = [l for l in p.stdout.splitlines() if l.startswith('SUMMARY')]
        LOG.info('%s rc=%d %s' % (name, p.returncode, summary[-1] if summary else ''))
        if verbose:
            LOG.info(p.stdout + p.stderr)
        bad += p.returncode != 0
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
