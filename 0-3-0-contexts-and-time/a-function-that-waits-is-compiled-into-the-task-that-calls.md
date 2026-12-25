+++
id = "01MAP52C8RQK90CFQB52Y72WGS"
title = "A function that waits is compiled into the task that calls it, and a limit can stand around the call"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:51Z"
updated = "2026-12-25T08:28:51Z"
idempotency_key = "plan-1-0-C-048"
aliases = ["plan C-048"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/waits.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/tests/waits.rs"]

[[links]]
kind = "blocked-by"
target = "01MANVH21QDDTK16Y4QZS1H9GF"

[[links]]
kind = "blocked-by"
target = "01MANVH9QZG1D8FH12KDBQVA4G"

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[links]]
kind = "blocked-by"
target = "01MAP520XQQ3GRZ2RH0BM74W1W"

[[links]]
kind = "blocked-by"
target = "01MAP529J43D0N55NFFWMXJ79E"

[[acceptance]]
text = "A function with a wait, called at two places of one task, has two places to resume. `read_all() within 5ms orelse return;` ends the inner wait at the outer limit and runs the cleanups of the function first."
bound = false
+++

Part of: A task can wait, and no wait lasts for ever unseen.

Rules: 15.4; 21.1.

Red test: quartzite-mid::waits.rs::a_waiting_function_called_twice_has_two_resume_points.

Copy the body into the frame of its caller; no second frame and no function pointer. The inner wait takes the smaller of its own limit and what is left of the outer one.
