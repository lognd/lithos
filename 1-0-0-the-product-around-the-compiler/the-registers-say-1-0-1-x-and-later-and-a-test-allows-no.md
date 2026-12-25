+++
id = "01MAP554ZD1PEW8ZE6XPP6F2T8"
title = "The registers say 1.0, 1.x and later, and a test allows no other word for a tier"
type = "chore"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:22Z"
updated = "2026-12-25T08:30:22Z"
idempotency_key = "plan-1-0-D-281"
aliases = ["plan D-281"]
labels = ["1.0", "area-d", "creates:tools/respell_tiers.py"]
scope = ["docs/spec/CODES.md", "docs/spec/lithos/registry/keywords.tsv", "conformance/**", "crates/regolith/regolith-diag/**", "tools/codes_lint.py", "tools/tests/test_codes_lint.py", "tools/respell_tiers.py"]

[[acceptance]]
text = "A script turns `v0` into `1.0`, `v0.5` into `1.x` and `v1` into `later` in CODES.md, keywords.tsv, the expect.toml files and the crates, with the verdicts of the nine areas as its input. The commit has the counts before and after, and CI refuses the old words."
bound = false
+++

Part of: 1.0 is frozen, tagged and can be trusted by the releases after it.

Rules: 1.0/00_scope.md 1.

Red test: tools/tests/test_codes_lint.py::test_the_old_tier_words_are_refused.

The verdicts stand in plan/area_*/CODES_1_0.tsv. The old pages stay as they are: history. Do it when no other ticket on codes is open.
