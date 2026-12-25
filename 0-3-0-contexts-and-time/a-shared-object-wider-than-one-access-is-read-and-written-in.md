+++
id = "01MAP51YKDD7KM8H9RAFVGCJE8"
title = "A shared object wider than one access is read and written in one masked region"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:37Z"
updated = "2026-12-25T08:28:37Z"
idempotency_key = "plan-1-0-C-061"
aliases = ["plan C-061"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/shared_wide.rs"]
scope = ["crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/quartzite-mid/tests/shared_wide.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YYXKKWSGMG2P1X96DZ4A"

[[acceptance]]
text = "`shared fix: Fix` of 12 bytes is copied in and out under the ceiling of its users, and a more urgent context that writes at any instruction of the reader never shows half a value. An object of 4 bytes keeps its plain load and store."
bound = false
+++

Part of: Data that contexts share is whole, fresh and touched for a bounded time.

Rules: 21.1.

Red test: quartzite-mid::shared_wide.rs::a_reader_never_sees_half_a_write.

`build` in shared.rs refuses an object wider than atomic_width today, and a test of graph.rs asserts that refusal: change it. The copy is a masked region with a time, so it enters the table.
