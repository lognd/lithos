+++
id = "01MAP4Z26V1A9TQFPCM7SCTXGR"
title = "Pin ranges and pin groups of a part file give one row for each pin"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:03Z"
updated = "2026-12-25T08:27:03Z"
idempotency_key = "plan-1-0-U-014"
aliases = ["plan U-014"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-front/tests/facet_groups.rs"]
scope = ["crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-board/src/facet_consistency.rs", "crates/cuprite/cuprite-front/tests/facet_groups.rs"]

[[acceptance]]
text = "`pa[0..=3]: { pads: [10, 11, 12, 13] }` gives four pins with one pad each; `groups: { io: { pins: [pa[0..=15]], drive: push_pull, supply: vdd } }` gives its rows to sixteen pins; a field of the pin itself wins; two groups that state one field for one pin are C51301; a range whose pad list has another length is refused at the list."
bound = false
+++

Part of: cup reads every number of a part file and of a board that one of its rules needs.

Rules: 7.3b lines 196 to 206 (N14-C123).

Red test: cuprite-front::facet_groups::a_range_and_a_group_give_one_row_per_pin.

Without it the part file of a 64 pin processor repeats one row fifty times. Expand before the facet is hashed, so that both spellings give one hash.
