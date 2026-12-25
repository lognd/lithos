+++
id = "01MAP4ZRNT1DXEDT6C9DQX7V6Z"
title = "The time from reset to the first kick is added up and lies under the startup window"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:26Z"
updated = "2026-12-25T08:27:26Z"
idempotency_key = "plan-1-0-C-113"
aliases = ["plan C-113"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "conformance/quartzite/Q34307_*/**", "conformance/quartzite/Q34308_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/qz/tests/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[acceptance]]
text = "The report prints the startup time as a sum of its steps with their limits (clock lock, regulator, memory copy, watchdog start). `startup 1ms` on blinky is Q34308 with the sum. A watchdog that can run from reset and is not named in a root is Q34307."
bound = false
+++

Part of: The watchdog bites a stuck program in the printed time and never a healthy one.

Rules: 20.0; 21.4.

Red test: conformance/quartzite/Q34308_wdt_startup_exceeds_window.

Codes: Q34307 Q34308.

`startup 90s` is accepted today and changes no byte. Where the program starts the watchdog itself, only the steps after that start count. The waits of the start sequence have limits (iwdg_v1.qzp, 42 ms each).
