+++
id = "01MAP549XM7W6Y43NWYC702GAN"
title = "The tick of an AVR timer is computed from its list of prescalers"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:29:54Z"
updated = "2026-12-25T08:29:54Z"
idempotency_key = "plan-1-0-C-143"
aliases = ["plan C-143"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-front/src/facts/**", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP542GS18J9DYVA9DZAJTW8"

[[acceptance]]
text = "For 16 MHz and 1 kHz on timer 0 the build writes prescaler 64 and compare value 249, exactly 1,000 Hz. A rate that no prescaler of the list meets exactly is refused with the two nearest rates."
bound = false
+++

Part of: The runtime runs on AVR with one level of handlers.

Rules: 20.4.

Red test: quartzite-mid::runtime.rs::a_1khz_tick_on_timer0_is_64_and_249.

`tick_start` in rt/units.rs takes any prescaler up to a maximum; `divide { .. by: [..] }` exists for the watchdog and is the form to reuse. Timer 1 with 16 bits is the other candidate on winder.
