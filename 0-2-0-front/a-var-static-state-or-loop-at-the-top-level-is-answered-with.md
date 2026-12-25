+++
id = "01MAP517EC8MTMR8B1YPSG9V6R"
title = "A `var`, `static`, `state` or `loop` at the top level is answered with where it belongs"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:14Z"
updated = "2026-12-25T08:28:14Z"
idempotency_key = "plan-1-0-F-077"
aliases = ["plan F-077"]
labels = ["1.0", "area-f", "creates:docs/spec/lithos/registry/spellings.tsv"]
scope = ["crates/regolith/regolith-syntax/src/check.rs", "conformance/quartzite/Q20303_spelling_static_immutable", "conformance/quartzite/Q10341_spelling_top_level_var", "docs/spec/lithos/registry/spellings.tsv"]

[[links]]
kind = "blocked-by"
target = "01MAP5100PMR45MPC8EPZ4M3ZM"

[[acceptance]]
text = "`static count: u16 = 0;`, `var count: u16 = 0;`, `state x: u8 = 0;` and `loop { }` between the items each give one message: move it into the task, or write `const`, `let` or `shared`, with the line for the case at hand."
bound = false
+++

Part of: A habit from C, C++, Arduino, Rust or Python is answered with the quartzite form.

Rules: quartzite 2.6; 19.1.

Red test: qz::first_mistakes::a_global_variable_is_answered.

The global variable is the most common C habit of all. A `static` that some task writes becomes `shared`; one that nobody writes becomes `const`.
