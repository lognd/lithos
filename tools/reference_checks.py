#!/usr/bin/env python3
"""Runs the programs of the reference of 1.0, as the tables <spec dir>/<product>/1.0/ref/checks.tsv say.

usage: python3 -I tools/reference_checks.py <spec dir> [--page <product>/<page>].. [--jobs N] [--patience N] [--list]

checks.tsv has one line for each command, in the order in which they run, and the columns page, command, seconds, wants:
  page      the number of the page, `08`
  command   the words of a command, without a shell. `python3` is this interpreter, `cc` the C compiler of the machine
            ($CC, else cc, gcc or clang). It runs in a copy of ref/ with the pages above it, so nothing is written into the
            tree; what one command of a page writes, such as a compiled program, the next ones find
  seconds   what it takes on a machine that has nothing else to do; the commands of a page have a minute together
  wants     may be missing: a regular expression that the output has to match, for a program without an exit status
A command fails when it ends with another status than 0, when its output does not match `wants`, or when it takes ten
times as long as the table says and longer than a minute; on a machine with other work --patience makes that N times
longer. Pages run side by side, --jobs of them at once (the number of processors, if not given). --list prints the commands
and runs none.
Fails (exit 1) on:
  failed      a command that failed; the end of its output is printed
  bad_table   a line without three or four columns, seconds that are no number, more than a minute for a page, a page
              that is not in the folder, a page asked for that no table has
Prints one line for each command and `SUMMARY {..}`. Without a table there is nothing to run and it passes.
"""
import concurrent.futures
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _speclib as L  # noqa: E402
import _log  # noqa: E402

LOG = _log.get('tools')

MINUTE = 60


# frob:tests tools/tests/test_reference.py::Checks.test_bad_tables
def table(folder):
    """([(page, words, seconds, wants)], [what is wrong]) of ref/checks.tsv below a folder 1.0."""
    rows, wrong, total = [], [], {}
    path = os.path.join(folder, 'ref', 'checks.tsv')
    names = {f.split('_')[0] for f in os.listdir(folder) if f.endswith('.md')}
    for n, line in enumerate(L.read_text(path).split('\n') if os.path.isfile(path) else [], 1):
        cells = line.split('\t')
        if not line.strip() or line.startswith('#') or cells[0] == 'page':
            continue
        if len(cells) not in (3, 4) or not cells[1].strip() or not re.fullmatch(r'\d+', cells[2]):
            wrong.append('line %d has not the columns page, command, seconds and perhaps wants' % n)
        elif cells[0] not in names:
            wrong.append('line %d: there is no page %s' % (n, cells[0]))
        else:
            rows.append((cells[0], cells[1].split(), int(cells[2]), cells[3] if len(cells) == 4 else ''))
            total[cells[0]] = total.get(cells[0], 0) + int(cells[2])
    return rows, wrong + ['page %s has %d seconds, a minute is all' % x for x in sorted(total.items()) if x[1] > MINUTE]


# frob:tests tools/tests/test_reference.py::Checks.test_a_program_in_c
def compiler():
    """The C compiler of this machine; `cc` when there is none, so that the message names it."""
    return os.environ.get('CC') or next((c for c in ('cc', 'gcc', 'clang') if shutil.which(c)), 'cc')


# frob:tests tools/tests/test_reference.py::Checks.test_too_slow
def run(words, where, limit):
    """(exit status or None when it was stopped, output) of one command. What it has started is stopped with it."""
    first = {'python3': sys.executable, 'cc': compiler()}.get(words[0], words[0])
    group = {'process_group': 0} if os.name == 'posix' else {}
    try:
        p = subprocess.Popen([first] + words[1:], cwd=where, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace', **group)
    except OSError as e:
        return 127, str(e)
    try:
        said = p.communicate(timeout=limit)[0]
        return p.returncode, said
    except subprocess.TimeoutExpired:
        if group:
            os.killpg(p.pid, signal.SIGKILL)
        else:
            p.kill()
        return None, p.communicate()[0]


# frob:tests tools/tests/test_reference.py::Checks.test_all_pass
def page(folder, rows, patience):
    """[(words, seconds taken, why it failed or '', output)] for the commands of one page, in a copy of the folder."""
    out = []
    with tempfile.TemporaryDirectory() as d:
        shutil.copytree(folder, os.path.join(d, '1.0'), ignore=shutil.ignore_patterns('__pycache__'))
        for _page, words, seconds, wants in rows:
            limit, begin = max(MINUTE, 10 * seconds) * patience, time.monotonic()
            status, said = run(words, os.path.join(d, '1.0', 'ref'), limit)
            why = 'stopped after %d s' % limit if status is None else 'exit status %d' % status if status else ''
            if not why and wants and not re.search(wants, said, re.M):
                why = 'its output does not match %s' % wants
            out.append((words, time.monotonic() - begin, why, said))
    return out


# frob:tests tools/tests/test_reference.py::Checks.test_all_pass
def main(argv):
    """Run the tables; return the exit code."""
    if not argv or argv[0].startswith('-'):
        LOG.info(__doc__)
        return 2
    spec, asked = argv[0], [argv[i + 1] for i, a in enumerate(argv[:-1]) if a == '--page']
    jobs, patience = (int(argv[argv.index(a) + 1]) if a in argv else b for a, b in (('--jobs', os.cpu_count() or 1), ('--patience', 1)))
    todo, fails = {}, {}
    for product in L.PRODUCT_DIRS:
        folder = os.path.join(spec, product, '1.0')
        rows, wrong = table(folder) if os.path.isdir(folder) else ([], [])
        for w in wrong:
            fails['bad_table'] = fails.get('bad_table', 0) + 1
            LOG.info('ERROR bad_table %s/1.0/ref/checks.tsv %s' % (product, w))
        for r in rows:
            todo.setdefault((product, r[0]), []).append(r)
    for a in asked:
        if tuple(a.split('/')) not in todo:
            fails['bad_table'] = fails.get('bad_table', 0) + 1
            LOG.info('ERROR bad_table no table has the page %s' % a)
    todo = {k: v for k, v in todo.items() if not asked or '/'.join(k) in asked}
    if '--list' in argv:
        for (product, name), rows in todo.items():
            for r in rows:
                LOG.info('%s/%s %3d s  %s' % (product, name, r[2], ' '.join(r[1])))
        todo = {}
    done = 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, jobs)) as pool:
        work = {pool.submit(page, os.path.join(spec, k[0], '1.0'), rows, patience): k for k, rows in todo.items()}
        for f in concurrent.futures.as_completed(work):
            for words, took, why, said in f.result():
                done += 1
                LOG.info('%-4s %s/%s %6.1f s  %s' % (('FAIL' if why else 'ok',) + work[f] + (took, ' '.join(words))))
                if why:
                    fails['failed'] = fails.get('failed', 0) + 1
                    LOG.info('  %s; the end of its output:\n%s' % (why, '\n'.join('  | ' + x for x in said.strip().split('\n')[-15:])))
    LOG.info('pages %d commands %d failed %d' % (len(todo), done, fails.get('failed', 0)))
    LOG.info('SUMMARY %s' % json.dumps(fails, sort_keys=True))
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
