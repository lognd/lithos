+++
id = "01MAP549B1Q7DW1SJ86WBGS7C2"
title = "Alarms and watchdog of the RP2040 keep the time of its microsecond counter"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:54Z"
updated = "2026-12-25T08:29:54Z"
idempotency_key = "plan-1-0-V-060"
aliases = ["plan V-060"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/rp2040/timer.rs", "creates:crates/quartzite/quartzite-world/tests/rp2040_timer.rs"]
scope = ["crates/quartzite/quartzite-world/src/rp2040/timer.rs", "crates/quartzite/quartzite-world/tests/rp2040_timer.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP545G2VBCT4H04XBWBMY3R"

[[acceptance]]
text = "An alarm fires when the low word equals the target, also across the wrap of the low word, and a read of the low word latches the high word. A watchdog that is not loaded in time resets the board, and its reason register says `timer`."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 13; 21.4.

Red test: quartzite-world::rp2040_timer::an_alarm_fires_across_the_wrap.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The alarm compares only 32 bits, so a target in the past waits 71 minutes. The watchdog counts down twice for each tick (erratum RP2040-E1): the driver has to load twice the value.
