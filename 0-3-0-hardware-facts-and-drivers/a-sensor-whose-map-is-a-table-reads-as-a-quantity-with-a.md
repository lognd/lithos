+++
id = "01MAP5X123VXDKJXZWVR8WN4D9"
title = "A sensor whose map is a table reads as a quantity with a bound"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:25Z"
updated = "2026-12-25T08:43:25Z"
idempotency_key = "plan-1-0-H-157"
aliases = ["plan H-157"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/board/transfer.rs", "crates/quartzite/quartzite-mid/src/body/sense.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52EX1PKXJXE9B3T1D5HDC"

[[links]]
kind = "blocked-by"
target = "01MAP5WKNYN6P3C5W93VEP40FG"

[[acceptance]]
text = "The heater probe of grow_node reads as a temperature: at each of 4,096 counts the result holds the exact value of chain and table, its bound covers the tolerance of probe and divider, and a count outside the table is `none`; the test `t.hi < 80degC` uses the upper end."
bound = false
+++

Part of: A converter gives readings whose bound holds, at the instant that the program names.

Rules: 12.1; 12.2.

Red test: quartzite-mid::body::every_count_of_the_probe_lies_in_its_bound.

~S8E10ST (U-076) writes one row for each temperature into the netlist; between two rows the value lies between their ends. The map of today is a straight line (body/sense.rs, `Affine`). Halving finds one of 40 rows in 6 steps. Test with exact fractions.
