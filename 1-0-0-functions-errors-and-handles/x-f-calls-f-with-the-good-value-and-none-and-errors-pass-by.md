+++
id = "01MAP55CG98SQF2RATT9BK39W4"
title = "`x !> f` calls `f` with the good value, and `none` and errors pass by to the end of the chain"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54RZ8JEKNWFW2RW25X543"
reporter = "logandapp"
created = "2026-12-25T08:30:30Z"
updated = "2026-12-25T08:30:30Z"
idempotency_key = "plan-1-0-E-302"
aliases = ["plan E-302"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[links]]
kind = "blocked-by"
target = "01MAP52658TYZZZ3SVS03B5E47"

[[links]]
kind = "blocked-by"
target = "01MAP55599TC8933DV5PJ58T15"

[[acceptance]]
text = "`x !> f !> g` equals the nested `match` for every input of a table of 20 rows; the type of the chain has one `none` and the union of the error sets; a chain that can fail and is not handled is Q25802 or Q45801 as any other call."
bound = false
+++

Part of: A chain is read from left to right and hides no error.

Rules: 15.3; 23.1.

Red test: quartzite-mid::body::a_failing_chain_is_nested_matches.

`x !> f` is: match x, ok(v) gives f(v), every other case is handed on. No payloads (E-Q5), so a case is one number.
