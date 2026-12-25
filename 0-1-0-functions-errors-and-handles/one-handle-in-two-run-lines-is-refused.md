+++
id = "01MAP501V5QGTJTQJX90ZJDYTF"
title = "One handle in two run lines is refused"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:27:35Z"
updated = "2026-12-25T08:27:35Z"
idempotency_key = "plan-1-0-E-061"
aliases = ["plan E-061"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q43001*/**"]

[[acceptance]]
text = "`run fade(led) every 100ms ..; run fade(led) every 200ms ..;` is Q43001 at the second `led` and names the first place; today `qz check` ends with exit 0. The stub __handle_passed_to_two_runs is full."
bound = false
+++

Part of: A port, a buffer or a ring is in one place at a time, and text goes out of a port.

Rules: 19.1.

Red test: quartzite-mid::graph::one_handle_in_two_run_lines_is_q43001.

Codes: Q43001.

one_owner in graph/mod.rs looks at net arguments (`board.led`) only and lets a `let` handle pass twice: two tasks then write one duty. A sensor in two tasks is Q43004 of area H.
