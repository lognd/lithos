+++
id = "01MAP53B561FDS3NZMCG3EB50M"
title = "A function written `inside interrupt` is started by an arrow and by nothing else"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:23Z"
updated = "2026-12-25T08:29:23Z"
idempotency_key = "plan-1-0-E-053"
aliases = ["plan E-053"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q34030*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP520MKXY8B38AEGZMH2NGA"

[[links]]
kind = "blocked-by"
target = "01MAP52EKWRG87N2YJJSATQ4P7"

[[acceptance]]
text = "`fn on_btn(led: Pin[Output]) inside interrupt` called from a task is Q34030 at the call and the message names both; a function without the clause may be called from both; the case is full."
bound = false
+++

Part of: Whether a function waits is known where it is called.

Rules: 15.1.

Red test: conformance/quartzite/Q34030_context_class_not_admitted.

Codes: Q34030.

1.0 has the one class `interrupt`; the button program of First programs writes it. Every other class word ends with the tier code (E-226).
