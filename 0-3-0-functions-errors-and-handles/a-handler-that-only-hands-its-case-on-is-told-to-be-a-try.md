+++
id = "01MAP52TDM1264NWFWYM27YE5B"
title = "A handler that only hands its case on is told to be a `try`"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:06Z"
updated = "2026-12-25T08:29:06Z"
idempotency_key = "plan-1-0-E-045"
aliases = ["plan E-045"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/outcome/arms.rs", "crates/quartzite/quartzite-front/src/items/rich.rs", "conformance/quartzite/_pending/Q25829*/**", "crates/quartzite/qz/tests/fn_cases_full.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52658TYZZZ3SVS03B5E47"

[[links]]
kind = "blocked-by"
target = "01MAP52CWEJKP6SEGY336MC4B9"

[[links]]
kind = "blocked-by"
target = "01MAP52KE95R90RXHPCPV7KA34"

[[acceptance]]
text = "The pending cases of Q25829 without a lambda are full and pass on both sides: `orelse return none`, its block form, and a `match` whose arms all hand on, in a function and in a task."
bound = false
+++

Part of: Every error is handled, passed on or listed; none is dropped in silence.

Rules: 15.5.

Red test: conformance/quartzite/_pending/Q25829_orelse_is_try.

Codes: Q25829.

The case __lambda goes with the lambda (E-Q9). `orelse return;`, `orelse return error.X` and a handler that does anything first stay legal.
