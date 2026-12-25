+++
id = "01MAP4ZHCWGRJ9BENJ65GNDS2T"
title = "A test measures the part of a time that a pin is high, and fade shows its eight duties"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:18Z"
updated = "2026-12-25T08:27:18Z"
idempotency_key = "plan-1-0-V-017"
aliases = ["plan V-017"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/timer.rs", "creates:crates/quartzite/quartzite-world/tests/tim_general.rs"]
scope = ["crates/quartzite/quartzite-front/src/testplan.rs", "examples/fade/fade/tests/**", "crates/quartzite/quartzite-world/src/st/timer.rs", "crates/quartzite/quartzite-world/tests/tim_general.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZB0GBTCEX1P0ES62HJEF"

[[acceptance]]
text = "In examples/fade eight expectations `high(board.led) in ..`, one for each step of 100 ms, hold 0, 2, 5, 12, 25, 45, 70 and 100 percent within 0.1 percent. A duty that is written inside a period shows from the next update on, not before."
bound = false
+++

Part of: The boards of the first six programs exist as models wired from their netlists.

Rules: 28.4; 20.1.

Red test: quartzite-world::tim_general::a_new_duty_shows_from_the_next_update_on.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The preload bits OCxPE and ARPE decide when a write lands. The test of today, `count(led_rises) in 1..=3000`, passes for every program that moves the pin.
