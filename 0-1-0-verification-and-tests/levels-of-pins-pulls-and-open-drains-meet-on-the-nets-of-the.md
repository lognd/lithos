+++
id = "01MAP4ZA64HR47844EVV9NF48Z"
title = "Levels of pins, pulls and open drains meet on the nets of the board"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:11Z"
updated = "2026-12-25T08:27:11Z"
idempotency_key = "plan-1-0-V-013"
aliases = ["plan V-013"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/net.rs", "creates:crates/quartzite/quartzite-world/src/st/gpio.rs", "creates:crates/quartzite/quartzite-world/tests/gpio.rs"]
scope = ["crates/quartzite/quartzite-world/src/net.rs", "crates/quartzite/quartzite-world/src/st/gpio.rs", "crates/quartzite/quartzite-world/tests/gpio.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z5D5NAPJ970VJB2HQAKT"

[[links]]
kind = "blocked-by"
target = "01MAP4Z5NVWT5F8XED423ZM5S4"

[[acceptance]]
text = "`board.led.rose()` fires once when PA5 goes high and not when it is set again. A net with a pull-up reads high until an open drain pulls it low, and two push-pull outputs at different levels end the test with both pins named."
bound = false
+++

Part of: The boards of the first six programs exist as models wired from their netlists.

Rules: 5.1; 28.4.

Red test: quartzite-world::gpio::a_net_rises_once_for_each_change_of_level.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

A level has a strength: driven, pulled or floating. A read of a floating input ends the test, it is no 0. The pull-down that holds `safe(off: low)` while the pin is in reset belongs to the board and has to be in the model.
