+++
id = "01MAP4ZSGNR2MP4Y36S0VGYTPS"
title = "Parser and grammar page give one verdict on every text, and CI fails on a new difference"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:27Z"
updated = "2026-12-25T08:27:27Z"
idempotency_key = "plan-1-0-F-019"
aliases = ["plan F-019"]
labels = ["1.0", "area-f", "creates:crates/regolith/regolith-syntax/examples/verdicts.rs", "creates:tools/grammar/rs_differences.tsv"]
scope = ["tools/grammar/indep/rs_compare.py", "tools/grammar/indep/tests", ".github/workflows/ci.yml", "crates/regolith/regolith-syntax/examples/verdicts.rs", "tools/grammar/rs_differences.tsv"]

[[links]]
kind = "blocked-by"
target = "01MAP4YW5PVV8EKD1A3ZDXBZG7"

[[links]]
kind = "blocked-by"
target = "01MAP4ZKNWF6AAAD8P5R4W60V8"

[[acceptance]]
text = "CI runs both over every block of docs/spec, every case, every example and 20,000 copies of the examples with one token changed. It compares the verdict, and code and line where a text states them, and fails on a difference that rs_differences.tsv does not list."
bound = false
+++

Part of: The files of the six first programs are read by one parser, and a wrong form is refused where it stands.

Rules: grammar page, Specification checks and Refusals.

Red test: tools/grammar/indep/tests::test_rs_compare::no_new_difference.

Codes: R10201.

rs_compare.py exists; the probe program it needs is not in the tree. Its last run: 161 texts only the grammar refuses, 6 only the compiler. `return a<b>c;`, `if a<b>c { }` (accepted today) and `[]?u8` belong to the texts.
