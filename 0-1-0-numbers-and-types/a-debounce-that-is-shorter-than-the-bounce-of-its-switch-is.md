+++
id = "01MAP4ZTJY3A0RTYC1ERRW7WJY"
title = "A debounce that is shorter than the bounce of its switch is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z7WEFRGT0HZ5J31HK596"
reporter = "logandapp"
created = "2026-12-25T08:27:28Z"
updated = "2026-12-25T08:27:28Z"
idempotency_key = "plan-1-0-N-082"
aliases = ["plan N-082"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/policy.rs", "crates/quartzite/quartzite-front/src/items/task.rs", "conformance/quartzite/Q07203_decision_input_bounce_missing/**", "conformance/quartzite/Q25608_debounce_below_bounce/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z5D5NAPJ970VJB2HQAKT"

[[links]]
kind = "blocked-by"
target = "01MAP4ZFEAEATKPBB8T4XWV5MB"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQ9KXCWMCRFZF5S7TAG0"

[[acceptance]]
text = "With `bounce ..=157ms` on the switch part `debounce(20ms)` is Q25608 and names the part and both times; with no fact and no `input.bounce` in the policy it is Q07203, and with the policy entry the report counts the site."
bound = false
+++

Part of: A stored mode does what its words say: debounce, hysteresis, restart.

Rules: 10.2.

Red test: conformance/quartzite/Q25608_debounce_below_bounce.

Codes: Q07203 Q25608.

The part fact wins over the policy. `generic.switch` states no bounce today, so the button example uses the policy entry.
