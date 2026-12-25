+++
id = "01MAP54XY5FCRM382YFYWVVGQX"
title = "Each foreign spelling has an explanation of its own beside the code that they share"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:15Z"
updated = "2026-12-25T08:30:15Z"
idempotency_key = "plan-1-0-D-243"
aliases = ["plan D-243"]
labels = ["1.0", "area-d", "creates:tools/explain.py", "creates:tools/tests/test_explain.py"]
scope = ["tools/explain.py", "tools/tests/test_explain.py"]

[[links]]
kind = "blocked-by"
target = "01MAP5100PMR45MPC8EPZ4M3ZM"

[[links]]
kind = "blocked-by"
target = "01MAP54RPACJC5YXYBJQH1ZQQ0"

[[acceptance]]
text = "For each row of the table: what people write, where it comes from, what to write here, with one line of each. The key is the spelling, so `lithos explain R10214 delay` prints that row and nothing else."
bound = false
+++

Part of: Every code has an explanation with a wrong and a right program.

Rules: lithos 4.11.

Red test: tools/tests/test_explain.py::test_each_foreign_spelling_has_a_row.
