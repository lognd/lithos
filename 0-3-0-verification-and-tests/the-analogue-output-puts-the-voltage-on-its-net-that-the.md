+++
id = "01MAP53S5SPYM75JFP8G9DCASX"
title = "The analogue output puts the voltage on its net that the program wrote"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:37Z"
updated = "2026-12-25T08:29:37Z"
idempotency_key = "plan-1-0-V-045"
aliases = ["plan V-045"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/dac.rs", "creates:crates/quartzite/quartzite-world/tests/dac.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/dac.rs", "crates/quartzite/quartzite-world/tests/dac.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[acceptance]]
text = "The light dimmer of grow_node shows half of the reference on net `led_ctl` for half scale, within one count. A write of the holding register shows after one clock without a trigger, and only at the trigger with one."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 5.1a.

Red test: quartzite-world::dac::half_scale_is_half_the_reference.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The pin has to be in analogue mode; in any other mode the net stays with the digital output, and the test has to see that.
