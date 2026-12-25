+++
id = "01MAP51XKYK61NYXQFVRPJPMNS"
title = "An enum is a type of a static, a shared object, a parameter and a layout field"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:36Z"
updated = "2026-12-25T08:28:36Z"
idempotency_key = "plan-1-0-N-069"
aliases = ["plan N-069"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/tests/enums.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "examples/quad_fc/firmware/prelude.qz", "examples/quad_fc/firmware/fc.qz", "crates/quartzite/quartzite-front/tests/enums.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50PXKFNVM6WSR01VPXE3D"

[[acceptance]]
text = "quad_fc writes `enum Mode: u2 { off, armed, failsafe }` and `shared mode: Mode = .off;` in place of its `i32`, sets `.failsafe` and tests `m == .armed`; a number stored into it is R25301 and an unknown member R20201 with the nearest name."
bound = false
+++

Part of: A state has a name and a frame of bytes has a shape.

Rules: 6.1; 3.1.

Red test: quartzite-front::enums::a_mode_is_an_enum_not_a_number.

An enum item is exit 3 today. `Ty` in types.rs has no place for a named type. apogee_fc keeps its flight phase in a `u8` for the same reason.
