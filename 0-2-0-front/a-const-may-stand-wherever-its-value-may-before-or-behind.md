+++
id = "01MAP51HGA0PQG1DR78QA439SV"
title = "A `const` may stand wherever its value may, before or behind its line and in any file"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:24Z"
updated = "2026-12-25T08:28:24Z"
idempotency_key = "plan-1-0-F-091"
aliases = ["plan F-091"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/constval.rs", "crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/tests/items.rs"]

[[acceptance]]
text = "With `const period = 500ms;` the line `run blink(board.led) every period budget 20us;` gives the same image as the literal, whether the const stands above, below, in `a.qz` or in `z.qz`; the same for a policy bound, a `take` argument and an array length."
bound = false
+++

Part of: A name means one thing, and an unknown one is answered with the nearest.

Rules: quartzite 11, 19.1; N14-L443.

Red test: quartzite-front::items::a_const_is_read_in_every_file_order.

Today `every period` is `not built`. Tasks and functions are already found in any order and file; a second pass over the consts comes before all readers of values.
