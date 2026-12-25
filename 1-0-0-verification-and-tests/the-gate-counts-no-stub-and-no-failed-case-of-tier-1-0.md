+++
id = "01MAP56616YQE5ZF5J0P51C0R8"
title = "The gate counts no stub and no failed case of tier 1.0"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:56Z"
updated = "2026-12-25T08:30:56Z"
idempotency_key = "plan-1-0-V-099"
aliases = ["plan V-099"]
labels = ["1.0", "area-v"]
scope = ["crates/lithos/lithos-conformance/src/main.rs", "crates/lithos/lithos-conformance/tests/runner.rs", ".github/workflows/ci.yml"]

[[links]]
kind = "blocked-by"
target = "01MAP50190B0Z6WFAN4B44KND3"

[[links]]
kind = "blocked-by"
target = "01MAP55DQ36SXESA8ZS85QQJPJ"

[[acceptance]]
text = "`lithos-conformance score --complete 1.0` ends with exit 0, and with exit 1 as soon as one case of tier 1.0 is made a stub or one of its sides fails. The release workflow runs it (X1)."
bound = false
+++

Part of: Every case of the corpus runs and is scored.

Rules: lithos 11.11; lithos 14.6.

Red test: lithos-conformance::score::a_stub_of_tier_one_fails_the_gate.

A code of tier 1.0 with no directory at all has to fail too: go from the registry to the cases, not from the directories.
