+++
id = "01MAP50DX0P4RR8PG1W1KSZXQD"
title = "A number type that is not built yet is called not built, never unknown"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 1
parent = "01MAP4Z7WEFRGT0HZ5J31HK596"
reporter = "logandapp"
created = "2026-12-25T08:27:47Z"
updated = "2027-01-02T10:25:14Z"
idempotency_key = "plan-1-0-N-004"
aliases = ["plan N-004"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/tests/items.rs"]

[[acceptance]]
text = "`u32`, `i64`, `f32` and `be16` as the type of a const, a parameter, a shared object and a layout field end in exit 3 with the name of the type; `uint8_t`, `float` and `int` are R20201 with `u8`, `f32` and `i32` as the fix."
bound = true
+++

Part of: The first programs can write the numbers of their first page.

Rules: 3.1; 4.1; 9.1.

Red test: quartzite-front::items::an_unbuilt_number_type_is_not_unknown.

Today the first four are R20201 `name_unresolved` with exit 1: a right program is called wrong. Start at `resolve_type_names` in items/mod.rs and `STD_TYPES` in decl.rs. If area F has a spelling code for C names, use it.
