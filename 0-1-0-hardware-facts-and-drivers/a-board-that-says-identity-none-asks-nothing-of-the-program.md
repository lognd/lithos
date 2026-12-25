+++
id = "01MAP5WNH75DCEDX7BBASS9BPW"
title = "A board that says `identity: none` asks nothing of the program"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:13Z"
updated = "2026-12-25T08:43:13Z"
idempotency_key = "plan-1-0-H-235"
aliases = ["plan H-235"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/policy.rs", "crates/quartzite/qz/tests/decisions.rs", "conformance/quartzite/Q07216*/**", "examples/*/*/*.qz"]

[[acceptance]]
text = "With `identity: none(because: ..)` in the board file a program without a line about identity builds, and the report has one assumed row for it; with an identity on the board and no line in the program it stays Q07216; the six M1 programs lose the policy entry with its waiver and keep their images."
bound = false
+++

Part of: From reset to the first task each step has its order, its longest time and its settings.

Rules: 16.2; D-Q5.

Red test: qz::decisions::a_board_without_an_identity_needs_no_waiver.

For ~6Y1FGR2 (D-034), the first program of six lines. `no_startup_identity_decision_is_q07216` in decisions.rs is the test of today. The board states its reason once; the count of waivers goes down by one in each program.
