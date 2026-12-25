+++
id = "01MAP4ZK3VF9PBHGZVWT4XJR5W"
title = "`qz check` prints how long each release can last, and refuses the program when one can be late"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:20Z"
updated = "2026-12-25T08:27:20Z"
idempotency_key = "plan-1-0-C-087"
aliases = ["plan C-087"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/rta.rs"]
scope = ["crates/quartzite/quartzite-mid/src/graph/**", "crates/quartzite/qz/src/report.rs", "conformance/quartzite/Q34501*/**", "conformance/quartzite/Q34504*/**", "crates/quartzite/quartzite-mid/tests/rta.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YYMKNZPBC9B4FGA8XMD5"

[[links]]
kind = "blocked-by"
target = "01MAP4ZGJ88TXCGXE8XPNG23C0"

[[links]]
kind = "blocked-by"
target = "01MAP4ZGTZTGVPFKP0R71E3MVN"

[[acceptance]]
text = "The table of blinky, button, fade and bldc_esc has a row for each task and handler with C, T, D, B with its source, and R. Two tasks of one level with 6 ms of work every 10 ms are Q34501 at the first run line, and the message names the three largest terms. A deadline longer than the period is Q34504."
bound = false
+++

Part of: Each number of the response-time table comes from the program or from its code.

Rules: page 12, 12.1 to 12.3.

Red test: quartzite-mid::rta::two_equal_tasks_of_60_percent_are_refused.

Codes: Q34501 Q34504.

Reads the terms off the record of ~GA8XMD5 (C-011): sections and transactions with their ceilings, waits with their limits, what each release signals. No equation here: it calls the solver. The entry `rta` of the list of checks that do not run goes away.
