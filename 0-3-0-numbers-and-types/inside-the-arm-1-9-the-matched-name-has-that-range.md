+++
id = "01MAP53R9ZCM1ZDF7KZE7FJP70"
title = "Inside the arm `1..=9 =>` the matched name has that range"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:36Z"
updated = "2026-12-25T08:29:36Z"
idempotency_key = "plan-1-0-N-041"
aliases = ["plan N-041"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/refine.rs", "creates:crates/quartzite/quartzite-front/tests/refine.rs"]
scope = ["crates/quartzite/quartzite-front/src/typer/refine.rs", "crates/quartzite/quartzite-front/tests/refine.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP529V9F6CSD46XKWD2KWE7"

[[links]]
kind = "blocked-by"
target = "01MAP52CJQ7WWGNKY31PJC5BNX"

[[acceptance]]
text = "`match k { 0 => 0, 1..=9 => t[k - 1], _ => 0 }` reads `t: [9]u8` without another test, and `t[k]` in the same arm is Q45302."
bound = false
+++

Part of: What a test proves is used, and nothing more.

Rules: 3.1; 2.4.

Red test: quartzite-front::refine::a_range_arm_proves_an_index.

Rulings: N-Q3 (docs/spec/quartzite/1.0/RULINGS.md).
