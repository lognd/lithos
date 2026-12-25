+++
id = "01MAP51ZRGPY5DQNNCVXSJ5DKJ"
title = "An array in RAM is written, read and walked"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:38Z"
updated = "2026-12-25T08:28:38Z"
idempotency_key = "plan-1-0-N-043"
aliases = ["plan N-043"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50PXKFNVM6WSR01VPXE3D"

[[links]]
kind = "blocked-by"
target = "01MAP50QFCWNEH9EK1951KR86F"

[[links]]
kind = "blocked-by"
target = "01MAP51VXXH3VP5Y2HFBSDK56A"

[[links]]
kind = "blocked-by"
target = "01MAP51YWS3QSXX4KNR7PPXC30"

[[acceptance]]
text = "`static ring: [16]u16 = .zero; ring[i] = x; i = (i + 1) % 16;` and `for v in ring { .. }` build, take 32 bytes and equal a model on 10,000 random steps; the walk has no bounds check in its code."
bound = false
+++

Part of: What a test proves is used, and nothing more.

Rules: 14.0.

Red test: quartzite-mid::body::a_ring_equals_its_model.

Read and write by a proved index (Q45302 is raised by the M1 ticket for constant tables). quad_fc and grow_node keep frames and samples in arrays.
