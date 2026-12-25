+++
id = "01MAP504BTAW941VE10PQ7A3QV"
title = "The negative test of a board file runs and says pass or fail"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:38Z"
updated = "2026-12-25T08:27:38Z"
idempotency_key = "plan-1-0-U-114"
aliases = ["plan U-114"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cup/src/check.rs", "crates/cuprite/cup/tests/cli.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZFZSMD1WVG6XHETGS0TC"

[[acceptance]]
text = "`test led_contention expects driver_contention { board t rev a { .. } }` prints `test led_contention: pass`, because the inner board is refused with C50301; a body that is accepted, or refused only with other codes, prints `fail` with what happened and gives exit 1; the tests in the six example boards that have one pass."
bound = false
+++

Part of: A run of cup says everything it found, everything it could not decide, and why.

Rules: lithos 11.2 expects; 7.5.

Red test: cup::cli::a_negative_board_test_passes_when_its_code_is_raised.

board.rs skips `test` items and cup lists `test` as unchecked. The rule: the slug is among the refusals (Q250). The inner board sees the `use` lines of its file.
