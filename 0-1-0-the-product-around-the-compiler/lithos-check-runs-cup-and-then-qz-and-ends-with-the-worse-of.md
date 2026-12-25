+++
id = "01MAP4ZPR5M686M8ZZH9RCQ551"
title = "`lithos check` runs cup and then qz, and ends with the worse of the two answers"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:24Z"
updated = "2026-12-25T08:27:24Z"
idempotency_key = "plan-1-0-D-011"
aliases = ["plan D-011"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/tests/check_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/**", "crates/lithos/lithos-cli/tests/check_verb.rs"]

[[acceptance]]
text = "In a copy of examples/blinky `lithos check` prints what cup and qz print and ends with exit 0. With a wrong net in the board qz is not started and the exit is 1. Without cup beside lithos the exit is 3 and the message names the file it looked for."
bound = false
+++

Part of: One command checks, builds and tests a board with its firmware and ends with one answer.

Rules: lithos 10.1.

Red test: lithos-cli::check_verb::a_broken_board_stops_before_the_firmware.

In place of ~MR0CZKD, ~RM2KXY7, ~KG40E01 and ~AWR9SVE, which V-Q3 closes: no records, no rounds. Text and JSON lines go through as they are. Look beside the own program first, then on PATH; `.exe` on Windows.
