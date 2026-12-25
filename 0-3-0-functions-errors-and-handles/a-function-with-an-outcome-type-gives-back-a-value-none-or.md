+++
id = "01MAP5216QRM4SXNKSEJ9CCV37"
title = "A function with an outcome type gives back a value, `none` or an error of its set"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:40Z"
updated = "2026-12-25T08:28:40Z"
idempotency_key = "plan-1-0-E-032"
aliases = ["plan E-032"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/outcome.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/outcome.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51ZEZAR3GT3EWTJBDA0MV"

[[links]]
kind = "blocked-by"
target = "01MAP520B0BTWTZRKNY3KM6JG6"

[[acceptance]]
text = "`return raw;`, `return none;` and `return error.Timeout;` fit `?u8!Timeout`; `return error.Crc;` there is refused at `error.Crc` with the edit that puts it into the set; `return none;` in a function without a `?` is refused at `none`."
bound = false
+++

Part of: An outcome is one flat value from the function that returns it to the place that handles it.

Rules: 15.5; 23.1.

Red test: quartzite-front::outcome::a_return_fits_the_outcome_of_its_function.

Rulings: E-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

plain_of in items/decl.rs strips the outcome from the type today. The four coercions stand in 15.5: a value, a smaller set, a none, and both. `none` takes its type from the place where it stands.
