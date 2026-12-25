+++
id = "01MAP4ZAQJ47BSJFE5G8AR4MAA"
title = "Every probe, stimulus and expectation of a test is a typed item or is refused at its word"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:11Z"
updated = "2026-12-25T08:27:11Z"
idempotency_key = "plan-1-0-V-004"
aliases = ["plan V-004"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/quartzite-front/src/testplan.rs", "crates/quartzite/quartzite-front/src/testnames.rs", "crates/quartzite/quartzite-front/tests/testplan.rs", "crates/quartzite/quartzite-front/tests/testnames.rs", "conformance/quartzite/Q18212_expect_not_probe/**", "conformance/lithos/T10102_unnamed_expect/**", "conformance/lithos/T10103_test_unbounded/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z7KXKNC4Q4Y1X0QERWD5"

[[links]]
kind = "blocked-by"
target = "01MAP4Z89BTB99AF5H3ABEXZNF"

[[acceptance]]
text = "The tests of the ten examples are read into typed items. A nameless `expect` is T10102, a test without `duration` is T10103, `expect zero: count == 0` on a `shared` is Q18212 at 3:18, and a form outside the list of V-Q2 is refused at its word."
bound = false
+++

Part of: `qz test` executes the tests of the first six programs.

Rules: 28.3; 28.4; lithos 11.2.

Red test: conformance/quartzite/Q18212_expect_not_probe.

Codes: T10102 T10103 Q18212.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The full case of Q18212 fails today: qz prints R20201 for `count`, because check_test_names knows only the names of the test file; look in the program first. read_tests keeps the header and the first word of each statement.
