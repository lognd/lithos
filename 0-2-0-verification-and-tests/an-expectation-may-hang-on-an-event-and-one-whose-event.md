+++
id = "01MAP51620WE9B0M4MM7B0XEYA"
title = "An expectation may hang on an event, and one whose event never comes is open, not passed"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:12Z"
updated = "2026-12-25T08:28:12Z"
idempotency_key = "plan-1-0-V-047"
aliases = ["plan V-047"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/qz/src/runner.rs", "crates/quartzite/quartzite-front/src/testplan.rs", "crates/quartzite/qz/tests/test_runner.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZDFSX22NJS1ZPHCW3XWM"

[[acceptance]]
text = "`expect off: count(fires) in 0..=0 within 1s after launch` is judged from each `launch` on. When `launch` does not happen in the run the result says `never happened`, the test is not passed and exit is 3."
bound = false
+++

Part of: Tests of flight and field programs speak of sensors, faults and whole functions.

Rules: 28.4; lithos 11.2.

Red test: qz::test_runner::an_expectation_whose_event_never_comes_is_open.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The same holds for a window that lies behind the end of the run. This is rule R6 of the evidence core (V-Q3): a statement whose case never happens says nothing.
