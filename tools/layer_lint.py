#!/usr/bin/env python3
"""Layer lint of lithos 14.2: reads the `crate-graph` and `crate-layers` fences of the spec, checks
them by the reading rules of 14.2.2 and R-b, R-d, R-e of 14.2.3, and checks the workspace (`cargo
metadata`) and optionally a grimble code model against them (R-a).

usage: python -I tools/layer_lint.py [--spec DIR] [--metadata FILE | --no-cargo] [--model FILE] [--print]

--spec      the spec tree holding exactly one fence of each kind (default docs/spec)
--metadata  a saved `cargo metadata --format-version 1 --no-deps` JSON; default runs cargo at the root
--no-cargo  check the fences (and --model) only
--model     a .grmb code model: nodes with `attr crate` and their flows must equal the fence edges
--print     print the derived `crate-layers` fence body and exit

Findings are one line each, `<slug> <detail>`; a final `SUMMARY {..}` line ({} = pass). Exit 0 clean,
1 on a finding, 2 when the fences cannot be read.
"""
import json
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _log  # noqa: E402

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LOG = _log.get('tools')
NAME = re.compile(r'^[a-z0-9-]+\*?$')
NON_PRODUCT_AREAS = ('regolith', 'lithos', 'sim', 'feldspar')


class Record:
    """One `crate` or `group` line of the crate-graph fence."""

    def __init__(self, kind, name, area, members, deps, line):
        self.kind, self.name, self.area = kind, name, area
        self.members, self.deps, self.line = members, deps, line


class Graph:
    """The parsed fence: records in fence order, a name index and the reading-rule errors."""

    def __init__(self):
        self.records, self.by_name, self.errors = [], {}, []


def find_fences(spec_dir, info):
    """Return [(path, body lines)] of every fence whose info string is `info` under spec_dir."""
    found = []
    for base, dirs, files in os.walk(spec_dir):
        dirs.sort()
        for fn in sorted(files):
            if not fn.endswith('.md'):
                continue
            p = os.path.join(base, fn)
            with open(p, encoding='utf-8') as f:
                lines = f.read().splitlines()
            i = 0
            while i < len(lines):
                if lines[i].strip() == '```' + info:
                    j = i + 1
                    while j < len(lines) and lines[j].strip() != '```':
                        j += 1
                    found.append((p, lines[i + 1:j]))
                    i = j
                i += 1
    return found


def one_fence(spec_dir, info):
    """The body of the one `info` fence; raise ValueError naming the count otherwise."""
    found = find_fences(spec_dir, info)
    if len(found) != 1:
        raise ValueError('fence_count %s %d (14.2.2 requires exactly one)' % (info, len(found)))
    return found[0]


def parse_graph(lines):
    """Parse crate-graph lines by the 14.2.2 grammar; reading rule 1 (unique names) included."""
    g = Graph()
    for n, raw in enumerate(lines, 1):
        text = raw.split('#', 1)[0].strip()
        if not text:
            continue
        rec = _parse_record(text, n)
        if rec is None:
            g.errors.append('record_malformed line %d: %s' % (n, text))
            continue
        if rec.name in g.by_name:
            g.errors.append('name_duplicate %s (line %d)' % (rec.name, n))
            continue
        g.records.append(rec)
        g.by_name[rec.name] = rec
    return g


def _parse_record(text, n):
    """One record or None when it breaks the grammar."""
    if ':' not in text:
        return None
    head, deps = text.split(':', 1)
    deps = deps.split()
    if deps == ['-']:
        deps = []
    elif not deps or not all(NAME.match(d) for d in deps) or '-' in deps:
        return None
    if '=' in head:
        left, members = head.split('=', 1)
        left, members = left.split(), members.split()
        if len(left) != 3 or left[0] != 'group' or not members or not all(NAME.match(m) for m in members):
            return None
        kind, name, area = left
    else:
        left = head.split()
        if len(left) != 3 or left[0] != 'crate':
            return None
        kind, name, area = left
        members = [name]
    if not NAME.match(name) or name.endswith('*') or not NAME.match(area):
        return None
    return Record(kind, name, area, members, deps, n)


def _matches(pattern, name):
    """Pattern rule of 14.2.2: a name, or a prefix followed by `*` at the end."""
    if pattern.endswith('*'):
        return name.startswith(pattern[:-1])
    return name == pattern


def expand(g):
    """Map each record name to the set of record names it depends on (reading rule 2)."""
    crates = [r.name for r in g.records if r.kind == 'crate']
    edges = {}
    for r in g.records:
        out = set()
        for d in r.deps:
            if d.endswith('*'):
                hit = [c for c in crates if c != r.name and _matches(d, c)]
            elif d in g.by_name and d != r.name:
                hit = [d]
            else:
                hit = []
            if not hit:
                g.errors.append('dep_unmatched %s: %s' % (r.name, d))
            out.update(hit)
        edges[r.name] = out
    return edges


def derive_layers(g, edges):
    """Layer per 14.2.1 (L0 no deps, else one above the highest); None on a cycle (rule 5)."""
    layer, state = {}, {}

    def visit(n, path):
        if state.get(n) == 'done':
            return layer[n]
        if state.get(n) == 'open':
            cyc = path[path.index(n):] + [n]
            g.errors.append('graph_cycle %s' % ' -> '.join(cyc))
            raise _Cycle()
        state[n] = 'open'
        deps = [visit(d, path + [n]) for d in sorted(edges.get(n, ()))]
        layer[n] = 1 + max(deps) if deps else 0
        state[n] = 'done'
        return layer[n]

    try:
        for r in g.records:
            visit(r.name, [])
    except _Cycle:
        return None
    return layer


class _Cycle(Exception):
    pass


def print_layers(g, layers):
    """The crate-layers fence body: one line per layer, nodes in record order."""
    out = []
    for k in range(max(layers.values()) + 1 if layers else 0):
        names = [r.name for r in g.records if layers[r.name] == k]
        out.append('  '.join(['L%d' % k] + names))
    return out


def _products(g):
    """The product groups: group records outside the kernel, workspace, sim and pack areas."""
    return [r for r in g.records if r.kind == 'group' and r.area not in NON_PRODUCT_AREAS]


def _names_product(products, dep, own):
    """True when a dependency token names a product group other than `own`, or its members."""
    return any(p is not own and (dep == p.name or any(_matches(dep, m) or _matches(m, dep) for m in p.members))
               for p in products)


def rule_b(g):
    """R-b: no product group lists another product's group or members."""
    ps = _products(g)
    return ['rule_r_b %s: %s' % (r.name, d) for r in ps for d in r.deps if _names_product(ps, d, r)]


def rule_d(g):
    """R-d: no regolith record lists a group, lithos-io, magnetite or lithos-cli."""
    groups = {r.name for r in g.records if r.kind == 'group'}
    banned = {'lithos-io', 'magnetite', 'lithos-cli'} | groups
    ps = _products(g)
    return ['rule_r_d %s: %s' % (r.name, d) for r in g.records if r.area == 'regolith' for d in r.deps
            if d in banned or _names_product(ps, d, None)]


def rule_e(g):
    """R-e: the sim group and the feldspar packs list no product group and not lithos-cli."""
    ps = _products(g)
    return ['rule_r_e %s: %s' % (r.name, d) for r in g.records if r.area in ('sim', 'feldspar') for d in r.deps
            if d == 'lithos-cli' or _names_product(ps, d, None)]


def check_rules(g):
    """R-b, R-d and R-e of 14.2.3, judged on the records as written."""
    return rule_b(g) + rule_d(g) + rule_e(g)


def owner(g, package):
    """Record names owning a cargo package (rule 3: exactly one)."""
    if package in g.by_name and g.by_name[package].kind == 'crate':
        return [package]
    return [r.name for r in g.records if r.kind == 'group' and any(_matches(m, package) for m in r.members)]


def _reaches(edges, a, b):
    """True when record a depends on record b through the graph."""
    seen, stack = set(), [a]
    while stack:
        n = stack.pop()
        for m in edges.get(n, ()):
            if m == b:
                return True
            if m not in seen:
                seen.add(m)
                stack.append(m)
    return False


def check_metadata(g, edges, meta):
    """Rules 3 and 4 and R-a on the workspace; return (findings, planned record names)."""
    found = []
    root = meta['workspace_root'].replace('\\', '/').rstrip('/')
    pkgs = {p['name']: p for p in meta['packages']}
    own = {}
    for name in sorted(pkgs):
        o = owner(g, name)
        if not o:
            found.append('package_unowned %s' % name)
        elif len(o) > 1:
            found.append('package_ambiguous %s: %s' % (name, ', '.join(o)))
        else:
            own[name] = o[0]
            rel = pkgs[name]['manifest_path'].replace('\\', '/')
            rel = rel[len(root) + 1:] if rel.startswith(root + '/') else rel
            want = 'crates/%s/%s/Cargo.toml' % (g.by_name[o[0]].area, name)
            if rel != want:
                found.append('manifest_dir %s: %s, want %s' % (name, rel, want))
    for name in sorted(own):
        a = own[name]
        for d in pkgs[name].get('dependencies', []):
            dep = d['name']
            if dep not in own:
                continue
            b = own[dep]
            if d.get('kind') == 'dev':
                if b != a and _reaches(edges, b, a):
                    found.append('dev_edge_cycle %s -> %s' % (name, dep))
                continue
            if a == b and g.by_name[a].kind == 'group':
                continue
            if b not in edges.get(a, ()):
                found.append('unlisted_edge %s -> %s' % (name, dep))
    used = set(own.values())
    planned = [r.name for r in g.records if r.name not in used]
    return found, planned


def parse_model(text):
    """Crate nodes ({ref: (crate, layer)}) and flows [(src ref, dst ref)] of a .grmb model."""
    nodes, flows = {}, []
    ns, cur = [], None
    depth = 0
    for raw in text.splitlines():
        line = raw.split('//', 1)[0]
        for m in re.finditer(r'namespace\s+(\w+)\s*\{|node\s+(\w+)\s*:[^{]*\{|attr\s+(crate|layer)\s*=\s*("?[\w-]+"?)\s*;|'
                             r'^\s*flow\s+\w+\s*:\s*([\w.]+)\s*->\s*([\w.]+)|(\{)|(\})', line):
            if m.group(1):
                ns.append((m.group(1), depth))
                depth += 1
            elif m.group(2):
                cur = ('.'.join(n for n, _ in ns + [(m.group(2), 0)]), depth)
                nodes.setdefault(cur[0], [None, None])
                depth += 1
            elif m.group(3) and cur:
                v = m.group(4).strip('"')
                nodes[cur[0]][0 if m.group(3) == 'crate' else 1] = v if m.group(3) == 'crate' else int(v)
            elif m.group(5):
                flows.append((m.group(5), m.group(6)))
            elif m.group(7):
                depth += 1
            elif m.group(8):
                depth -= 1
                if cur and depth == cur[1]:
                    cur = None
                if ns and depth == ns[-1][1]:
                    ns.pop()
    return {k: tuple(v) for k, v in nodes.items() if v[0]}, flows


def check_model(g, edges, layers, text):
    """The model's crate nodes, layers and flows against the fence (the --model check)."""
    found = []
    nodes, flows = parse_model(text)
    crate_of = {}
    for ref, (crate, layer) in sorted(nodes.items()):
        if crate not in g.by_name:
            found.append('model_node_unknown %s (%s)' % (crate, ref))
            continue
        if crate in crate_of.values():
            found.append('model_node_duplicate %s (%s)' % (crate, ref))
        crate_of[ref] = crate
        if layers is not None and layer != layers[crate]:
            found.append('model_layer %s: %s != %d' % (crate, layer, layers[crate]))
    have = set()
    for a, b in flows:
        if a in crate_of and b in crate_of:
            have.add((crate_of[a], crate_of[b]))
            if crate_of[b] == crate_of[a] or crate_of[a] not in edges.get(crate_of[b], ()):
                found.append('model_edge_unlisted %s -> %s' % (crate_of[b], crate_of[a]))
    present = set(crate_of.values())
    for c in sorted(present):
        for d in sorted(edges.get(c, ())):
            if d in present and (d, c) not in have:
                found.append('model_edge_missing %s -> %s' % (c, d))
    return found


def cargo_metadata():
    """Run cargo metadata at the repository root."""
    p = subprocess.run(['cargo', 'metadata', '--format-version', '1', '--no-deps'], cwd=REPO,
                       capture_output=True, text=True, encoding='utf-8')
    if p.returncode != 0:
        raise ValueError('cargo_metadata rc=%d: %s' % (p.returncode, p.stderr.strip()[-400:]))
    return json.loads(p.stdout)


def read_text(path):
    """The UTF-8 text of a file."""
    with open(path, encoding='utf-8') as f:
        return f.read()


def read_metadata(path):
    """Cargo metadata from a saved JSON file, or from cargo when path is None."""
    return json.loads(read_text(path)) if path else cargo_metadata()


def load(spec_dir):
    """Read and judge both fences; return (graph, edges, layers, findings). Raise ValueError when unreadable."""
    gpath, glines = one_fence(spec_dir, 'crate-graph')
    lpath, llines = one_fence(spec_dir, 'crate-layers')
    g = parse_graph(glines)
    edges = expand(g)
    layers = derive_layers(g, edges)
    where = os.path.relpath(lpath, spec_dir)
    want = print_layers(g, layers) if layers is not None else None
    got = [l.rstrip() for l in llines if l.strip()]
    differs = ['layers_fence_differs %s: want %s' % (where, ' | '.join(want))] if want not in (None, got) else []
    return g, edges, layers, list(g.errors) + differs + check_rules(g)


def _arg(argv, flag, default=None):
    """Value of `flag` in argv or default."""
    return argv[argv.index(flag) + 1] if flag in argv else default


# frob:tests tools/tests/test_layer_lint.py::Cli.test_clean_fixture
def main(argv):
    """Run the lint; see the module doc."""
    if '-h' in argv or '--help' in argv:
        LOG.info(__doc__)
        return 0
    spec = _arg(argv, '--spec', os.path.join(REPO, 'docs', 'spec'))
    try:
        g, edges, layers, found = load(spec)
        if '--print' in argv:
            if layers is None or g.errors:
                raise ValueError('; '.join(g.errors))
            for line in print_layers(g, layers):
                LOG.info(line)
            return 0
        meta = None if '--no-cargo' in argv else read_metadata(_arg(argv, '--metadata'))
        more, planned = check_metadata(g, edges, meta) if meta is not None else ([], [])
        model = _arg(argv, '--model')
        found += more + (check_model(g, edges, layers, read_text(model)) if model else [])
    except (ValueError, OSError) as e:
        LOG.info('error %s', e)
        LOG.info('SUMMARY {"unreadable": 1}')
        return 2
    for f in found:
        LOG.info(f)
    if planned:
        LOG.info('planned (no workspace package yet, not an error): %s', ' '.join(planned))
    summary = {}
    for f in found:
        k = f.split(' ', 1)[0]
        summary[k] = summary.get(k, 0) + 1
    LOG.info('SUMMARY %s', json.dumps(summary, sort_keys=True))
    return 1 if found else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
