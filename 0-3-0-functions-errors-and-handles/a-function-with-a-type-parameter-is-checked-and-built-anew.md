+++
id = "01MAP522MYENAQXAX2NSJB74W7"
title = "A function with a type parameter is checked and built anew for each type that it is called with"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:41Z"
updated = "2026-12-25T08:28:41Z"
idempotency_key = "plan-1-0-E-021"
aliases = ["plan E-021"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/qz/tests/fn_cases_full.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50NNNFC3R0T9RJKBT9SK5"

[[links]]
kind = "blocked-by"
target = "01MAP521G7NSA7ZYNSYS8E44CS"

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[links]]
kind = "blocked-by"
target = "01MAP5222H9S8S4K8KF37V34QA"

[[acceptance]]
text = "`fn upto<T>(x: T, hi: T) -> T { if x > hi { hi } else { x } }` called with `mV<u16>` and with `i32` gives two units with the values of their tables; a body that does not fit one of the types is refused at its line and the message names the call; both sides of Q25810 pass."
bound = false
+++

Part of: A function has branches, loops, calls and handles, and a call is what the header says.

Rules: 15.1; 15.5.

Red test: quartzite-mid::graph::a_function_with_a_type_parameter_is_built_once_for_each_type.

Codes: Q25810.

Rulings: E-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

The copying, the names and the report are those of ~S8E44CS (E-019). T comes from the arguments, never from the result. No bounds on T: the body is a pattern. It is in the plan only if the library is written in quartzite (E-Q9).
