+++
id = "01MAP50103KYP0X8G599HNQHVM"
title = "A reading or a result that can fail and is not handled is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:27:34Z"
updated = "2026-12-25T08:27:34Z"
idempotency_key = "plan-1-0-E-041"
aliases = ["plan E-041"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/tests/outcome.rs", "conformance/quartzite/Q45801_fallible_unconsumed/**"]

[[acceptance]]
text = "In adc_batt a task with `let v = batt.read();` and no use of v is Q45801 at `batt.read()`; so is one where only one branch of an `if` handles v; with a handler right behind the read it is accepted; the case is full."
bound = false
+++

Part of: Every error is handled, passed on or listed; none is dropped in silence.

Rules: 23.1.

Red test: conformance/quartzite/Q45801_fallible_unconsumed.

Codes: Q45801.

Today `qz check` ends with exit 0 on it. G11 wants a handler on each way out of the block, so a `return` in front of the handler counts too (E-Q11). With Release 7 the handler of a reading is `catch`.
