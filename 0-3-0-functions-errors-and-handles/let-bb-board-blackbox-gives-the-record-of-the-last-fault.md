+++
id = "01MAP533PBJ3EPN0B3B31T0MTX"
title = "`let bb = board.blackbox;` gives the record of the last fault once"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:15Z"
updated = "2026-12-25T08:45:25Z"
idempotency_key = "plan-1-0-E-117"
aliases = ["plan E-117"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "crates/quartzite/quartzite-front/tests/items.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZW7EVWABJGAPQY4JZ0DM"

[[links]]
kind = "blocked-by"
target = "01MAP52KE95R90RXHPCPV7KA34"

[[acceptance]]
text = "After a fault `bb` has its kind, its number and its address and a `match` takes it apart; after the next reset and after a cold start it is `none`; a program without the line has not one word of RAM more."
bound = false
+++

Part of: A fault makes the pins safe, keeps its cause and resets the part, on each of the four processors.

Rules: 23.3.

Red test: quartzite-mid::runtime::the_black_box_is_read_once_after_a_fault.

P: grow_node keeps fault records; it stores this one in its journal (area H). `?BlackBox` is `none` when mark or sum is wrong (N14-Q200). Startup copies the record and clears the mark. The fields are those of page 14, part 7: kind, number, open, address, caller, status, image.
