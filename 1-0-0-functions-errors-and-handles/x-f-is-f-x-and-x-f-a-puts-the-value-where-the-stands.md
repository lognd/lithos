+++
id = "01MAP55599TC8933DV5PJ58T15"
title = "`x |> f` is `f(x)`, and `x |> f(a, $)` puts the value where the `$` stands"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54RZ8JEKNWFW2RW25X543"
reporter = "logandapp"
created = "2026-12-25T08:30:22Z"
updated = "2026-12-25T08:30:22Z"
idempotency_key = "plan-1-0-E-301"
aliases = ["plan E-301"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-front/tests/items.rs", "conformance/quartzite/Q25801*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP520MKXY8B38AEGZMH2NGA"

[[links]]
kind = "blocked-by"
target = "01MAP52CWEJKP6SEGY336MC4B9"

[[acceptance]]
text = "A chain of three plain steps gives the code of the three nested calls, byte for byte; a step with two parameters and no `$` is Q20327 at the step; a value that can fail in front of `|>` is Q25801 with `!>` as the fix."
bound = false
+++

Part of: A chain is read from left to right and hides no error.

Rules: 15.3.

Red test: quartzite-mid::body::a_plain_chain_is_nested_calls.

Codes: Q25801.

Ruling E-Q9. Read as a rewriting of the typed tree before typing: no node of its own. The value in front is computed first, then the steps in order. A step may have effects: the order is fixed.
