+++
id = "01MAP4ZFEAEATKPBB8T4XWV5MB"
title = "`debounce(20ms)` takes a new value only after it was stored unchanged for that time"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z7WEFRGT0HZ5J31HK596"
reporter = "logandapp"
created = "2026-12-25T08:27:16Z"
updated = "2026-12-25T08:45:38Z"
idempotency_key = "plan-1-0-N-081"
aliases = ["plan N-081"]
labels = ["1.0", "area-n", "creates:examples/button/button/button.qz"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "conformance/quartzite/Q25609_store_mode_period_unknown/**", "conformance/quartzite/Q27206_decision_debounce_rounding_missing/**", "examples/button/button/button.qz"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP5WGXAEFBB4FTVS275XT9B"

[[acceptance]]
text = "The button program builds with 4 samples in one byte and toggles once for a press that bounces for 10 ms in the emulator; at a period of 6 ms Q27206 asks for `.ceil` or `.floor`, and in a body without a period it is Q25609."
bound = false
+++

Part of: A stored mode does what its words say: debounce, hysteresis, restart.

Rules: 10.2.

Red test: quartzite-mid::body::a_bouncing_press_toggles_once.

Codes: Q25609 Q27206.

examples/button/button/gaps/button.qz.gap is the program to make true. n = d / period; the store accepts when the last n samples agree, the start value fills them.
