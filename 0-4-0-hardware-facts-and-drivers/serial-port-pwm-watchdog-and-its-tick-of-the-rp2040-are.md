+++
id = "01MAP5XBW19D6VK3PXKC2NYTW9"
title = "Serial port, PWM, watchdog and its tick of the RP2040 are block files"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:36Z"
updated = "2026-12-25T08:43:36Z"
idempotency_key = "plan-1-0-H-096"
aliases = ["plan H-096"]
labels = ["1.0", "area-h", "creates:packages/lib.raspberrypi/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.raspberrypi/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5XA07TNTC0803RB3S12C9"

[[acceptance]]
text = "UART0, UART1, the eight PWM slices and WATCHDOG with its tick, its pause bits for a debugger and its reason register have every field that is driven, with access kind, reset value and section; the load of the watchdog is twice the time (erratum RP2040-E1), and its greatest time of 8.3 s is a limit."
bound = false
+++

Part of: The RP2040 is described by fact files that the drivers read.

Rules: 16.1b; 21.4.

Red test: quartzite-front::facts::the_watchdog_load_counts_twice.

Data sheet chapters 4.2, 4.5, 4.7 and the appendix with the errata. Baud registers take effect only with a write of UARTLCR_H after them. No driver of 1.0 uses the timer block with its alarms: SysTick is the tick (~WBGS7C2 (V-060)).
