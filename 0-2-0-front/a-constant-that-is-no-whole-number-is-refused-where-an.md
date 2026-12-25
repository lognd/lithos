+++
id = "01MAP51RNV0NJY6YK08Y2TA2FH"
title = "A constant that is no whole number is refused where an integer is declared"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:31Z"
updated = "2026-12-25T08:28:31Z"
idempotency_key = "plan-1-0-F-142"
aliases = ["plan F-142"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/constval.rs", "crates/quartzite/quartzite-front/src/items/fneval.rs", "crates/quartzite/qz/tests/fn_cases_full.rs"]

[[acceptance]]
text = "`const z_steps: u16 = 200*8/3;` is Q25103 with the value 533.33 and the fix `(200*8/3).to(u16, .round)`; `200*9/3` passes and is 600."
bound = false
+++

Part of: Numbers, truth values and words are settled for 1.0.

Rules: quartzite 2.3, 3.1.

Red test: conformance/quartzite/Q25103_const_not_integer.

Codes: Q25103.

C cuts the fraction off without a word. The exact value is at hand (rat.rs); the case is full and ends as `not built` today.
