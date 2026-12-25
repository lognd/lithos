+++
id = "01MAP50V3NTRPA7NQY1Y85ZHVG"
title = "The advanced timer drives three half bridges with dead time, centre count and repetition"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:01Z"
updated = "2026-12-25T08:28:01Z"
idempotency_key = "plan-1-0-V-021"
aliases = ["plan V-021"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/timer.rs", "creates:crates/quartzite/quartzite-world/tests/tim_advanced.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/timer.rs", "crates/quartzite/quartzite-world/tests/tim_advanced.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZHCWGRJ9BENJ65GNDS2T"

[[acceptance]]
text = "For every duty from 0 to 88 percent the high and the low gate of a leg are never on together, and each gap lasts 95 to 105 ns. With repetition count 1 the update comes once in a period, at the valley; probes read the pins after polarity."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: 5.1a; 12.2.

Red test: quartzite-world::tim_advanced::two_gates_of_a_leg_are_never_on_together.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

DTG has four ranges with different steps. `qz check` prints the counts below which no pulse comes out: the model has to agree with that line. 0 and 100 percent hold the pin without a spike.
