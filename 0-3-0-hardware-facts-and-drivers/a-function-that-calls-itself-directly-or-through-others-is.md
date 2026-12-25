+++
id = "01MAP5X5GMPFT78J7WR7CKXWVT"
title = "A function that calls itself, directly or through others, is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:29Z"
updated = "2026-12-25T08:43:29Z"
idempotency_key = "plan-1-0-H-251"
aliases = ["plan H-251"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q38001*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP51ZEZAR3GT3EWTJBDA0MV"

[[acceptance]]
text = "`fn a() { b(); } fn b() { a(); }` is Q38001 at the call that closes the ring, and the message prints the ring; a function that two tasks call is no ring; the full case runs on both sides; the stack bound of B-094 gets a call graph without a ring."
bound = false
+++

Part of: What a program keeps outlives a reset or a power cut, and no function calls itself.

Rules: 24.2; 24.3.

Red test: conformance/quartzite/Q38001_recursion_in_firmware.

Codes: Q38001.

The case is full and no crate has the check. Put it where the call graph is built (quartzite-mid/src/graph). Handlers, drivers and functions of packages count as well. For ~WG8TNGC (E-018).
