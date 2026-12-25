+++
id = "01MAP52CJQ7WWGNKY31PJC5BNX"
title = "`match` on an enum or a number runs the one arm that fits, and no case is missing"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:52Z"
updated = "2026-12-25T08:28:52Z"
idempotency_key = "plan-1-0-E-020"
aliases = ["plan E-020"]
labels = ["1.0", "area-e", "creates:conformance/quartzite/Q25831_match_case_missing/**"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/outcome.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-front/tests/items.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "docs/spec/CODES.md", "docs/spec/quartzite/06_diagnostics/**", "conformance/quartzite/Q25831_match_case_missing/**"]

[[links]]
kind = "blocked-by"
target = "01MAP50R13M239MF5CHRAEVW6M"

[[links]]
kind = "blocked-by"
target = "01MAP51XKYK61NYXQFVRPJPMNS"

[[links]]
kind = "blocked-by"
target = "01MAP51ZEZAR3GT3EWTJBDA0MV"

[[acceptance]]
text = "`match m { .disarmed => a, .armed => b, .failsafe => c }` gives the table values; without `.failsafe` it is refused at `match` and the message names `.failsafe`; an arm that no value reaches is refused at the arm."
bound = false
+++

Part of: A function has branches, loops, calls and handles, and a call is what the header says.

Rules: 6; 3.1; 23.1.

Red test: quartzite-front::items::a_match_that_leaves_out_an_enum_case_names_it.

Rulings: E-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

parse_match in outcome.rs reads arms for a spelling check only. The range of the name inside an arm is a ticket of area N. Patterns: `.name`, a value, `a..=b`, several with `|`, the rest `_`.
