+++
id = "01MAP52EAHGKHW3TKFC0PZ0V4R"
title = "A sleep that stops something the program needs is refused"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:53Z"
updated = "2026-12-25T08:28:53Z"
idempotency_key = "plan-1-0-C-122"
aliases = ["plan C-122"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "conformance/quartzite/Q34421_*/**", "crates/quartzite/quartzite-mid/tests/graph.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52BZ7DD4CBED4W36XX2ZY"

[[acceptance]]
text = "`idle: sleep(stop2)` with the tick on tim6 is Q34421 and names the tick, its role and a timer that runs in stop2. The same code names the clock of the tick, a watchdog that pauses, a source of an arrow, and a timer with an output that is on."
bound = false
+++

Part of: A program sleeps in a mode of the part and loses nothing it needs.

Rules: 20.4; 21.1.

Red test: conformance/quartzite/Q34421_idle_mode_stops_source.

Codes: Q34421.

Follow the chain: a timer that is in `runs` still stops when its clock is not. The tick must be able to wake the core, else a limit never ends. This one code replaces Q33401, Q33402 and Q34306.
