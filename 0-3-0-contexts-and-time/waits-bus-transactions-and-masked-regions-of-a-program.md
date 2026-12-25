+++
id = "01MAP531Y8QPED1B1XNE7SF84J"
title = "Waits, bus transactions and masked regions of a program appear in its response-time table"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:13Z"
updated = "2026-12-25T08:29:13Z"
idempotency_key = "plan-1-0-C-084"
aliases = ["plan C-084"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/qz/tests/report.rs", "crates/quartzite/qz/src/report.rs", "crates/quartzite/quartzite-mid/tests/graph.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZF5C9Q81QJ3QYHTV3542"

[[links]]
kind = "blocked-by"
target = "01MAP4ZK3VF9PBHGZVWT4XJR5W"

[[links]]
kind = "blocked-by"
target = "01MAP514N0ZHKRB5XWXVTDFRRP"

[[links]]
kind = "blocked-by"
target = "01MAP51YKDD7KM8H9RAFVGCJE8"

[[links]]
kind = "blocked-by"
target = "01MAP52HYFE7JDCZC9J63MJWG3"

[[acceptance]]
text = "The table of quad_fc names for each row its waits with their limits, the longest section below it and the transaction that can hold it up. A transaction of 900 us of a slow task on the bus of the 1 ms loop makes the loop miss: Q34501 with the name of the bus."
bound = false
+++

Part of: Each number of the response-time table comes from the program or from its code.

Rules: 21.3a.

Red test: qz::report.rs::a_waiting_task_prints_its_waits_and_sections.

The solver of 21.3a exists by then; this ticket fills the terms of each context record from its body: waits, sections, ceilings. Compare the terms with the vectors of 21.3a, not only the result.
