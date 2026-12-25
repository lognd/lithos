+++
id = "01MAP50HSMVKT38Q9Q848R6AEY"
title = "One record of a typed body is frozen for tasks, handlers, functions and constants"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:27:51Z"
updated = "2026-12-25T08:27:51Z"
idempotency_key = "plan-1-0-N-010"
aliases = ["plan N-010"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/freeze.rs", "crates/quartzite/quartzite-mid/tests/freeze.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[acceptance]]
text = "types.rs holds one `Body` with places, numbers (rational range, step, kind, bound), expressions and statements, and the freeze tests of front and mid pin it; the test prints the body of examples/blinky and compares it with a checked text."
bound = false
+++

Part of: Every expression is read once, typed once and lowered once.

Rules: 3.1; 7.1; 8.1.

Red test: quartzite-front::freeze::typed_body.

Rulings: N-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Grow `FnIr` and its evaluator items/fneval.rs, not `Expr`: they are exact already. The width of a machine word is no part of the record, the lowering picks it.
