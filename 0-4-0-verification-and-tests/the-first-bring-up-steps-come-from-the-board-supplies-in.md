+++
id = "01MAP54EPVZKTWB71YTFRB1Q14"
title = "The first bring-up steps come from the board: supplies in order, flash, reset, identity"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:59Z"
updated = "2026-12-25T08:29:59Z"
idempotency_key = "plan-1-0-V-104"
aliases = ["plan V-104"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/src/bench.rs", "creates:crates/quartzite/qz/tests/bench.rs"]
scope = ["docs/spec/cuprite/7_15_bring_up_plan.md", "crates/quartzite/qz/src/bench.rs", "crates/quartzite/qz/tests/bench.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZNN2TS0CWFTS2B5K7YFF"

[[links]]
kind = "blocked-by"
target = "01MAP4ZWSVVZQ69R56M64F35PX"

[[links]]
kind = "blocked-by"
target = "01MAP4ZZ1XCVWQW92G7W8XC73V"

[[acceptance]]
text = "For sensor_board the plan is: resistance of each supply to ground, each supply in the order of its source with its band, flash and verify, reset cause `power_on`, identity where the board states one, then the steps of the program. A net without a test point says so in its step."
bound = false
+++

Part of: The bring-up of a board is a list of steps, and each run leaves a record.

Rules: 28.4; cuprite 7.15.

Red test: qz::bench::the_plan_of_sensor_board_is_the_golden_list.

Rulings: V-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

The band of a supply is the worst case that cup derived, not nominal plus some percent. Order: a supply comes after the one that feeds it; two with the same source in the order of the file.
