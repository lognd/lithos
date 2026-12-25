+++
id = "01MAP539Q018TDKNT0P14YHZR5"
title = "Input capture stores the count of the timer at the edge"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:21Z"
updated = "2026-12-25T08:29:21Z"
idempotency_key = "plan-1-0-V-042"
aliases = ["plan V-042"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/timer.rs", "creates:crates/quartzite/quartzite-world/tests/tim_capture.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/timer.rs", "crates/quartzite/quartzite-world/tests/tim_capture.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4ZHCWGRJ9BENJ65GNDS2T"

[[acceptance]]
text = "A fan of 1200 rpm with two pulses a turn gives captures in grow_node that lie 25 ms apart within one count, also when the counter wraps between two edges. A second edge before the read sets the overcapture flag."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 12.1.

Red test: quartzite-world::tim_capture::two_captures_across_a_wrap_give_the_period.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The input filter and the prescaler of the channel delay or drop edges: both are in the block file and have to work, or a glitch test passes for the wrong reason.
