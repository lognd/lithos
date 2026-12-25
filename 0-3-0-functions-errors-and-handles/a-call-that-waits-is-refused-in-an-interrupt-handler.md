+++
id = "01MAP52EKWRG87N2YJJSATQ4P7"
title = "A call that waits is refused in an interrupt handler"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:54Z"
updated = "2026-12-25T08:28:54Z"
idempotency_key = "plan-1-0-E-052"
aliases = ["plan E-052"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "conformance/quartzite/Q34001*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEW94TKA5DH9WHZZ0FA8"

[[links]]
kind = "blocked-by"
target = "01MAP4ZMSYHANR9R4A6R9ASYMH"

[[links]]
kind = "blocked-by"
target = "01MAP52ADYK19Q9VB2BZJTSSR6"

[[acceptance]]
text = '`out.print("x")` in a function that `board.btn.falling -> on_btn(tx)` starts is Q34001 at `print`; the stub __print_in_handler is full, and the base case passes as soon as `await` is read.'
bound = false
+++

Part of: Whether a function waits is known where it is called.

Rules: 15.1; 20.2.

Red test: conformance/quartzite/Q34001_effect_waits_in_interrupt__print_in_handler.

Codes: Q34001.

A function that an arrow starts has the class `interrupt`, written or not (15.1, N14-Q191). A loop without a bound in a handler is refused at the loop by area C, not here (E-Q12).
