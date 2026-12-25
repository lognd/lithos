+++
id = "01MAP529J43D0N55NFFWMXJ79E"
title = "`defer` and `errdefer` run on the ways out that they name, the latest first"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:48Z"
updated = "2026-12-25T08:28:48Z"
idempotency_key = "plan-1-0-E-046"
aliases = ["plan E-046"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[links]]
kind = "blocked-by"
target = "01MAP520XQQ3GRZ2RH0BM74W1W"

[[links]]
kind = "blocked-by"
target = "01MAP52658TYZZZ3SVS03B5E47"

[[acceptance]]
text = "For a body with two blocks, a `defer` in each, one `errdefer`, an early `return`, a `try` that fails and a wait that is stopped, the marks that the cleanups write come in the order of 19.1a on each way out."
bound = false
+++

Part of: Every error is handled, passed on or listed; none is dropped in silence.

Rules: 23.1; 19.1a.

Red test: quartzite-mid::body::cleanups_run_in_the_order_of_19_1a.

R8-4 checks cleanups and makes no code. A cleanup is copied to each way out, inner block first; `errdefer` runs on an error and on a stopped wait, not on `none`. A fault runs none of them (23.1).
