+++
id = "01MAP50BPF34J8FKNQ711JBXZR"
title = "A clean check prints one line for each member and nothing else"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:45Z"
updated = "2026-12-25T08:27:45Z"
idempotency_key = "plan-1-0-D-016"
aliases = ["plan D-016"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/tests/check_verb.rs"]
scope = ["crates/quartzite/qz/src/report.rs", "crates/lithos/lithos-cli/src/**", "crates/lithos/lithos-cli/tests/check_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZM7PR457KM0WY78E9SXJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZPR5M686M8ZZH9RCQ551"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQVFFD0RG1QMYWDG7NKX"

[[acceptance]]
text = "`lithos check` of blinky prints two lines, one for the board and one for the firmware, each with its number of open rows, and nothing on stderr. The facts that qz prints today for bldc_esc in 17 lines stand in the report."
bound = false
+++

Part of: One command checks, builds and tests a board with its firmware and ends with one answer.

Rules: lithos 10.1.

Red test: lithos-cli::check_verb::a_clean_check_prints_two_lines.

Defect 144 (one row counted as proved and as graded) goes with the old summary line.
