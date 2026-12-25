+++
id = "01MAP53JM6MNSWBYHMSWG8TNGC"
title = "Two tasks can be inside one function at the same time"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:31Z"
updated = "2026-12-25T08:46:00Z"
idempotency_key = "plan-1-0-E-018"
aliases = ["plan E-018"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/fnlower.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEKF75F4Y1S4MQXCES50"

[[links]]
kind = "blocked-by"
target = "01MAP50NCRFSMW2MXVNCD82JSF"

[[links]]
kind = "blocked-by"
target = "01MAP51ZEZAR3GT3EWTJBDA0MV"

[[links]]
kind = "blocked-by"
target = "01MAP5X5GMPFT78J7WR7CKXWVT"

[[acceptance]]
text = "A function f that calls g is built; when a second run of f starts at any instruction of the first one, both give the values of the table."
bound = false
+++

Part of: A function has branches, loops, calls and handles, and a call is what the header says.

Rules: 15.1; 29.5.

Red test: quartzite-mid::fnlower::two_runs_of_a_function_keep_their_inner_results_apart.

Trap: body/call.rs keeps the result block of a call in .bss, one for each call site. That holds in a task body and is wrong in a function, which two tasks can be inside at once: use a stack slot there (Op::SlotAddr).
