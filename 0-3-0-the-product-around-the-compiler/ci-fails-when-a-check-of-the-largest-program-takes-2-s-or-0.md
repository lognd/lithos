+++
id = "01MAP53FZS3K8QV5A36QKXG9AB"
title = "CI fails when a check of the largest program takes 2 s, or 0.3 s after a change of one line"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:28Z"
updated = "2026-12-25T08:29:28Z"
idempotency_key = "plan-1-0-D-261"
aliases = ["plan D-261"]
labels = ["1.0", "area-d", "creates:tools/speed.py", "creates:tools/tests/test_speed.py"]
scope = [".github/workflows/ci.yml", "tools/speed.py", "tools/tests/test_speed.py"]

[[acceptance]]
text = "The job times optimised builds of cup and qz on bldc_esc, quad_fc and grow_node: first check, check after one changed line of the program, after one changed line of the board. The middle of five runs counts; over 2 s or 0.3 s the job is red. The last 30 results are kept as a table."
bound = false
+++

Part of: Each promise that a machine can check is checked on every change or every night.

Rules: 1.0/00_scope.md X6.

Red test: tools/tests/test_speed.py::test_a_slow_check_is_red.

Not optimised, the slowest board needs 0.41 s and the slowest program 0.13 s today, so there is room; the checks of 1.0 will take it. Area U wants its limit of 0.2 s for a board in this job.
