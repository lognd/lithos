+++
id = "01MAP4Z0TA1Z1SV94VQ56HYW44"
title = "One exact reader turns every quantity text of a board or part file into a range"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:01Z"
updated = "2026-12-25T08:27:01Z"
idempotency_key = "plan-1-0-U-011"
aliases = ["plan U-011"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/quantity.rs", "creates:crates/cuprite/cuprite-board/tests/quantity.rs"]
scope = ["crates/cuprite/cuprite-board/src/one_shot_solve.rs", "crates/cuprite/cuprite-board/src/transfer.rs", "crates/cuprite/cuprite-board/src/pull_limits.rs", "crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cuprite-board/src/quantity.rs", "crates/cuprite/cuprite-board/tests/quantity.rs"]

[[acceptance]]
text = "`2.2kohm +/- 1%` is 2178..=2222 ohm, `100nF.tol(-20%, +10%) ~ uniform` is 80..=110 nF, `>= 1.5A`, `0pF..=10pF` and `{ lo: -0.3V, hi: 0.3V, hi_from: vdd }` read exactly; a text it cannot read comes back with its place, never as zero. one_shot_solve.rs and transfer.rs use it and lose their own readers."
bound = false
+++

Part of: cup reads every number of a part file and of a board that one of its rules needs.

Rules: 7.3 Quantities; 7.3b.

Red test: cuprite-board::quantity::every_quantity_text_of_the_ten_examples_reads_exactly.

Two private readers exist: one_shot_solve.rs:22 and transfer.rs:73. Use Exact and UnitTable. A text after `~` is a distribution and bounds nothing: drop it. Percent is relative to the nominal value.
