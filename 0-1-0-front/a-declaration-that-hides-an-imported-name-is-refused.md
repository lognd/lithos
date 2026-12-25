+++
id = "01MAP4Z9C8X65KQFNK22ZWMHE7"
title = "A declaration that hides an imported name is refused"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:10Z"
updated = "2026-12-25T08:27:10Z"
idempotency_key = "plan-1-0-F-099"
aliases = ["plan F-099"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/check/mod.rs", "conformance/lithos/R20202_import_shadowed"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z7A1CEHQCR46RVWH9X8C"

[[acceptance]]
text = "`let board = board.reset_cause;` beside `use .. as board;` is R20202 at `board`, naming the `use` line; the same for a task, a parameter and a second `use` with that alias. Today it is accepted."
bound = false
+++

Part of: A name means one thing, and an unknown one is answered with the nearest.

Rules: lithos 4.11 (R20202); N14-L358.

Red test: conformance/lithos/R20202_import_shadowed.

Codes: R20202.

The same table of names as ~VWH9X8C (F-094), with the alias of each `use` line in it.
