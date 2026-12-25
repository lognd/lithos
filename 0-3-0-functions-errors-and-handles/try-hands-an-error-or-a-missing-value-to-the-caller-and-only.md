+++
id = "01MAP52658TYZZZ3SVS03B5E47"
title = "`try` hands an error or a missing value to the caller, and only one that the signature has"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:45Z"
updated = "2026-12-25T08:28:45Z"
idempotency_key = "plan-1-0-E-042"
aliases = ["plan E-042"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/outcome.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/fnlower.rs", "crates/quartzite/qz/tests/fn_cases_full.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[acceptance]]
text = "`let v = try fetch(b);` goes on with the value or returns the error or the none as it came, by a table in the interpreter; the cases Q25805, Q25806 and Q25807 pass on both sides, each with its edit."
bound = false
+++

Part of: Every error is handled, passed on or listed; none is dropped in silence.

Rules: 15.5.

Red test: conformance/quartzite/Q25805_try_member_not_in_set.

Codes: Q25805 Q25806 Q25807.

The operand of `try` is the whole expression to its right, `within d` included. The case word is returned as it is. In a handler none of the three applies: that is Q34707 of area C.
