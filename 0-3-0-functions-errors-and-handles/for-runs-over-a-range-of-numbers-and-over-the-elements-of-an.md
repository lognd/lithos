+++
id = "01MAP51VXXH3VP5Y2HFBSDK56A"
title = "`for` runs over a range of numbers and over the elements of an array"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:35Z"
updated = "2026-12-25T08:28:35Z"
idempotency_key = "plan-1-0-E-015"
aliases = ["plan E-015"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50NCRFSMW2MXVNCD82JSF"

[[links]]
kind = "blocked-by"
target = "01MAP50NNNFC3R0T9RJKBT9SK5"

[[acceptance]]
text = "`for i in 0..8 { s = s +% a[i]; }` and `for x in a { .. }` over a constant table, with a static `s`, give the sum of the table in the interpreter; `a[i]` needs no test, and the unit carries the loop bound 8."
bound = false
+++

Part of: A function has branches, loops, calls and handles, and a call is what the header says.

Rules: 21.3; 14.0.

Red test: quartzite-mid::body::a_for_over_a_range_carries_its_bound.

The bound comes from the interval of the range (BoundKind::Count); an end that is a value counts with its greatest value. The name of the loop cannot be stored into. `var` and arrays in RAM are area N and wait for this ticket.
