+++
id = "01MAP4ZJ81GRYKHS5N6P9X64CE"
title = "A switch with contact bounce drives its net, and one press toggles the LED of button once"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:19Z"
updated = "2026-12-25T08:45:39Z"
idempotency_key = "plan-1-0-V-019"
aliases = ["plan V-019"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/switch.rs", "creates:crates/quartzite/quartzite-world/tests/switch.rs", "creates:examples/button/button/tests/**"]
scope = ["crates/quartzite/quartzite-world/src/switch.rs", "crates/quartzite/quartzite-world/tests/switch.rs", "examples/button/button/tests/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZFEAEATKPBB8T4XWV5MB"

[[links]]
kind = "blocked-by"
target = "01MAP5WGXAEFBB4FTVS275XT9B"

[[acceptance]]
text = "Five presses of `btn1` at five phases of the 5 ms period, each with bounce inside 10 ms, change the LED of examples/button five times. With `debounce(20ms)` taken out of the program the same test fails."
bound = false
+++

Part of: The boards of the first six programs exist as models wired from their netlists.

Rules: 10.2; 28.4.

Red test: quartzite-world::switch::one_press_is_one_change_of_the_led.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

examples/button is a gap file today. The bounce pattern has to be open at a sample between two closed ones for each phase, else a missing debounce passes; the pattern stands in V-Q2.
