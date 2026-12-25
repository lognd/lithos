+++
id = "01MAP54A787AEMZ1E45C8T2RRW"
title = "A watchdog left running by the reset is stopped first on AVR, and the tick feeds it by wdr"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:29:55Z"
updated = "2026-12-25T08:46:10Z"
idempotency_key = "plan-1-0-C-145"
aliases = ["plan C-145"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-rt/**", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZRNT1DXEDT6C9DQX7V6Z"

[[links]]
kind = "blocked-by"
target = "01MAP53ZFX0RNBK1SF4AY2VJPP"

[[links]]
kind = "blocked-by"
target = "01MAP542GS18J9DYVA9DZAJTW8"

[[links]]
kind = "blocked-by"
target = "01MAP5X91YV2Z91SRXABV7B6CM"

[[acceptance]]
text = "After a watchdog reset the image of uno_button clears WDRF and switches the watchdog off before memory is set up, then starts it with the smallest time of its table that fits. The tick feeds it by `wdr`."
bound = false
+++

Part of: The runtime runs on AVR with one level of handlers.

Rules: 20.0; 21.4.

Red test: quartzite-mid::runtime.rs::the_avr_watchdog_is_off_before_crt0.

After a watchdog reset it runs with 16 ms until someone stops it. The two writes of the sequence lie within four cycles, interrupts off. The clock of this watchdog has a wide band: use its fast end for the bound.
