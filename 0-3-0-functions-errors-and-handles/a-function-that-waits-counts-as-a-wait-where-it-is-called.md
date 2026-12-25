+++
id = "01MAP53KKAFPG5E2GS0S46W3XM"
title = "A function that waits counts as a wait where it is called, however deep the wait stands"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:32Z"
updated = "2026-12-25T08:29:32Z"
idempotency_key = "plan-1-0-E-055"
aliases = ["plan E-055"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/qz/src/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP521G7NSA7ZYNSYS8E44CS"

[[links]]
kind = "blocked-by"
target = "01MAP52EKWRG87N2YJJSATQ4P7"

[[acceptance]]
text = "When `show` calls `line` and `line` calls `out.print(..)`, then `show(&mut out)` is Q34006 in a lock and Q34001 in a handler, and the message names the chain show, line, print; the report says of each function whether it waits."
bound = false
+++

Part of: Whether a function waits is known where it is called.

Rules: 15.1.

Red test: quartzite-mid::graph::a_wait_three_calls_down_is_refused_in_a_lock.

Least fixpoint over the calls: a function waits when an operation or a callee of it waits. The calls have no cycle (Q38001). The end of the hidden wait is what the response time of area C needs too.
