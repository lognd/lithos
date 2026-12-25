+++
id = "01MAP4ZB0GBTCEX1P0ES62HJEF"
title = "The basic timers count, load their shadow registers and raise their line at the right cycle"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:12Z"
updated = "2026-12-25T08:27:12Z"
idempotency_key = "plan-1-0-V-014"
aliases = ["plan V-014"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/timer.rs", "creates:crates/quartzite/quartzite-world/tests/tim_basic.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/timer.rs", "crates/quartzite/quartzite-world/tests/tim_basic.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z5NVWT5F8XED423ZM5S4"

[[acceptance]]
text = "TIM6 with prescaler 169 and reload 999 raises its line every 170000 cycles, the first time one period after the enable. TIM7 in one-pulse mode stops at its update; a forced update loads the prescaler and sets no flag while URS is set."
bound = false
+++

Part of: The boards of the first six programs exist as models wired from their netlists.

Rules: 20.4; 29.5.1.

Red test: quartzite-world::tim_basic::the_tick_comes_every_170000_cycles.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

One counter core for all timers: PWM, capture, encoder and the advanced timer build on it. It names the cycle of its next event, so that idle time is skipped. The order PSC, UG, UIF was a bug of the startup once (~NE3CGSC).
