+++
id = "01MAP53KWS59V05XCY9WFKNPFE"
title = "`panic(.name)` stops the program at this place with a name that the report knows"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:32Z"
updated = "2026-12-25T08:29:32Z"
idempotency_key = "plan-1-0-E-121"
aliases = ["plan E-121"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51ZEZAR3GT3EWTJBDA0MV"

[[links]]
kind = "blocked-by"
target = "01MAP53BEK6V6Y1WPN0V57DJYC"

[[acceptance]]
text = "`panic(.dma_transfer);` in a handler ends in the panic path with the number of its site and the report prints `.dma_transfer` beside that number; a function may end in it without a value."
bound = false
+++

Part of: A fault makes the pins safe, keeps its cause and resets the part, on each of the four processors.

Rules: 23.2.

Red test: quartzite-mid::body::a_fault_by_name_ends_in_the_panic_path.

A handler cannot pass an error on (Q34707), so this is its one honest answer to a broken premise. The type is `noreturn`.
