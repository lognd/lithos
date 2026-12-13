# Quartzite conformance corpus

Status: current

Transcribed from `docs/spec/quartzite/` for lithos 11.11. Nothing here has been run: no
quartzite compiler exists yet.

- `<code>_<slug>/`: one case per code, `full` (refuse/, accept/, expect.toml, card.md) or `stub`
  (expect.toml, card.md); `tools/conformance_lint.py` prints the counts (lithos 11.11).
- `_pending/<code>_<slug>[__<q>]/`: full cases written to a recommendation that waits on an owner
  question in [open_questions.md](../../docs/notes/open_questions.md); not decided, skipped by the lint
  and the runner (a `_` directory), moved up once the question is ruled.
- `reports/g0a`, `g0b`, `g0c`: App G.0 report workspaces, without expected rows.
- `_examples/{valid,invalid}/` and `_examples/index.toml`: the spec's quartzite and qzp fences.
- [DEFECTS.md](DEFECTS.md): what cannot run as written.
