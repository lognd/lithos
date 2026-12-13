import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from _fixture import write, run  # noqa: E402
import verify_links as V  # noqa: E402

UC = '''grimble = "2";
part of m;

system p;

/// `lithos check`: the join.
step dev.runs : { ok, stale };

step system.writes;

scenario s1 realizes dev.go {
  dev.runs => {
    ok    => system.writes
       -> end ok;
    stale => end err(derive);
  }
  verified_by "conformance/lithos/full/expect.toml" for dev.runs.ok;
  // planned: T19 not written
  verified_by "crates/a/tests/t.rs::later" for dev.runs.stale;
}
'''


def repo(files):
    d = tempfile.mkdtemp(prefix='vlfx_')
    base = {
        'conformance/lithos/full/expect.toml': 'schema = 1\nkind = "diagnostic"\n',
        'conformance/lithos/stubby/expect.toml': 'schema = 1\nstatus = "stub"\n',
        'crates/a/tests/t.rs': '#[test]\n#[ignore]\nfn real() {}\n\nfn helper() {}\n',
        'crates/a/src/lib.rs': 'pub fn thing() {}\n',
        'docs/s.md': '# Top\n\n## Sec one\n',
    }
    base.update(files)
    for k, v in base.items():
        write(d, k, v)
    return d


class VerifyLinks(unittest.TestCase):
    def test_classify(self):
        d = repo({})
        self.assertEqual(V.classify(d, 'crates/a/tests/t.rs::real')[0], 'test')
        self.assertEqual(V.classify(d, 'crates/a/tests/t.rs::helper')[0], 'file')
        self.assertEqual(V.classify(d, 'crates/a/tests/t.rs::gone')[0], 'missing')
        self.assertEqual(V.classify(d, 'crates/a/tests/none.rs::x')[0], 'missing')
        self.assertEqual(V.classify(d, 'conformance/lithos/full/expect.toml')[0], 'case')
        self.assertEqual(V.classify(d, 'conformance/lithos/full')[0], 'case')
        self.assertEqual(V.classify(d, 'conformance/lithos/stubby/expect.toml')[0], 'stub')
        self.assertEqual(V.classify(d, 'docs/s.md')[0], 'file')

    def test_ref(self):
        d = repo({})
        self.assertEqual(V.check_ref(d, 'docs/s.md#sec-one'), '')
        self.assertIn('no anchor', V.check_ref(d, 'docs/s.md#sec-two'))
        self.assertEqual(V.check_ref(d, 'crates/a/src/lib.rs::thing'), '')
        self.assertIn('no symbol', V.check_ref(d, 'crates/a/src/lib.rs::other'))
        self.assertIn('no file', V.check_ref(d, 'docs/x.md'))

    def test_arms(self):
        d = repo({'design/usecases/x.grmb': UC})
        rc, out = run('verify_links.py', d)
        self.assertEqual(rc, 0, out)
        self.assertIn('selectors 2 resolving 1 (test 0 case 1) planned 1 (stub 0 missing 1)', out)
        bad = UC.replace('  verified_by "conformance/lithos/full/expect.toml" for dev.runs.ok;\n', '')
        d = repo({'design/usecases/x.grmb': bad})
        rc, out = run('verify_links.py', d)
        self.assertEqual(rc, 1)
        self.assertIn('arm_unverified s1: dev.runs.ok', out)

    def test_markers(self):
        unmarked = UC.replace('  // planned: T19 not written\n', '')
        rc, out = run('verify_links.py', repo({'design/usecases/x.grmb': unmarked}))
        self.assertEqual(rc, 1)
        self.assertIn('unresolved_unmarked', out)
        stale = UC.replace('verified_by "conformance/lithos/full/expect.toml" for dev.runs.ok;',
                           '// planned: x\n  verified_by "conformance/lithos/full/expect.toml" for dev.runs.ok;')
        rc, out = run('verify_links.py', repo({'design/usecases/x.grmb': stale}))
        self.assertIn('stale_marker', out)
        stub = UC.replace('"crates/a/tests/t.rs::later"', '"conformance/lithos/stubby/expect.toml"')
        rc, out = run('verify_links.py', repo({'design/usecases/x.grmb': stub}))
        self.assertEqual(rc, 0, out)
        self.assertIn('(stub 1 missing 0)', out)
        unmarked_stub = stub.replace('  // planned: T19 not written\n', '')
        rc, out = run('verify_links.py', repo({'design/usecases/x.grmb': unmarked_stub}))
        self.assertEqual(rc, 1)
        manual = UC.replace('verified_by "conformance/lithos/full/expect.toml" for dev.runs.ok;',
                            'verified_by manual because="looked at it";')
        rc, out = run('verify_links.py', repo({'design/usecases/x.grmb': manual}))
        self.assertIn(' manual ', out)

    def test_verbs(self):
        cov = V.verb_coverage({'dev.runs': '`lithos check --readonly`: x', 'system.x': '`lithos fmt`'})
        self.assertEqual(cov['lithos check'], ['dev.runs'])
        self.assertEqual(cov['lithos check --readonly'], ['dev.runs'])
        self.assertEqual(cov['lithos fmt'], [])
        self.assertEqual(cov['lithos check --release'], [])

    def test_cli(self):
        rc, out = run('verify_links.py', repo({'design/usecases/x.grmb': UC}), '--verbs', '--list')
        self.assertEqual(rc, 0, out)
        self.assertIn('verbs %d covered 1' % len(V.CORE_VERBS), out)
        self.assertIn('[planned: T19 not written]', out)
        self.assertIn('SUMMARY {"verbs_uncovered":', out)


if __name__ == '__main__':
    unittest.main()
