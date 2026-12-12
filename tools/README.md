# tools/ -- spec gate scripts
Status: current

Repository tooling of lithos 14.1.1: Python standard library only, run as `python3 -I` (on this
Windows machine `python3` is the Store alias stub; use `python -I`, 3.11 or later for `tomllib`).
Latest findings: [REPORT.md](REPORT.md).

These are rebuilds: the handoff's original gate scripts (`_work/`) were not delivered, so a count
here is this tool's count, not the old gate's.

| Script | Checks | Spec |
|---|---|---|
| `gates.py <spec> [--conformance DIR] [--baseline N]` | runs every gate below, one `name rc=N` line each | handoff section 2 |
| `codes_lint.py <spec> [--baseline N]` | R1: every cited code is registered in CODES.md; bare cites (no slug) counted; slug mismatches; registry well-formedness (duplicates, sections, Contents counts, case paths, defining section mentions the code) | CODES.md Rules, lithos 4.11 |
| `codes_index.py check\|tsv\|explain <spec> ..` | regenerates the CODES.md Contents and tables from its rows and diffs; writes a registry TSV (with `--conformance`, a case-status column); `explain <code>` | lithos 11.11 Coverage |
| `link_check.py <spec>` | relative links resolve: file, directory, `#anchor` (GitHub heading slugs and `<a id>`) | -- |
| `ascii_check.py <spec>` | non-ASCII bytes, em and en dashes, control bytes, unclosed fences, invalid UTF-8 | the repo instructions rules |
| `keywords_check.py <spec>` | keywords.tsv schema; every hand-table word of keywords.md registered; the generated block of keywords.md equals this generator's output | grammar.ebnf.md, Specification checks |
| `conformance_lint.py <spec> <conformance> [--allow-missing]` | every active code has a case; case names, directory rules, `expect.toml` schema 1 keys and shapes, `at` positions inside the refuse file, stubs, differential and defect cases; full / stub / missing per code letter | lithos 11.11, 14.1.7 |

Every script prints a final `SUMMARY {..}` line (`{}` = pass) and exits 1 on failure. `--list`
prints the individual findings where a script has more than it shows by default.

Tests (fixtures are built in temp directories; nothing reads docs/spec):

```
python -I -m unittest discover -s tools/tests -t tools/tests
```

Not built: the strict PEG grammar gate (`tools/grammar/check_grammar.py`, `cst_checks.py`,
`step6.py`, `check_keywords.py`). Its grammar is the `peg` fence of
[grammar.ebnf.md](../docs/spec/lithos/03_syntax/grammar.ebnf.md) (126 rules, closed); it needs a
packrat PEG interpreter, per-product tables from keywords.tsv and units.tsv, the refusal second parse
with the 17 step-6 predicates, the CST checks, and a re-authored `baseline.tsv` and seed cases.
