+++
id = "01MAP5WN796MCRGKD963MTB91A"
title = "Every pin that nothing uses has the mode that the board names"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:12Z"
updated = "2026-12-25T08:43:12Z"
idempotency_key = "plan-1-0-H-233"
aliases = ["plan H-233"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-front/src/items/policy.rs", "conformance/quartzite/Q07104*/**", "conformance/quartzite/Q37203*/**", "crates/quartzite/qz/tests/decisions.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WHV6VPRRCT9KD4RYCP9X"

[[acceptance]]
text = "`unused u2: pull_down;` writes the pull of each free pin once, `drive_low` the level before the direction, `analog` nothing on a part that resets to it; a board without that line is Q07104 at the `use` line; a program without `let cause = board.reset_cause;` is Q37203; the three cases run on both sides."
bound = false
+++

Part of: From reset to the first task each step has its order, its longest time and its settings.

Rules: 16.2.

Red test: conformance/quartzite/Q07104_fact_unused_pin_policy_missing.

Codes: Q07104 Q37203.

Rulings: H-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

rt/units.rs refuses each mode but analog. One home, the board: the policy key `pins.unused` says it a second time, and in bldc_esc, apogee_fc, quad_fc and grow_node it says pull_down while the board says analog. Debug pins are never touched.
