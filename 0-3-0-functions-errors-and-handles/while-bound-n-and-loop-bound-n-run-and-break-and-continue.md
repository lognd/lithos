+++
id = "01MAP5280GGR6HM5ZRAHG8TABZ"
title = "`while .. bound n` and `loop bound n` run, and `break` and `continue` leave or repeat them"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:47Z"
updated = "2026-12-25T08:28:47Z"
idempotency_key = "plan-1-0-E-016"
aliases = ["plan E-016"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51VXXH3VP5Y2HFBSDK56A"

[[acceptance]]
text = "A search for the first zero in a table of 64 gives the right place in the interpreter, once with `while .. bound 64` and once with `loop bound 64` and `break`, and each unit carries the bound 64."
bound = false
+++

Part of: A function has branches, loops, calls and handles, and a call is what the header says.

Rules: 21.3.

Red test: quartzite-mid::body::a_while_with_a_bound_stops_at_the_break.

Which loops need a bound, and what happens when it is reached, is area C (Q34203 to Q34245). A name that the loop stores into has its declared interval at the loop head. Without a bound: the outermost loop of a background task only.
