+++
id = "01MAP509PBT0RP6XJ4V4CDQ9A5"
title = "A `run` line that passes the wrong kind of thing to a parameter is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z7WEFRGT0HZ5J31HK596"
reporter = "logandapp"
created = "2026-12-25T08:27:43Z"
updated = "2026-12-25T08:27:43Z"
idempotency_key = "plan-1-0-N-006"
aliases = ["plan N-006"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-front/tests/handles.rs", "conformance/quartzite/Q25205_quantity_type_mismatch*/**"]

[[acceptance]]
text = "`run blink(board.iwdg)`, `run blink(cause)`, a pin for a `Sensor` parameter and a pin for a `Pwm` parameter are Q25205 at the argument and name the type wanted and the type given."
bound = false
+++

Part of: The first programs can write the numbers of their first page.

Rules: 7.1; 20.1.

Red test: quartzite-front::handles::a_run_argument_of_another_type_is_refused.

Codes: Q25205.

Today: R20201, `tool defect`, a bare exit 3. lower.rs:359 says that the front does not check this. A wrong COUNT of arguments has no code yet (N-Q5), leave it `not built`.
