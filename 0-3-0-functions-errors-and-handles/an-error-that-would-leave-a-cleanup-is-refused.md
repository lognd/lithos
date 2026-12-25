+++
id = "01MAP52W4YRB62SHVNNRY6DVWV"
title = "An error that would leave a cleanup is refused"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:08Z"
updated = "2026-12-25T08:29:08Z"
idempotency_key = "plan-1-0-E-047"
aliases = ["plan E-047"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/tests/outcome.rs", "conformance/lithos/R25816_error_in_cleanup/**"]

[[links]]
kind = "blocked-by"
target = "01MAP520XQQ3GRZ2RH0BM74W1W"

[[links]]
kind = "blocked-by"
target = "01MAP529J43D0N55NFFWMXJ79E"

[[links]]
kind = "blocked-by"
target = "01MAP52CWEJKP6SEGY336MC4B9"

[[acceptance]]
text = "`errdefer { try f.erase(3); }` is R25816 at `try` with a handler as the edit; the same call with a `catch` that ends in the block is accepted; the stub conformance/lithos/R25816_error_in_cleanup is full."
bound = false
+++

Part of: Every error is handled, passed on or listed; none is dropped in silence.

Rules: 23.1.

Red test: conformance/lithos/R25816_error_in_cleanup.

Codes: R25816.

Release 8 brings only the case __return (a `return`, `break` or `continue` out of a cleanup). A result that a cleanup leaves unhandled is Q45801.
