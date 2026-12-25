+++
id = "01MAP52KE95R90RXHPCPV7KA34"
title = "`match` on an outcome has an arm for `ok(v)`, one for `none` and one for each error"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:59Z"
updated = "2026-12-25T08:28:59Z"
idempotency_key = "plan-1-0-E-044"
aliases = ["plan E-044"]
labels = ["1.0", "area-e", "creates:conformance/quartzite/Q25831_match_case_missing__error/**"]
scope = ["crates/quartzite/quartzite-front/src/outcome/arms.rs", "crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-front/tests/outcome_arms.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "conformance/quartzite/Q25831_match_case_missing__error/**"]

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[links]]
kind = "blocked-by"
target = "01MAP52CJQ7WWGNKY31PJC5BNX"

[[acceptance]]
text = "`match read(raw) { ok(v) => v, error.Timeout => 1, error.Crc => 2 }` gives the table values; without the Crc arm it is refused and the message names `error.Crc`; `none` is asked for exactly when the type has a leading `?`."
bound = false
+++

Part of: Every error is handled, passed on or listed; none is dropped in silence.

Rules: 23.1; 15.5.

Red test: quartzite-front::outcome_arms::a_match_that_leaves_out_an_error_names_it.

Rulings: E-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

outcome/arms.rs reads the arms and types nothing. This is the one way to take a `?T!E` apart in place (Q25818 of Release 7). An arm that leaves (`return`, `continue`) gives no value.
