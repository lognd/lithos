+++
id = "01MAP4ZFZSMD1WVG6XHETGS0TC"
title = "One run reports every finding of a board, not only the first"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:17Z"
updated = "2026-12-25T08:27:17Z"
idempotency_key = "plan-1-0-U-111"
aliases = ["plan U-111"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cup/src/check.rs", "crates/cuprite/cup/tests/cli.rs", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[acceptance]]
text = "A board with an unconnected pin, two drivers on one net and a missing pull prints three errors in source order and exit 1; a rule that needs a step which failed is named as not run; two boards of one workspace are both reported; a refused board leaves no netlist."
bound = false
+++

Part of: A run of cup says everything it found, everything it could not decide, and why.

Rules: 7.18; lithos 10.1.

Red test: cup::cli::three_mistakes_on_one_board_are_three_errors.

compile_board (netlist.rs:1011) runs 25 checks with `?`. Collect from check_refdes on: the later ones read only board and pins. Where a case then raises a second code, repair the case, not the rule.
