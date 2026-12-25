+++
id = "01MAP53MRSAEEQ5QMGTTCK6BPW"
title = "A minimum wait lasts at least its time, on the fastest clock its tolerance allows"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:33Z"
updated = "2026-12-25T08:29:33Z"
idempotency_key = "plan-1-0-N-090"
aliases = ["plan N-090"]
labels = ["1.0", "area-n", "creates:crates/regolith/regolith-time/tests/ticks.rs"]
scope = ["crates/regolith/regolith-time/src/lib.rs", "docs/spec/quartzite/02_numerics_and_measurement/s13_time/00_13_time.md", "crates/regolith/regolith-time/tests/ticks.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[acceptance]]
text = "One function turns a duration and a clock with its tolerance into ticks: 100 ms at 1 kHz +/- 1% is 102; a search over 10,000 phases and rates finds no wait that is too short, and finds one when a tick is taken away."
bound = false
+++

Part of: Time is one count, and a wait is never shorter than it says.

Rules: 13.1.

Red test: regolith-time::ticks::no_wait_is_too_short.

Rulings: N-Q13 (docs/spec/quartzite/1.0/RULINGS.md).

N events from an arbitrary phase last at least (N - 1) / f_max, so N = ceil(d * f_max) + 1. The text takes the nominal rate: 101 ticks can last 99.01 ms of 100.
