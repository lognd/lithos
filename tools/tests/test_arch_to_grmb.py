"""Tests of tools/arch_to_grmb.py: the bootstrap of the authored code model (N14-L311) reads the 14.2.2 fence."""
import os
import re
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _fixture import run, write  # noqa: E402
from test_layer_lint import GRAPH, LAYERS, spec_tree  # noqa: E402
import arch_to_grmb  # noqa: E402  (tools/ is on sys.path through test_layer_lint)

CRATES_MD = """# 14.1

| Crate | Responsibility | IC | Task | Ships |
|---|---|---|---|---|
| `regolith-num` | exact numbers | IC-NUM | T01 | 0.1 |
| `regolith-units` | the unit table | IC-UNITS | T02 | 0.1 |
| `regolith-hash` | SHA-256 | IC-HASH | T04 | 0.1 |
| `lithos-protocol` | records | IC-RECORDS, IC-PRODUCER | T16 | 0.1 |

| Product | Binary crate | Internal crates (in build order) | Spec | Tasks |
|---|---|---|---|---|
| quartzite | `qz` (`check`) | `quartzite-front` | [q](q.md) | T21 |
"""

ICS_MD = """# 14.4

### Kernel contracts (index)

| IC | Block | Crate | Task | Cases |
|---|---|---|---|---|
| IC-NUM | [4.10](../04/4_10.md#ic-num-regolith-num) | `regolith-num` | T01 | x |
| IC-UNITS | same block | `regolith-units` | T02 | x |
"""


LAYERS_HASH_ON_UNITS = '''\
L0  regolith-num  regolith-diag  lithos-protocol
L1  regolith-units
L2  regolith-hash  sim
L3  regolith-store
L4  lithos-io
L5  quartzite  cuprite  lithos-cli
'''


def fixture(graph=GRAPH, layers=LAYERS):
    spec = spec_tree(graph=graph, layers=layers, extra={'lithos/14_implementation_plan/14_1_repo_and_crates.md': CRATES_MD,
                                         'lithos/14_implementation_plan/14_4_interface_contracts.md': ICS_MD})
    root = tempfile.mkdtemp(prefix='a2g_root_')
    for rel in ('regolith/regolith-num', 'regolith/regolith-units', 'regolith/regolith-hash',
                'lithos/lithos-protocol', 'quartzite/qz', 'quartzite/quartzite-front'):
        write(root, 'crates/%s/src/lib.rs' % rel, '//! x\n')
    out = os.path.join(root, 'model.grmb')
    return spec, root, out


def gen(spec, root, out, *extra):
    return run('arch_to_grmb.py', '--spec', spec, '--root', root, '--out', out, '--no-fmt', *extra)


def read(p):
    with open(p, encoding='ascii') as f:
        return f.read()


def flows(text):
    return set(re.findall(r'^flow \w+ : ([\w.]+) -> ([\w.]+)', text, re.M))


class Generate(unittest.TestCase):
    def test_nodes_and_flows_follow_the_fence(self):
        spec, root, out = fixture()
        rc, log = gen(spec, root, out)
        self.assertEqual(rc, 0, log)
        t = read(out)
        self.assertEqual(flows(t), {('regolith.num', 'regolith.units'), ('regolith.num', 'regolith.hash'),
                                    ('regolith.num', 'quartzite.quartzite'), ('regolith.units', 'quartzite.quartzite'),
                                    ('regolith.hash', 'quartzite.quartzite'),
                                    ('lithos.protocol', 'quartzite.quartzite')})
        self.assertIn('attr crate = "quartzite";', t)
        self.assertIn('owns "crates/quartzite/quartzite-*/**";', t)
        self.assertIn('owns "crates/quartzite/qz/**";', t)
        # absent records are deferred, not bound
        self.assertNotIn('node store', t)
        self.assertIn('Deferred records (no directory yet)', t)
        self.assertIn('regolith-store', t)

    def test_fence_edit_changes_the_model(self):
        spec, root, out = fixture(GRAPH.replace('crate regolith-hash  regolith : regolith-num',
                                                'crate regolith-hash  regolith : regolith-num regolith-units'),
                                  LAYERS_HASH_ON_UNITS)
        rc, log = gen(spec, root, out)
        self.assertEqual(rc, 0, log)
        self.assertIn(('regolith.units', 'regolith.hash'), flows(read(out)))

    def test_layers_are_derived(self):
        spec, root, out = fixture()
        gen(spec, root, out)
        t = read(out)
        self.assertRegex(t, r'attr crate = "regolith-hash";\s+attr layer = 1;')
        self.assertRegex(t, r'attr crate = "quartzite";\s+attr layer = 4;')

    def test_claims_never_forbid_a_fence_edge(self):
        spec, root, out = fixture()
        gen(spec, root, out)
        t = read(out)
        claims = set(re.findall(r'noflow ([\w.]+) -> ([\w.]+);', t))
        self.assertIn(('regolith.units', 'regolith.hash'), claims)  # same layer, unlisted
        self.assertIn(('lithos.protocol', 'regolith.num'), claims)  # same layer L0
        # quartzite -> num is covered by units -> num (units reaches quartzite), so no own claim
        self.assertNotIn(('quartzite.quartzite', 'regolith.num'), claims)
        self.assertFalse(claims & flows(t))

    def test_contracts_from_tables_and_shapes(self):
        spec, root, out = fixture()
        gen(spec, root, out)
        t = read(out)
        self.assertIn('contract ic_num {', t)
        self.assertIn('shape "crates/regolith/regolith-num/src/exact.rs::Exact";', t)
        self.assertIn('04/4_10.md#ic-num-regolith-num', t)  # kernel IC points at its 4.10 block
        self.assertIn('4_10.md#ic-num-regolith-num";', t.split('contract ic_units')[1])  # "same block"
        self.assertNotIn('contract ic_producer', t)  # no shape: deferred
        self.assertIn('IC-PRODUCER', t)
        self.assertIn('/// regolith-num: exact numbers', t)

    def test_model_passes_layer_lint(self):
        spec, root, out = fixture()
        gen(spec, root, out)
        rc, log = run('layer_lint.py', '--spec', spec, '--no-cargo', '--model', out)
        self.assertEqual(rc, 0, log)

    def test_check_mode(self):
        spec, root, out = fixture()
        gen(spec, root, out)
        rc, log = gen(spec, root, out, '--check')
        self.assertEqual(rc, 0, log)
        with open(out, 'a', encoding='ascii') as f:
            f.write('// hand edit\n')
        rc, log = gen(spec, root, out, '--check')
        self.assertEqual(rc, 1, log)
        self.assertIn('differs', log)

    def test_authored_model_is_not_overwritten(self):
        spec, root, out = fixture()
        gen(spec, root, out)
        with open(out, 'a', encoding='ascii') as f:
            f.write('// hand edit\n')
        rc, log = gen(spec, root, out)
        self.assertEqual(rc, 2, log)
        self.assertIn('authored', log)
        self.assertIn('// hand edit', read(out))
        rc, log = gen(spec, root, out, '--force')
        self.assertEqual(rc, 0, log)
        self.assertNotIn('// hand edit', read(out))
        self.assertIn('Authored (decision N14-L311', read(out))

    def test_bad_fence_refuses(self):
        spec, root, out = fixture(GRAPH + 'crate broken x : missing-dep\n')
        rc, log = gen(spec, root, out)
        self.assertEqual(rc, 2, log)
        self.assertIn('dep_unmatched', log)
        self.assertFalse(os.path.exists(out))


class InProcess(unittest.TestCase):
    def test_generate(self):
        spec, root, _ = fixture()
        text, n_nodes, n_flows, n_contracts = arch_to_grmb.generate(spec, root)
        self.assertEqual((n_nodes, n_flows, n_contracts), (5, 6, 4))
        self.assertIn(('regolith.num', 'regolith.units'), flows(text))

    def test_helpers(self):
        self.assertEqual(arch_to_grmb.primary_ics('IC-PROFILE (elementary part), IC-CHECK'), ['IC-CHECK'])
        self.assertEqual(arch_to_grmb.primary_ics('IC-RECORDS-SCHEMA'), ['IC-RECORDS-SCHEMA'])
        nodes = ['a', 'b', 'c']
        got = arch_to_grmb.claims(nodes, {'a': 0, 'b': 1, 'c': 1}, {'a': {'b', 'c'}, 'b': set(), 'c': set()})
        self.assertEqual(sorted(got), [('b', 'a'), ('b', 'c'), ('c', 'a'), ('c', 'b')])
        spec, _, _ = fixture()
        crates = arch_to_grmb.find_file(spec, '14_1_repo_and_crates.md')
        self.assertEqual(arch_to_grmb.crate_rows(crates)['quartzite']['task'], 'T21')
        self.assertEqual(len(arch_to_grmb.read_tables(crates)), 2)
        ics = arch_to_grmb.ic_rows(arch_to_grmb.find_file(spec, '14_4_interface_contracts.md'), spec)
        self.assertEqual(ics['IC-UNITS']['task'], 'T02')

    @unittest.skipUnless(shutil.which('grimble'), 'no grimble')
    def test_fmt_is_idempotent(self):
        spec, root, _ = fixture()
        text = arch_to_grmb.fmt(arch_to_grmb.generate(spec, root)[0])
        self.assertEqual(arch_to_grmb.fmt(text), text)
        self.assertEqual(len(flows(text)), 6)


if __name__ == '__main__':
    unittest.main()
