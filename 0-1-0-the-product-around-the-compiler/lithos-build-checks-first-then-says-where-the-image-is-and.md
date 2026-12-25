+++
id = "01MAP4ZRYS13PDJG9XH5T8F52R"
title = "`lithos build` checks first, then says where the image is and how full the chip gets"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:26Z"
updated = "2026-12-25T08:27:26Z"
idempotency_key = "plan-1-0-D-013"
aliases = ["plan D-013"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/tests/build_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/**", "crates/lithos/lithos-cli/tests/build_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZPR5M686M8ZZH9RCQ551"

[[acceptance]]
text = "In a copy of examples/blinky the last line names the image file and says that it takes 3976 of 524288 bytes of flash, exit 0. With an error in the board the exit is 1 and no image is written."
bound = false
+++

Part of: One command checks, builds and tests a board with its firmware and ends with one answer.

Rules: lithos 10.1.

Red test: lithos-cli::build_verb::a_board_error_leaves_no_new_image.

lithos computes nothing: qz prints the size (3976 bytes are loaded, the file has 4092). The text of 10.1 says that no verb of lithos runs a build; 1.0/00_scope.md section 5 has `build`.
