+++
id = "01MAP50YAS2C2KQZF43QD7X7WD"
title = "A reading, a field and a call result are numbers in every expression"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:04Z"
updated = "2026-12-25T08:28:04Z"
idempotency_key = "plan-1-0-N-019"
aliases = ["plan N-019"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/src/items/sense.rs", "crates/quartzite/quartzite-mid/src/body/field.rs", "crates/quartzite/quartzite-mid/src/body/compare.rs", "crates/quartzite/quartzite-mid/src/body/call.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[acceptance]]
text = "`if i.d > 1A and i.q > 1A`, `let e = rf.id - i.d;`, `last = i.q;`, `f(x) > 3` and `heater.duty(u)` with the result `u` of a `pid` build, and the LIR interpreter gives the exact value on 1,000 inputs each."
bound = false
+++

Part of: Every expression is read once, typed once and lowered once.

Rules: 10.1; 12.1; 21.1.

Red test: quartzite-mid::body::a_field_is_an_operand.

Each of the five is exit 3 today: rich.rs keeps handle values apart from numbers. After this ticket `Rich` holds handles only. grow_node heats by a fixed band because its `pid` cannot reach a single channel.
