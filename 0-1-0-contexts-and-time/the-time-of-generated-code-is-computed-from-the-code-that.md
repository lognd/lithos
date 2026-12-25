+++
id = "01MAP4ZGJ88TXCGXE8XPNG23C0"
title = "The time of generated code is computed from the code that the build emits"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:17Z"
updated = "2026-12-25T08:45:39Z"
idempotency_key = "plan-1-0-C-081"
aliases = ["plan C-081"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/cost.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "conformance/quartzite/Q34605_*/**", "crates/quartzite/qz/src/report.rs", "crates/quartzite/quartzite-mid/tests/cost.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YYMKNZPBC9B4FGA8XMD5"

[[links]]
kind = "blocked-by"
target = "01MAP4ZDRT3NP6K7EHBC21BZGM"

[[links]]
kind = "blocked-by"
target = "01MAP5WH7EB1FDC707A6RFM58E"

[[acceptance]]
text = "The report of blinky prints for the tick, for a dispatch and for the entry of an exception a time in cycles and microseconds with the word `estimated`. A path that uses an instruction class without a cycle row is Q34605 with the class."
bound = false
+++

Part of: Each number of the response-time table comes from the program or from its code.

Rules: 20.2; 21.3.

Red test: quartzite-mid::cost.rs::the_tick_of_blinky_has_a_time.

Codes: Q34605.

Rulings: C-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

body/cost.rs does this for lock bodies: count the emitted instructions on the longest path. Times that a bench measures replace the estimate later. This ends the seven codes that ask a person for such numbers.
