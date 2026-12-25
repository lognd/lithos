+++
id = "01MAP4ZX2KF9G2E001FB3V1BHP"
title = "A test run prints the same bytes every time, as text and as one JSON object for each test"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:30Z"
updated = "2026-12-25T08:27:30Z"
idempotency_key = "plan-1-0-V-006"
aliases = ["plan V-006"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/qz/src/runner.rs", "crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/test_runner.rs", "docs/using_qz.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZDFSX22NJS1ZPHCW3XWM"

[[acceptance]]
text = "`qz test --json` gives name, place, verdict, run length and the event that decided, with its time in ns and its value. Two runs give equal bytes, `qz test blink_period` runs only that test, and a failed test ends with exit 1, one that was not executed with exit 3."
bound = false
+++

Part of: `qz test` executes the tests of the first six programs.

Rules: 28.3; lithos 11.2.

Red test: qz::test_runner::two_runs_print_the_same_bytes.

No clock and no path of the host may reach the output. TestTally::json holds only the five counts today; keep that object as the last line.
