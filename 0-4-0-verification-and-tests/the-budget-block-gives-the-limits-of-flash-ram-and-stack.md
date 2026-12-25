+++
id = "01MAP54HDDKHZN37R89TSW9RNC"
title = "The budget block gives the limits of flash, RAM and stack that the size checks compare"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:30:02Z"
updated = "2026-12-25T08:30:02Z"
idempotency_key = "plan-1-0-V-087"
aliases = ["plan V-087"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-front/src/items/budget.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/tests/items.rs", "crates/quartzite/quartzite-front/src/items/budget.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEKF75F4Y1S4MQXCES50"

[[links]]
kind = "blocked-by"
target = "01MAP4ZXY1PGR16QVT01D40HSR"

[[links]]
kind = "blocked-by"
target = "01MAP534WFKTJ3H396DDRVXPCE"

[[acceptance]]
text = "`budget { flash: 8KiB, ram: 1KiB, stack: 512B }` in uno_button sets the limits of Q88101 and Q98001, and the table of the report shows them. Without the block the sizes of the part are the limits; each other key of 27.1 is refused as reserved."
bound = false
+++

Part of: Claims and waivers are counted, dated and answered by one thing each.

Rules: 27.1.

Red test: quartzite-front::items::the_budget_block_gives_the_limits.

`budget` as an item is not read today; `budget` as a clause of a run line (items/task.rs) is something else and stays. RAM and stack overlap on the ATmega: RAM counts the stack.
