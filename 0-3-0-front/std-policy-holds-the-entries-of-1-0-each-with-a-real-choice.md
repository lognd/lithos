+++
id = "01MAP53G8Y08R9983E7X5BKC0D"
title = "`std.policy` holds the entries of 1.0, each with a real choice, and a program without a block has them all"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP52387CME3BH0T18KQ3AZ6"
reporter = "logandapp"
created = "2026-12-25T08:29:28Z"
updated = "2026-12-25T08:29:28Z"
idempotency_key = "plan-1-0-F-123"
aliases = ["plan F-123"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/policy.rs", "docs/spec/quartzite/05_build_policy_and_semantics", "crates/quartzite/qz/tests/decisions.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5142P62YX4BV4D9CX5MGQ"

[[links]]
kind = "blocked-by"
target = "01MAP51AWGGMVVQ48VP3851P82"

[[acceptance]]
text = "Blinky without a `policy` line checks as with `policy { ..std.policy }`. The keys of cut features (`rot3.err_bound`, `anytime.diverges_after`, `control.residual_splits`, `control.plant_must_be_derived`, `lint.naming`, `lint.loop_bound_is_for`) are refused with R10213."
bound = false
+++

Part of: The policy block says what the program decides, and nothing that cannot be otherwise.

Rules: quartzite 27.5.

Red test: qz::decisions::a_program_without_a_policy_block_has_the_std_one.

Rulings: F-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

Every std entry holds the pessimistic end, so leaving the block out can never loosen a check.
