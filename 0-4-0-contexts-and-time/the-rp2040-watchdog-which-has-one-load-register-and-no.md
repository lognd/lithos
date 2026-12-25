+++
id = "01MAP54BJT73ED1SJPF93Y7RJE"
title = "The RP2040 watchdog, which has one load register and no window, is started and fed"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:29:56Z"
updated = "2026-12-25T08:29:56Z"
idempotency_key = "plan-1-0-C-134"
aliases = ["plan C-134"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4ZRD098XXANFSA424Q9WX"

[[links]]
kind = "blocked-by"
target = "01MAP5478Y5067VC6BKF9YT99M"

[[acceptance]]
text = "In the image of pico_adc the load register holds the computed time and the tick writes it again at each kick. `window 50%` on this part is refused with the reason that its watchdog has none."
bound = false
+++

Part of: The runtime runs on the Cortex-M0+ of an RP2040.

Rules: 21.4.

Red test: quartzite-mid::runtime.rs::a_watchdog_with_one_load_register_is_started.

The counter of the RP2040 falls by two in each of its ticks (erratum RP2040-E1), so the load is twice the time. The kick is a write of the load, not a key.
