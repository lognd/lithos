+++
id = "01MAP52X0FA5TBD9EX474FY6ZJ"
title = "shared q: queue<T, N> has push, pop, push_overwrite, is_empty, is_full and len"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:08Z"
updated = "2026-12-25T08:29:08Z"
idempotency_key = "plan-1-0-C-062"
aliases = ["plan C-062"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/queue.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/queue.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50PXKFNVM6WSR01VPXE3D"

[[links]]
kind = "blocked-by"
target = "01MAP51YKDD7KM8H9RAFVGCJE8"

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[acceptance]]
text = "A fast task pushes bytes and a slow one pops them in order. `push` on a full queue gives none and keeps the elements; `push_overwrite` drops the oldest one. Each call is one masked region at the ceiling of the queue."
bound = false
+++

Part of: Data that contexts share is whole, fresh and touched for a bounded time.

Rules: 21.1.

Red test: quartzite-mid::queue.rs::a_full_queue_keeps_its_elements.

One lowering, no lock-free form. No `peek`: it hands out a pointer into a queue whose lock has ended. A handle is no element of a queue (Q20001).
