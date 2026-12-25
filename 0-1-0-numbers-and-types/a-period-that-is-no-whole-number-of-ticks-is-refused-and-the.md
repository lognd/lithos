+++
id = "01MAP4ZNXPKHMVRG0NZQMC3X5B"
title = "A period that is no whole number of ticks is refused and the nearest ones are named"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4Z7WEFRGT0HZ5J31HK596"
reporter = "logandapp"
created = "2026-12-25T08:27:23Z"
updated = "2026-12-25T08:27:23Z"
idempotency_key = "plan-1-0-N-088"
aliases = ["plan N-088"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q34808_tick_resolution_rounds_deadline/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[acceptance]]
text = "`every 2.5ms` on a tick of 1 kHz is Q34808 at the period and names 2 ms and 3 ms; the period of `watchdog` is checked by the same function; the case is full on both sides."
bound = false
+++

Part of: Time is one count, and a wait is never shorter than it says.

Rules: 13.1; 20.1.

Red test: quartzite-mid::graph::a_period_between_two_ticks_is_refused.

Codes: Q34808.

`whole_ticks` in graph/mod.rs has the answer and says `not built` with exit 3. The policy entry `time.tick_tolerance` is not needed by any program: leave it out.
