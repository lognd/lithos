+++
id = "01MAP4ZPFF117E8SYJ0V4J1D81"
title = "The alive bound of a watched task follows from its period and its deadline, and a shorter written one is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:23Z"
updated = "2026-12-25T08:45:17Z"
idempotency_key = "plan-1-0-C-111"
aliases = ["plan C-111"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "conformance/quartzite/Q34301_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/qz/tests/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP4YYMKNZPBC9B4FGA8XMD5"

[[acceptance]]
text = "The report prints for each watched task its bound, max(d, n * T + D), n the limit of its counted errors, else 1: 1 s for `blink` (500 ms, 500 ms) under a kick of 250 ms. `watch blink within 5ms` on a task of 10 ms is Q34301 and names the longest gap and its path. No example writes a bound."
bound = false
+++

Part of: The watchdog bites a stuck program in the printed time and never a healthy one.

Rules: 21.4.

Red test: conformance/quartzite/Q34301_wdt_window_below_alive_gap.

Codes: Q34301.

Rulings: C-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

The tick computes T + D today (rt/units.rs, `tick`) and nobody checks or prints it. A task with `count` may be late n times in a row (page 14), so its bound is n * T + D; with T + D alone the watchdog resets a program that its run line allows to go on.
