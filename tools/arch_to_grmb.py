#!/usr/bin/env python3
"""One-time bootstrap of design/model.grmb, the grimble code model of lithos (lithos 14.7.6, N14-L311).

usage: python -I tools/arch_to_grmb.py [--spec DIR] [--root DIR] [--out FILE] [--no-fmt] [--check] [--force]

Decision N14-L311 (amends U-D39; closes DY3-9, IP-X6): the design models are authored, there is no
generated mirror, and this script is not a gate. The gate on the code model is
`python -I tools/layer_lint.py --model design/model.grmb`, which refuses crate nodes or edges that differ
from the 14.2.2 `crate-graph` fence. This script stays as the bootstrap and as a review aid: it prints
what the fence and tables give today, so an author can see what a spec change means for the model.
Reads, never copies: the `crate-graph` and `crate-layers` fences of 14.2 (through tools/layer_lint.py:
nodes, layers, edges), the crate tables of 14.1 (doc line, IC, task, ships) and the IC tables of 14.4
(owner task, 4.10 block). The only hand data here binds the spec to code: SHAPE (the one Rust item a
contract freezes) and the flow-contract choice of `_pick`. A record is bound only when its directory
exists under --root (default the repository); the rest are listed as deferred in the header.
--out that exists is the authored model and is not overwritten without --force (exit 2).
--no-fmt skips `grimble fmt` (tests); --check exits 1 when --out differs from the bootstrap text
(information for the author, not a gate). Exit 2 when the fences break a reading rule.
"""
import hashlib
import os
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import layer_lint  # noqa: E402

REPO = layer_lint.REPO
LOG = layer_lint.LOG
IC_ID = re.compile(r'IC-[A-Z]+(?:-[A-Z]+)*')
# The one Rust item (path under the crate's src/) each contract freezes; one identity each (SYS003).
# An IC with no entry has no contract until its owning task binds an item here.
SHAPE = {
    'IC-NUM': 'exact.rs::Exact',
    'IC-UNITS': 'table.rs::UnitTable',
    'IC-BAND': 'band.rs::Band',
    'IC-HASH': 'k8.rs::k8_hash',
    'IC-CARRY': 'carry.rs::Carry',
    'IC-STORE': 'lib.rs::Store',
    'IC-DIAG': 'lib.rs::Code',
    'IC-LEX': 'lexer.rs::Token',
    'IC-CST': 'cst.rs::Node',
    'IC-AST': 'parser.rs::Parse',
    'IC-FRONTEND': 'parser.rs::parse_with',
    'IC-PROFILE': 'lib.rs::PROFILE',
    'IC-SYM': 'expr.rs::Expr',
    'IC-TIME': 'lib.rs::Instant',
    'IC-RNG': 'lib.rs::Philox4x32_10',
    'IC-RECORDS': 'lib.rs::Diagnostic',
}


def _pick(producer, consumer, contracts):
    """The contract a flow carries: the producer's one contract, or the IC 14.4.1 names for this consumer."""
    if producer.name == 'regolith-syntax':
        want = 'IC-FRONTEND' if consumer.area not in layer_lint.NON_PRODUCT_AREAS else 'IC-AST'
    elif producer.name == 'lithos-protocol' and consumer.area in ('sim', 'feldspar'):
        want = None  # IC-COSIM, IC-PRODUCER: their own contracts, not the record stream
    else:
        want = contracts[0] if len(contracts) == 1 else None
    return want if want in contracts else None


def find_file(spec, name):
    """Path of the spec file called `name`, or None."""
    for base, _, files in os.walk(spec):
        if name in files:
            return os.path.join(base, name)
    return None


def read_tables(path):
    """Every pipe table of a markdown file as a list of {header: cell} rows."""
    if not path:
        return []
    with open(path, encoding='utf-8') as f:
        lines = f.read().splitlines()
    tables, i = [], 0
    while i + 1 < len(lines):
        if lines[i].startswith('|') and re.match(r'^\|[-| :]+\|$', lines[i + 1].strip()):
            head = _cells(lines[i])
            rows, i = [], i + 2
            while i < len(lines) and lines[i].startswith('|'):
                rows.append(dict(zip(head, _cells(lines[i]))))
                i += 1
            tables.append(rows)
        else:
            i += 1
    return tables


def _cells(line):
    """The cells of one table line."""
    return [c.strip() for c in line.strip().strip('|').split('|')]


def _key(cell):
    """The crate or product a row describes: its first backticked name, else its first word."""
    m = re.search(r'`([a-z0-9-]+)`', cell)
    return m.group(1) if m else (cell.split() or [''])[0]


def crate_rows(path):
    """14.1 rows by crate or product name: doc, ic cell, task, ships."""
    out = {}
    for table in read_tables(path):
        for row in table:
            cols = list(row)
            if not cols or cols[0] not in ('Crate', 'Pack crate', 'Product'):
                continue
            out.setdefault(_key(row[cols[0]]), {
                'doc': row[cols[1]] if len(cols) > 1 else '',
                'ic': row.get('IC', ''),
                'task': row.get('Task') or row.get('Tasks') or '',
                'ships': row.get('Ships') or row.get('Tier (toolchain)') or '',
            })
    return out


def ic_rows(path, spec):
    """14.4 per IC: spec link (4.10 block for a kernel IC, the 14.4 heading otherwise) and owner task."""
    out = {}
    if not path:
        return out
    rel = 'docs/spec/' + os.path.relpath(path, spec).replace('\\', '/')
    with open(path, encoding='utf-8') as f:
        text = f.read()
    for m in re.finditer(r'^### (IC-[A-Z-]+ .*)$', text, re.M):
        slug = re.sub(r'[^a-z0-9 -]', '', m.group(1).lower()).replace(' ', '-')
        out[IC_ID.match(m.group(1)).group(0)] = {'spec': rel + '#' + slug, 'task': ''}
    last = None
    for table in read_tables(path):
        for row in (r for r in table if 'Block' in r and 'IC' in r):
            last = _block_link(row['Block'], path, spec) or _named_block(row['Block'], out) or last
            ids = IC_ID.findall(row['IC'])
            tasks = [t.strip() for t in row.get('Task', '').split(',')]
            for k, ic in enumerate(ids):  # one task per IC when the cell lists one each
                out[ic] = {'spec': last, 'task': tasks[k] if len(tasks) == len(ids) else row.get('Task', '')}
    return out


def _block_link(cell, path, spec):
    """The repository path and anchor of a markdown link in a Block cell, or None."""
    link = re.search(r'\]\(([^)#]+)(#[^)]*)?\)', cell)
    return _spec_path(path, spec, link.group(1)) + (link.group(2) or '') if link else None


def _spec_path(path, spec, href):
    """A link target relative to the repository (docs/spec/...)."""
    target = os.path.normpath(os.path.join(os.path.dirname(path), href))
    return 'docs/spec/' + os.path.relpath(target, spec).replace('\\', '/')


def _named_block(cell, out):
    """The link of a block named by IC id ("the IC-TIME block"), or None."""
    m = IC_ID.search(cell)
    return out.get(m.group(0), {}).get('spec') if m else None


def primary_ics(cell):
    """IC ids a crate implements whole (an id followed by a parenthesis names a part only)."""
    return [m.group(0) for m in IC_ID.finditer(cell) if not cell[m.end():].lstrip().startswith('(')]


class Node:
    """One bound record: its grimble reference, ownership globs and table data."""

    def __init__(self, rec, row, members):
        local = rec.name[len(rec.area) + 1:] if rec.name.startswith(rec.area + '-') else rec.name
        self.rec, self.row = rec, row
        self.ref = rec.area + '.' + local.replace('-', '_')
        base = 'crates/%s/' % rec.area
        self.owns = [base + m + '/**' for m in members]
        inner = members[0] if len(members) == 1 else '{' + ','.join(members) + '}'
        self.src = base + inner + '/src/**'
        self.dir = base + members[0]


def present(rec, root):
    """The member patterns of a record that match a crate directory (with src/) under root/crates/<area>/."""
    area = os.path.join(root, 'crates', rec.area)
    dirs = [d for d in os.listdir(area) if os.path.isdir(os.path.join(area, d, 'src'))] if os.path.isdir(area) else []
    return [m for m in rec.members if any(layer_lint._matches(m, d) for d in dirs)]


def claims(nodes, layers, succ):
    """Minimal `noflow A -> Y` cover of every pair with layer(A) >= layer(Y), A != Y."""
    reach = {}
    for n in nodes:
        seen, st = {n}, [n]
        while st:
            for m in succ[st.pop()]:
                if m not in seen:
                    seen.add(m)
                    st.append(m)
        reach[n] = seen

    def forbidden(x, y):
        return x != y and layers[x] >= layers[y]

    out = []
    for y in nodes:
        bad = [a for a in nodes if forbidden(a, y)]
        for a in bad:
            if not any(b != a and a in reach[b] for b in bad):
                out.append((a, y))
    for y in nodes:  # soundness: every forbidden pair is reached from a claimed source, none reaches y
        srcs = [a for a, yy in out if yy == y]
        assert all(any(x in reach[a] for a in srcs) for x in nodes if forbidden(x, y)), y
        assert not any(y in reach[a] for a in srcs), y
    return out


def generate(spec, root):
    """The model text; raise ValueError when the fences break a reading rule."""
    g, edges, layers, found = layer_lint.load(spec)
    if found or layers is None:
        raise ValueError('; '.join(found or g.errors))
    gpath, glines = layer_lint.one_fence(spec, 'crate-graph')
    digest = hashlib.sha256('\n'.join(glines).encode('utf-8')).hexdigest()
    rows = crate_rows(find_file(spec, '14_1_repo_and_crates.md'))
    icinfo = ic_rows(find_file(spec, '14_4_interface_contracts.md'), spec)
    found_members = {r.name: present(r, root) for r in g.records}
    nodes = {r.name: Node(r, rows.get(r.name, {}), found_members[r.name]) for r in g.records if found_members[r.name]}
    deferred = [r.name for r in g.records if r.name not in nodes]
    flows = sorted((d, c) for c in nodes for d in edges[c] if d in nodes)
    succ = {n: {c for d, c in flows if d == n} for n in nodes}
    for d, c in flows:
        assert layers[d] < layers[c], (d, c)

    contracts, ic_deferred = {}, []
    for name, n in nodes.items():
        for ic in primary_ics(n.row.get('ic', '')):
            if ic in SHAPE:
                contracts.setdefault(name, []).append(ic)
            else:
                ic_deferred.append(ic)

    out = []
    w = out.append
    rel = os.path.relpath(gpath, spec).replace('\\', '/')
    w('grimble = "2";')
    w('module lithos;')
    w('')
    w('use "caps/*.grmb";')
    w('use "requirements.grmb";')
    w('use "usecases/*.grmb";')
    w('')
    for line in (
        'Authored (decision N14-L311, lithos 14.7.6); bootstrapped by tools/arch_to_grmb.py, which is not a',
        'gate. `python -I tools/layer_lint.py --model design/model.grmb` refuses crate nodes or edges that',
        'differ from the 14.2.2 fence; edit this model by hand after a spec or crate change.',
        'Vocabulary (14.7.6 item 4): a grimble flow is a lithos carry or record stream between crates, a',
        'grimble contract is an IC block of 14.4, a grimble claim is a CI gate or slice output (here: R-a).',
        'Source: the crate-graph fence of docs/spec/%s, sha256 %s.' % (rel, digest),
        'Nodes: one per `crate` record and one per `group` record of 14.2.2 whose directory exists;',
        '`attr layer` is the 14.2.1 derivation. Flows: one per fence edge, data direction (from the',
        'dependency to its dependent); SYS013 makes every cross-crate code edge need one. Claims:',
        '`noflow A -> Y` for every minimal A with layer(A) >= layer(Y), so a flow against the layers',
        'trips CLAIM001 (R-a; R-b, R-d, R-e are judged on the fence by layer_lint). Contracts: one per',
        'IC of the 14.1 crate tables whose crate exists and whose item is bound in SHAPE; spec links',
        'come from 14.4 (4.10 block for kernel ICs). Capability grants live in caps/*.grmb.',
        'Deferred records (no directory yet): %s.' % (', '.join(deferred) or 'none'),
        'Deferred contracts (crate exists, no item bound): %s.' % (', '.join(sorted(set(ic_deferred))) or 'none'),
    ):
        w('// ' + line)
    w('')
    for area in sorted({n.rec.area for n in nodes.values()}):
        w('namespace %s {' % area)
        for n in sorted((n for n in nodes.values() if n.rec.area == area), key=lambda n: n.ref):
            doc = n.row.get('doc') or ('group of ' + ' '.join(n.rec.members))
            w('  /// %s: %s' % (n.rec.name, doc))
            w('  node %s : trusted {' % n.ref.split('.', 1)[1])
            w('    kind component;')
            w('    clearance Internal;')
            for o in n.owns:
                w('    owns %s;' % _q(o))
            w('    attr crate = %s;' % _q(n.rec.name))
            w('    attr layer = %d;' % layers[n.rec.name])
            for attr in ('ships', 'task'):
                if n.row.get(attr):
                    w('    attr %s = %s;' % (attr, _q(n.row[attr])))
            ics = IC_ID.findall(n.row.get('ic', ''))
            if ics:
                w('    attr ic = [%s];' % ', '.join(_q(i) for i in ics))
            w('  }')
        w('}')
        w('')
    w('/// Everything that is not a crate: root metadata, docs and the spec, design models, the conformance')
    w('/// corpus, tools, changelog, mailbox and agent settings. Crate nodes are more specific, so they win')
    w('/// their own paths (grmb 6.5).')
    w('node repo_support : trusted {')
    w('  kind component;')
    w('  clearance Internal;')
    w('  owns "*";')
    w('  owns ".*";')
    w('  owns "{.github,COMMS,board_study,changelog.d,conformance,design,docs,examples,packages,spec,'
      'test-only,tools}/**";')
    w('}')
    w('')
    for name in sorted(contracts):
        n = nodes[name]
        for ic in contracts[name]:
            info = icinfo.get(ic, {})
            w('/// %s: the frozen public shape of %s (14.4; an IC bump per 14.4.2 changes it).' % (ic, name))
            w('contract %s {' % ic.lower().replace('-', '_'))
            w('  shape %s;' % _q(n.dir + '/src/' + SHAPE[ic]))
            if info.get('spec'):
                w('  attr spec = %s;' % _q(info['spec']))
            w('  attr owner_task = %s;' % _q(info.get('task') or n.row.get('task', '')))
            w('}')
            w('')
    for d, c in flows:
        a, b = nodes[d], nodes[c]
        ic = _pick(a.rec, b.rec, contracts.get(d, []))
        w('/// %s -> %s (14.2.2: %s depends on %s).' % (d, c, c, d))
        w('flow %s : %s -> %s {' % ((a.ref + '_to_' + b.ref).replace('.', '_'), a.ref, b.ref))
        w('  label Internal;')
        w('  producer %s;' % _q(a.src))
        w('  consumer %s;' % _q(b.src))
        if ic:
            w('  contract %s;' % ic.lower().replace('-', '_'))
        w('}')
        w('')
    refs = {nodes[k].ref: k for k in nodes}
    for a, y in claims(sorted(refs), {r: layers[refs[r]] for r in refs},
                       {r: {nodes[c].ref for c in succ[refs[r]]} for r in refs}):
        w('claim layer_%s {' % (a + '__' + y).replace('.', '_'))
        w('  noflow %s -> %s;' % (a, y))
        w('}')
    w('')
    text = '\n'.join(out)
    text.encode('ascii')
    return text, len(nodes), len(flows), sum(len(v) for v in contracts.values())


def _q(s):
    """A grimble string literal."""
    return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'


def fmt(text):
    """The text in `grimble fmt` alpha-normal form (formatted alone in a temp directory)."""
    with tempfile.TemporaryDirectory(prefix='arch_to_grmb_') as d:
        p = os.path.join(d, 'model.grmb')
        with open(p, 'w', encoding='ascii', newline='\n') as f:
            f.write(text)
        r = subprocess.run(['grimble', 'fmt', '--quiet'], cwd=d, capture_output=True, text=True, encoding='utf-8')
        if r.returncode != 0:
            raise ValueError('grimble fmt rc=%d: %s' % (r.returncode, (r.stdout + r.stderr).strip()[-400:]))
        with open(p, encoding='ascii') as f:
            return f.read()


# frob:tests tools/tests/test_arch_to_grmb.py::Generate.test_nodes_and_flows_follow_the_fence
def main(argv):
    """Bootstrap or compare the model; see the module doc."""
    if '-h' in argv or '--help' in argv:
        LOG.info(__doc__)
        return 0
    spec = layer_lint._arg(argv, '--spec', os.path.join(REPO, 'docs', 'spec'))
    root = layer_lint._arg(argv, '--root', REPO)
    out = layer_lint._arg(argv, '--out', os.path.join(REPO, 'design', 'model.grmb'))
    try:
        text, n_nodes, n_flows, n_contracts = generate(spec, root)
        if '--no-fmt' not in argv:
            text = fmt(text)
    except (ValueError, OSError) as e:
        LOG.info('error %s', e)
        return 2
    if '--check' in argv:
        old = open(out, encoding='ascii').read() if os.path.exists(out) else ''
        if old != text:
            a, b = old.splitlines(), text.splitlines()
            k = next((i for i in range(min(len(a), len(b))) if a[i] != b[i]), min(len(a), len(b)))
            LOG.info('differs %s from the bootstrap at line %d (information, not a gate: N14-L311)', out, k + 1)
            return 1
        LOG.info('up to date %s', out)
        return 0
    if os.path.exists(out) and '--force' not in argv:
        LOG.info('error %s exists and is authored (N14-L311); compare with --check or overwrite with --force', out)
        return 2
    with open(out, 'w', encoding='ascii', newline='\n') as f:
        f.write(text)
    LOG.info('wrote %s: nodes %d, flows %d, contracts %d', out, n_nodes, n_flows, n_contracts)
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
