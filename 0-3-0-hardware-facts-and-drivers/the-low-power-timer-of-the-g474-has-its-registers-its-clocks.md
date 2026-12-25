+++
id = "01MAP5WXXPRHFRE3F8BGGP0138"
title = "The low-power timer of the G474 has its registers, its clocks and the modes in which it runs"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:21Z"
updated = "2026-12-25T08:43:21Z"
idempotency_key = "plan-1-0-H-057"
aliases = ["plan H-057"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WG9NFPGND2G2XJGP4JN2"

[[links]]
kind = "blocked-by"
target = "01MAP5WJ4XDRHBJPBY9XYBX90J"

[[acceptance]]
text = "LPTIM1 has all registers with access, reset and section, the clocks it can run from with their tolerance, and the stop modes in which it counts; the one-register placeholders for RTC, DAC and CAN are gone from the files of grow_node."
bound = false
+++

Part of: The numbers of the STM32G474 that the flight and field boards read come from its documents.

Rules: 16.1b; 20.6.

Red test: quartzite-front::facts::the_low_power_timer_runs_in_stop_mode.

RM0440 chapters on LPTIM and PWR. The wake timer of grow_node needs no part of the RTC: LPTIM1 on the LSI (29.5 to 34 kHz) counts in stop 1 and wakes the core. LPTIM_ARR has a flag that says when a write has arrived.
