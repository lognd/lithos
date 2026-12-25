+++
id = "01MAP549B1Q7DW1SJ86WBGS7C2"
title = "The watchdog of the RP2040 bites at the time that its tick gives, and its reason outlives the reset"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:54Z"
updated = "2026-12-25T08:46:09Z"
idempotency_key = "plan-1-0-V-060"
aliases = ["plan V-060"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/rp2040/timer.rs", "creates:crates/quartzite/quartzite-world/tests/rp2040_timer.rs"]
scope = ["crates/quartzite/quartzite-world/src/rp2040/timer.rs", "crates/quartzite/quartzite-world/tests/rp2040_timer.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP545G2VBCT4H04XBWBMY3R"

[[links]]
kind = "blocked-by"
target = "01MAP5XBW19D6VK3PXKC2NYTW9"

[[acceptance]]
text = "A watchdog that is not loaded in time resets the board at the stated time, and its reason register says `timer`. A driver that loads the plain time instead of twice the time, or that does not set the tick to one microsecond of the 12 MHz crystal, resets at the wrong time and its test fails."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 13; 21.4.

Red test: quartzite-world::rp2040_timer::an_alarm_fires_across_the_wrap.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The counter falls by two in each tick (erratum RP2040-E1). The alarms of the timer block have no driver in 1.0: SysTick is the tick (~C2NYTW9 (H-096)).
