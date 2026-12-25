+++
id = "01MAP52BZ7DD4CBED4W36XX2ZY"
title = "The part file has one row for each sleep mode, and idle: sleep(m) names one"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:51Z"
updated = "2026-12-25T08:28:51Z"
idempotency_key = "plan-1-0-C-121"
aliases = ["plan C-121"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/runtime.rs", "crates/quartzite/quartzite-front/src/facts/**", "crates/quartzite/quartzite-front/src/types.rs", "conformance/quartzite/Q07117_*/**", "crates/quartzite/quartzite-front/tests/items.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[acceptance]]
text = "`idle: sleep(stop2)` is read; the row says which clocks and peripherals run, what wakes the core, the wake time and whether the watchdog runs. A row without a wake time is Q07117, an unknown mode name is refused with the list."
bound = false
+++

Part of: A program sleeps in a mode of the part and loses nothing it needs.

Rules: 20.4; 21.1.

Red test: conformance/quartzite/Q07117_fact_wake_latency_missing.

Codes: Q07117.

The example of 20.4 line 3 runs a tick of 1 kHz on a clock of 32.768 kHz, which gives no whole number: a tick on that clock is 128 Hz or 1,024 Hz. A source in `runs` that is to end the sleep must also stand in `wakes`.
