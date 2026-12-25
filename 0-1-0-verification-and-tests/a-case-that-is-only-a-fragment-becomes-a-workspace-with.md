+++
id = "01MAP4ZYS0BWTQJ2KS9G52AQMZ"
title = "A case that is only a fragment becomes a workspace with manifest, board and prelude"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:32Z"
updated = "2026-12-25T08:27:32Z"
idempotency_key = "plan-1-0-V-095"
aliases = ["plan V-095"]
labels = ["1.0", "area-v", "creates:crates/lithos/lithos-conformance/src/assemble.rs", "creates:crates/lithos/lithos-conformance/tests/assemble.rs"]
scope = ["crates/lithos/lithos-conformance/src/runner.rs", "crates/lithos/lithos-conformance/src/stanza.rs", "docs/spec/quartzite/cards/CARDS.md", "crates/lithos/lithos-conformance/src/assemble.rs", "crates/lithos/lithos-conformance/tests/assemble.rs"]

[[acceptance]]
text = "For `Q10211_waiver_expires_missing/refuse` the runner writes a workspace with lithos.toml, the board and the prelude that the stanza names, and main.qz unchanged. `qz check` there gives Q10211 at src/main.qz:1:115 and the case scores as passed."
bound = false
+++

Part of: Every case of the corpus runs and is scored.

Rules: lithos 11.11.

Red test: lithos-conformance::assemble::a_fragment_case_becomes_a_workspace.

The rule stands in quartzite/cards/CARDS.md, lines 8 to 12: prelude, prelude `pwm`, board variants. A `policy` or `runtime` line of the case replaces the one of the prelude. qz/tests/spelling_cases.rs does this for 50 cases.
