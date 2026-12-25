+++
id = "01MAP50F8K61F0Q1F2F0B9F5CD"
title = "A place on which 1.0 cannot run a test is refused at its word"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:49Z"
updated = "2026-12-25T08:27:49Z"
idempotency_key = "plan-1-0-V-007"
aliases = ["plan V-007"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/quartzite-front/src/testplan.rs", "crates/quartzite/qz/src/runner.rs", "conformance/lithos/T50101_level_cannot_run/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZAQJ47BSJFE5G8AR4MAA"

[[acceptance]]
text = "`runs [sim, twin]` is T50101 at `twin` and `runs [bench]` is T50101 at `bench`. The message says that a test runs on `sim`, and that a check on the real board is a step of `test bringup for board`. Both sides of the case pass."
bound = false
+++

Part of: `qz test` executes the tests of the first six programs.

Rules: 28.1; lithos 11.3.

Red test: conformance/lithos/T50101_level_cannot_run.

Codes: T50101.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The registered text speaks of rigs and injectors, which 1.0 does not have: write row and card new. The runner says `not executed` for such a test today, exit 3.
