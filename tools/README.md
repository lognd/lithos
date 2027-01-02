# tools/ -- spec gate scripts
Status: current

Repository tooling of lithos 14.1.1: Python standard library only, run as `python3 -I` (on
Windows `python3` can be the Store alias stub; use `python -I`, 3.11 or later for `tomllib`).
Latest findings: [REPORT.md](REPORT.md).

The scripts in the table are rebuilds written before the original gate scripts (not in this
repository) were found; a count here is this tool's count, not the old gate's. The original
strict grammar gate is imported under
[grammar/](grammar/README.md).

| Script | Checks | Spec |
|---|---|---|
| `gates.py <spec> [--conformance DIR] [--baseline N]` | runs every gate below, one `name rc=N` line each | -- |
| `codes_lint.py <spec> [--baseline N]` | R1: every cited code is registered in CODES.md; bare cites (no slug) counted; slug mismatches; registry well-formedness (duplicates, sections, Contents counts, case paths, defining section mentions the code) | CODES.md Rules, lithos 4.11 |
| `codes_index.py check\|tsv\|explain <spec> ..` | regenerates the CODES.md Contents and tables from its rows and diffs; writes a registry TSV (with `--conformance`, a case-status column); `explain <code>` | lithos 11.11 Coverage |
| `link_check.py <spec>` | relative links resolve: file, directory, `#anchor` (GitHub heading slugs and `<a id>`) | -- |
| `ascii_check.py <spec>` | non-ASCII bytes, em and en dashes, control bytes, unclosed fences, invalid UTF-8 | repository ASCII rule |
| `keywords_check.py <spec>` | keywords.tsv schema; every hand-table word of keywords.md registered; the generated block of keywords.md equals this generator's output | grammar.ebnf.md, Specification checks |
| `reference_grammar.py <spec>` | every example of the pages `<product>/1.0/` is accepted by the closed grammar of `quartzite/1.0/02_grammar.md`; the gate in [grammar/](grammar/README.md) reads the other pages | quartzite 1.0, page 02 |
| `reference_checks.py <spec> [--page P] [--jobs N]` | runs the programs of the pages of 1.0 as `<product>/1.0/ref/checks.tsv` says: vectors, wrong versions, a random attack with a fixed seed. It takes minutes, so `gates.py` leaves it out; the CI job `reference` and `preland.sh --full` run it | quartzite 1.0 |
| `reference_texts.py <spec> [CODE ..]` | what a crate still prints in an older form (`<product>/1.0/TEXTS.tsv`); with codes: moves their texts into CODES.md and the table of the product, for the change that teaches the crate the new places | quartzite 1.0, 4.11 |
| `conformance_lint.py <spec> <conformance> [--allow-missing]` | every active code has a case; case names, directory rules, `expect.toml` schema 1 keys and shapes, `at` positions inside the refuse file, stubs, differential and defect cases; full / stub / missing per code letter | lithos 11.11, 14.1.7 |

`preland.sh [--fast|--full]` (this directory) runs every CI step locally in CI order, fail closed; see [docs/build.md](../docs/build.md). `tests/preland_red.sh` is its fail-closed check (run by hand).

Every script prints a final `SUMMARY {..}` line (`{}` = pass) and exits 1 on failure. `--list`
prints the individual findings where a script has more than it shows by default.

Tests (fixtures are built in temp directories; nothing reads docs/spec):

```
python -I -m unittest discover -s tools/tests -t tools/tests
```

Strict PEG grammar gate: [grammar/](grammar/README.md) (`check_grammar.py`, `peg.py`,
`cst_checks.py`, `step6.py`, `check_keywords.py`, `gen_keywords*.py`), imported from the research
tree with a Windows stack-size patch and a `--corpus` mode; it loads the `peg` fence of
[grammar.ebnf.md](../docs/spec/lithos/03_syntax/grammar.ebnf.md) (127 rules, closed). Latest findings:
[docs/spec_review/QCF4TWP/](../docs/spec_review/QCF4TWP/).
