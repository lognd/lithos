"""Tests of tools/layer_lint.py (lithos 14.2.1-14.2.3, R-a/b/d/e) on fixture spec trees."""
import json
import os
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _fixture import TOOLS, run, write  # noqa: E402

sys.path.insert(0, TOOLS)
import layer_lint  # noqa: E402

GRAPH = """\
# comment line
crate regolith-num   regolith : -
crate regolith-diag  regolith : -
crate lithos-protocol lithos  : -
crate regolith-units regolith : regolith-num regolith-diag   # trailing comment
crate regolith-hash  regolith : regolith-num
crate regolith-store regolith : regolith-hash regolith-diag
crate lithos-io      lithos   : regolith-hash regolith-store regolith-diag
group sim            sim      = lithos-sim lithos-sim-* : regolith-units lithos-protocol
group quartzite      quartzite = qz quartzite-* : regolith-* lithos-protocol lithos-io
group cuprite        cuprite  = cup cuprite-* : regolith-* lithos-protocol lithos-io
crate lithos-cli     lithos   : regolith-diag lithos-io lithos-protocol
"""

LAYERS = """\
L0  regolith-num  regolith-diag  lithos-protocol
L1  regolith-units  regolith-hash
L2  regolith-store  sim
L3  lithos-io
L4  quartzite  cuprite  lithos-cli
"""


def spec_tree(graph=GRAPH, layers=LAYERS, extra=None):
    d = tempfile.mkdtemp(prefix='llfx_')
    write(d, 'lithos/14/14_2.md', '# 14.2\n\n```crate-layers\n' + layers + '```\n\nText.\n\n```crate-graph\n'
          + graph + '```\n')
    for k, v in (extra or {}).items():
        write(d, k, v)
    return d


def pkg(name, area, deps=(), root='/ws'):
    return {'name': name, 'manifest_path': '%s/crates/%s/%s/Cargo.toml' % (root, area, name),
            'dependencies': [{'name': n, 'kind': k} for n, k in deps]}


def metadata(pkgs, root='/ws'):
    return {'workspace_root': root, 'packages': pkgs}


def clean_meta():
    return metadata([
        pkg('regolith-num', 'regolith'),
        pkg('regolith-diag', 'regolith', [('serde', None)]),
        pkg('regolith-units', 'regolith', [('regolith-num', None), ('regolith-diag', 'build')]),
        pkg('regolith-hash', 'regolith', [('regolith-num', None), ('regolith-units', 'dev')]),
        pkg('lithos-protocol', 'lithos'),
        pkg('lithos-sim', 'sim', [('regolith-units', None)]),
        pkg('qz', 'quartzite', [('quartzite-front', None), ('regolith-store', None)]),
        pkg('quartzite-front', 'quartzite', [('regolith-units', None)]),
    ])


def meta_file(meta):
    fd, p = tempfile.mkstemp(suffix='.json', prefix='llmeta_')
    with os.fdopen(fd, 'w', encoding='utf-8') as f:
        json.dump(meta, f)
    return p


def lint(spec, meta=None, *args):
    a = ['--spec', spec]
    a += ['--metadata', meta_file(meta)] if meta is not None else ['--no-cargo']
    return run('layer_lint.py', *(a + list(args)))


MODEL_OK = """\
grimble = "2";
module m;
namespace regolith {
  node num : trusted { kind component; attr crate = "regolith-num"; attr layer = 0; }
  node units : trusted {
    kind component;
    attr crate = "regolith-units";
    attr layer = 1;
  }
  node hash : trusted { kind component; attr crate = "regolith-hash"; attr layer = 1; }
}
node repo_support : trusted { kind component; }
flow regolith_num_to_regolith_units : regolith.num -> regolith.units { label Internal; }
flow regolith_num_to_regolith_hash : regolith.num -> regolith.hash { label Internal; }
"""


class Parse(unittest.TestCase):
    def test_graph_records_and_expansion(self):
        g = layer_lint.parse_graph(GRAPH.splitlines())
        self.assertEqual(g.errors, [])
        self.assertEqual([r.name for r in g.records][:3], ['regolith-num', 'regolith-diag', 'lithos-protocol'])
        sim = g.by_name['sim']
        self.assertEqual((sim.kind, sim.area, sim.members), ('group', 'sim', ['lithos-sim', 'lithos-sim-*']))
        e = layer_lint.expand(g)
        # regolith-* expands over crate records only, never to the record itself
        self.assertEqual(e['quartzite'], {'regolith-num', 'regolith-diag', 'regolith-units', 'regolith-hash',
                                          'regolith-store', 'lithos-protocol', 'lithos-io'})
        self.assertEqual(e['regolith-num'], set())

    def test_derived_layers_print_the_fence(self):
        g = layer_lint.parse_graph(GRAPH.splitlines())
        layers = layer_lint.derive_layers(g, layer_lint.expand(g))
        self.assertEqual(layers['lithos-io'], 3)
        self.assertEqual(layer_lint.print_layers(g, layers), LAYERS.splitlines())

    def test_bad_records(self):
        g = layer_lint.parse_graph(['crate a x : -', 'crate a x : -', 'crate b x : nope-*', 'junk line',
                                    'crate c x : c'])
        layer_lint.expand(g)
        txt = '\n'.join(g.errors)
        self.assertIn('name_duplicate a', txt)
        self.assertIn('dep_unmatched b: nope-*', txt)
        self.assertIn('record_malformed', txt)
        self.assertIn('dep_unmatched c: c', txt)  # never expands to the record itself

    def test_cycle(self):
        g = layer_lint.parse_graph(['crate a x : b', 'crate b x : a'])
        e = layer_lint.expand(g)
        self.assertIsNone(layer_lint.derive_layers(g, e))
        self.assertTrue(any(m.startswith('graph_cycle') for m in g.errors), g.errors)


class Cli(unittest.TestCase):
    def test_clean_fixture(self):
        rc, out = lint(spec_tree(), clean_meta())
        self.assertEqual(rc, 0, out)
        self.assertIn('SUMMARY {}', out)
        self.assertIn('planned', out)  # regolith-store, lithos-io, cuprite, lithos-cli have no package

    def test_print(self):
        rc, out = run('layer_lint.py', '--spec', spec_tree(), '--print')
        self.assertEqual(rc, 0, out)
        self.assertEqual(out.splitlines(), LAYERS.splitlines())

    def test_layers_fence_differs(self):
        rc, out = lint(spec_tree(layers=LAYERS.replace('L3  lithos-io', 'L2  lithos-io')))
        self.assertEqual(rc, 1, out)
        self.assertIn('layers_fence_differs', out)

    def test_unlisted_edge(self):
        m = clean_meta()
        m['packages'][3]['dependencies'].append({'name': 'regolith-diag', 'kind': None})
        rc, out = lint(spec_tree(), m)
        self.assertEqual(rc, 1, out)
        self.assertIn('unlisted_edge regolith-hash -> regolith-diag', out)

    def test_dev_dependency_rule(self):
        m = clean_meta()  # regolith-hash dev-depends on regolith-units: allowed (units does not need hash)
        m['packages'][0]['dependencies'].append({'name': 'regolith-units', 'kind': 'dev'})
        rc, out = lint(spec_tree(), m)
        self.assertEqual(rc, 1, out)
        self.assertIn('dev_edge_cycle regolith-num -> regolith-units', out)
        self.assertNotIn('regolith-hash -> regolith-units', out)

    def test_intra_group_edge_is_allowed(self):
        rc, out = lint(spec_tree(), clean_meta())
        self.assertNotIn('qz -> quartzite-front', out)

    def test_unowned_ambiguous_and_wrong_dir(self):
        m = clean_meta()
        m['packages'].append(pkg('stray', 'regolith'))
        m['packages'][0]['manifest_path'] = '/ws/crates/lithos/regolith-num/Cargo.toml'
        g = GRAPH + 'group extra quartzite = quartzite-f* : -\n'
        rc, out = lint(spec_tree(graph=g, layers=LAYERS.replace('L0  regolith-num  regolith-diag  lithos-protocol',
                                                                'L0  regolith-num  regolith-diag  lithos-protocol  extra')), m)
        self.assertEqual(rc, 1, out)
        self.assertIn('package_unowned stray', out)
        self.assertIn('package_ambiguous quartzite-front', out)
        self.assertIn('manifest_dir regolith-num', out)

    def test_rules_b_d_e(self):
        g = GRAPH.replace('crate regolith-store regolith : regolith-hash regolith-diag',
                          'crate regolith-store regolith : regolith-hash regolith-diag lithos-io')
        g = g.replace('= cup cuprite-* : regolith-*', '= cup cuprite-* : quartzite regolith-*')
        g = g.replace('regolith-units lithos-protocol\n', 'regolith-units lithos-protocol lithos-cli\n', 1)
        rc, out = lint(spec_tree(graph=g))
        self.assertEqual(rc, 1, out)
        self.assertIn('rule_r_d regolith-store: lithos-io', out)
        self.assertIn('rule_r_b cuprite: quartzite', out)
        self.assertIn('rule_r_e sim: lithos-cli', out)

    def test_two_graph_fences(self):
        d = spec_tree(extra={'other.md': '```crate-graph\ncrate a x : -\n```\n'})
        rc, out = lint(d)
        self.assertEqual(rc, 2, out)
        self.assertIn('fence_count crate-graph 2', out)


class Model(unittest.TestCase):
    def model(self, text):
        fd, p = tempfile.mkstemp(suffix='.grmb', prefix='llmodel_')
        with os.fdopen(fd, 'w', encoding='utf-8') as f:
            f.write(text)
        return p

    def test_model_matches(self):
        rc, out = lint(spec_tree(), None, '--model', self.model(MODEL_OK))
        self.assertEqual(rc, 0, out)

    def test_model_extra_missing_and_layer(self):
        bad = MODEL_OK.replace('flow regolith_num_to_regolith_hash : regolith.num -> regolith.hash',
                               'flow regolith_units_to_regolith_hash : regolith.units -> regolith.hash')
        bad = bad.replace('attr crate = "regolith-hash"; attr layer = 1;', 'attr crate = "regolith-hash"; attr layer = 4;')
        rc, out = lint(spec_tree(), None, '--model', self.model(bad))
        self.assertEqual(rc, 1, out)
        # edges read dependent -> dependency, as in the fence and the cargo findings
        self.assertIn('model_edge_unlisted regolith-hash -> regolith-units', out)
        self.assertIn('model_edge_missing regolith-hash -> regolith-num', out)
        self.assertIn('model_layer regolith-hash: 4 != 1', out)

    def test_model_unknown_crate(self):
        bad = MODEL_OK.replace('"regolith-num"', '"regolith-nope"')
        rc, out = lint(spec_tree(), None, '--model', self.model(bad))
        self.assertEqual(rc, 1, out)
        self.assertIn('model_node_unknown regolith-nope', out)


class InProcess(unittest.TestCase):
    def test_load_and_checks(self):
        g, edges, layers, found = layer_lint.load(spec_tree())
        self.assertEqual(found, [])
        self.assertEqual(layer_lint.check_rules(g), [])
        self.assertEqual(layer_lint.owner(g, 'qz'), ['quartzite'])
        self.assertEqual(layer_lint.owner(g, 'regolith-num'), ['regolith-num'])
        meta = layer_lint.read_metadata(meta_file(clean_meta()))
        more, planned = layer_lint.check_metadata(g, edges, meta)
        self.assertEqual(more, [])
        self.assertIn('cuprite', planned)
        nodes, flows = layer_lint.parse_model(MODEL_OK)
        self.assertEqual(nodes['regolith.units'], ('regolith-units', 1))
        self.assertIn(('regolith.num', 'regolith.hash'), flows)
        self.assertEqual(layer_lint.check_model(g, edges, layers, MODEL_OK), [])


SPEC = os.path.join(os.path.dirname(TOOLS), 'docs', 'spec')


@unittest.skipUnless(os.path.isdir(SPEC), 'no docs/spec')
class RealSpec(unittest.TestCase):
    def test_spec_fences_are_consistent(self):
        rc, out = run('layer_lint.py', '--spec', SPEC, '--no-cargo')
        self.assertEqual(rc, 0, out)

    @unittest.skipUnless(shutil.which('cargo'), 'no cargo')
    def test_workspace_metadata(self):
        meta = layer_lint.cargo_metadata()
        names = {p['name'] for p in meta['packages']}
        self.assertIn('regolith-num', names)
        g, edges, _, _ = layer_lint.load(SPEC)
        self.assertEqual(layer_lint.check_metadata(g, edges, meta)[0], [])

    def test_planned_elem_edges(self):
        # regolith-elem (N14-L782): new L0-kernel crate; uncertain -> elem and profile -> elem are fenced edges,
        # elem -> structured or elem -> uncertain is refused.
        g, edges, _, _ = layer_lint.load(SPEC)
        pk = [pkg('regolith-num', 'regolith'),
              pkg('regolith-elem', 'regolith', [('regolith-num', None), ('toml', None)]),
              pkg('regolith-uncertain', 'regolith', [('regolith-elem', None)]),
              pkg('regolith-profile', 'regolith', [('regolith-elem', None)])]
        found, planned = layer_lint.check_metadata(g, edges, metadata(pk))
        self.assertEqual(found, [])
        self.assertNotIn('regolith-elem', planned)
        pk.append(pkg('regolith-structured', 'regolith'))
        pk[1] = pkg('regolith-elem', 'regolith', [('regolith-num', None), ('regolith-structured', None)])
        found, _ = layer_lint.check_metadata(g, edges, metadata(pk))
        self.assertTrue(any('unlisted_edge regolith-elem -> regolith-structured' in str(f) for f in found), found)


if __name__ == '__main__':
    unittest.main()
