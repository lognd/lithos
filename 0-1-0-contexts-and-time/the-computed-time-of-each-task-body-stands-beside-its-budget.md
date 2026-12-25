+++
id = "01MAP4ZR47PSMAFA7R1TMC2BS8"
title = "The computed time of each task body stands beside its budget, and a body that is over it is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:25Z"
updated = "2026-12-25T08:27:25Z"
idempotency_key = "plan-1-0-C-085"
aliases = ["plan C-085"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/cost.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/report.rs", "examples/bldc_esc/**", "crates/quartzite/quartzite-mid/tests/cost.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZGJ88TXCGXE8XPNG23C0"

[[acceptance]]
text = "The report of blinky prints the time of `blink` beside its 20 us. bldc_esc as it stands is refused with Q64501 at the run line of `current`: at least 25 us of code, 18 us of budget. The example then states a true budget."
bound = false
+++

Part of: Each number of the response-time table comes from the program or from its code.

Rules: 21.3; 27.4.

Red test: quartzite-mid::cost.rs::a_body_over_its_budget_is_refused.

Rulings: C-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Q64501 does this for lock bodies (body/latest.rs). `current` has 4,412 instructions with its functions, 52 percent of them loads and stores; every path needs 4,283 cycles at the very least. On a board its budget timer would end the first period.
