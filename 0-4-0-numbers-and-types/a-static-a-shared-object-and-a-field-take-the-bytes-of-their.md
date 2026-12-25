+++
id = "01MAP54M22XVFDCHVCKGS67E7B"
title = "A static, a shared object and a field take the bytes of their own type"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54KK7JQ7QHQJ90WVZ8NPJ"
reporter = "logandapp"
created = "2026-12-25T08:30:05Z"
updated = "2026-12-25T08:30:05Z"
idempotency_key = "plan-1-0-N-029"
aliases = ["plan N-029"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZJTM03SZJ7BWTX4X67K2"

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[links]]
kind = "blocked-by"
target = "01MAP50PXKFNVM6WSR01VPXE3D"

[[links]]
kind = "blocked-by"
target = "01MAP53X42G34AJN4BCGV8PVHS"

[[acceptance]]
text = "In the map of the image a `bool` and a `u8` take 1 byte, a `u16` 2 and a `u64` 8, and the statics of uno_button take the sum that the report prints."
bound = false
+++

Part of: A value enters a place whole or by a written word.

Rules: 24.3; 4.1.

Red test: quartzite-mid::body::a_static_has_the_width_of_its_type.

`state_bytes` in body/mod.rs returns 4 for any number; an ATmega328P has 2 KB. A shared `u16` cannot be read today because the back end has no 16-bit load.
