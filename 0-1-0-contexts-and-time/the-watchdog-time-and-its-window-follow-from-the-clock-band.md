+++
id = "01MAP4ZRD098XXANFSA424Q9WX"
title = "The watchdog time and its window follow from the clock band and are in the image"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:25Z"
updated = "2026-12-25T08:27:25Z"
idempotency_key = "plan-1-0-C-112"
aliases = ["plan C-112"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-front/src/facts/**", "conformance/quartzite/Q33108_*/**", "crates/quartzite/quartzite-mid/tests/runtime.rs", "examples/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZPFF117E8SYJ0V4J1D81"

[[acceptance]]
text = "For `every 250ms window 50%`, an LSI of 29.5 to 34 kHz and 0.2 ms for jitter and response of the tick, the load is between 8,507 and 14,738 clocks and the window register holds half of it. A root for which no load fits is Q33108 with both limits."
bound = false
+++

Part of: The watchdog bites a stuck program in the printed time and never a healthy one.

Rules: 21.4.

Red test: quartzite-mid::runtime.rs::the_window_register_holds_the_computed_value.

Codes: Q33108.

Rulings: C-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

`root_start` takes 17,000 clocks (twice the period) and drops the window without a word. With that load the window opens at 288 ms on a slow clock and the kick at 250 ms would reset a healthy motor. First kick one period after the start.
