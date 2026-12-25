+++
id = "01MAP515S0KYSV9J5BQ194DGCT"
title = "A wrong spelling of an outcome is answered with the one that means it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:12Z"
updated = "2026-12-25T08:28:12Z"
idempotency_key = "plan-1-0-F-078"
aliases = ["plan F-078"]
labels = ["1.0", "area-f", "creates:docs/spec/lithos/registry/spellings.tsv"]
scope = ["crates/regolith/regolith-syntax/src/expr.rs", "crates/quartzite/quartzite-front/src/items/nonespell.rs", "conformance/quartzite/Q10209_try_on_right_of_operator", "docs/spec/lithos/registry/spellings.tsv"]

[[links]]
kind = "blocked-by"
target = "01MAP4YT4RMJ54V0M7Y3DVP0ZA"

[[links]]
kind = "blocked-by"
target = "01MAP5100PMR45MPC8EPZ4M3ZM"

[[acceptance]]
text = "`a + try r(x)` is Q10209 at `try` with the fix `let v = try r(x);`. `u8!?`, `u8!`, `u8!(none | A)`, `Sensor<..>`, `-> never`, `?noreturn`, `u8!noreturn` and `noreturn!E` are rows of the table with the type to write; both sides of their cases hold."
bound = false
+++

Part of: A habit from C, C++, Arduino, Rust or Python is answered with the quartzite form.

Rules: quartzite 2.0, 2.6, 3.0, 23.1.

Red test: conformance/quartzite/Q10209_try_on_right_of_operator.

Codes: Q10209.

`noreturn` stands alone as the result of a function: one check in a type covers the three last rows. The refuse sides of Q10301, Q10318, Q10324 and Q10329 are emitted today by four separate scans.
