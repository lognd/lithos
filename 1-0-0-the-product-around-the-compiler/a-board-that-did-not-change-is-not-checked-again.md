+++
id = "01MAP556TAAWS6BQ6SF9EWYJFW"
title = "A board that did not change is not checked again"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:24Z"
updated = "2026-12-25T08:30:24Z"
idempotency_key = "plan-1-0-D-262"
aliases = ["plan D-262"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/tests/check_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/**", "crates/lithos/lithos-cli/tests/check_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZPR5M686M8ZZH9RCQ551"

[[links]]
kind = "blocked-by"
target = "01MAP4ZYG1J9FPZB24WSB7Y98E"

[[acceptance]]
text = "After a change in the program alone `lithos check` does not start cup and prints the same line for the board as before. One changed byte in the board, in a part file or in cup itself starts it again."
bound = false
+++

Part of: Each promise that a machine can check is checked on every change or every night.

Rules: lithos 13.10.

Red test: lithos-cli::check_verb::an_unchanged_board_is_not_checked_again.

The editor asks for this most: each pause in typing starts a check.
