+++
id = "01MAP4ZVPATWMVCCW1YW5MB94Z"
title = "button is a program, and its gaps directory is gone"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:29Z"
updated = "2026-12-25T08:27:29Z"
idempotency_key = "plan-1-0-D-102"
aliases = ["plan D-102"]
labels = ["1.0", "area-d"]
scope = ["examples/button/**", "crates/quartzite/qz/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4ZD6BW08GC8RG8QRK37ZK"

[[links]]
kind = "blocked-by"
target = "01MAP4ZFEAEATKPBB8T4XWV5MB"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQ9KXCWMCRFZF5S7TAG0"

[[links]]
kind = "blocked-by"
target = "01MAP4ZTJY3A0RTYC1ERRW7WJY"

[[acceptance]]
text = "examples/button/button/button.qz is the text of the gap file in the forms of 1.0. It checks and builds, one press toggles the LED once in the emulator, and the directory `gaps` no longer exists."
bound = false
+++

Part of: The first six programs are short, run on a board one can buy, and read easily.

Rules: quartzite 10.2, 5.1.

Red test: qz::examples::button_builds_and_has_no_gaps.

Today qz stops first at `..=10ms`, then at the net type open_drain, then at `btn.pressed()`. The test `the_button_example_is_a_gap` in examples.rs turns round.
