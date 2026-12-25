+++
id = "01MAP54ZWN775W8ASK5DEGWHDN"
title = "`std.math.quat` turns a vector, joins two rotations and follows a rate, and stays a rotation"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:17Z"
updated = "2026-12-25T08:30:17Z"
idempotency_key = "plan-1-0-D-186"
aliases = ["plan D-186"]
labels = ["1.0", "area-d", "creates:packages/std.math/**", "creates:tools/std_reference.py"]
scope = ["packages/std.math/**", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP528PV8X4SKVFAARBVKG7C"

[[links]]
kind = "blocked-by"
target = "01MAP54W15VB8RVXH47B7C7865"

[[acceptance]]
text = "After a million steps with random rates the length differs from 1 by less than 1e-5. Turning a vector equals the rotation matrix of a reference in double precision within the stated error, and forward and back gives the vector again."
bound = false
+++

Part of: Tables, check sums, elementary functions, numbers from text and rotations come from std.

Rules: quartzite 14.5.

Red test: packages/std.math/tests/quat.qz.

Ruled for M5. State the convention in the first line (body to world, scalar first), since libraries differ. Renormalise with one Newton step, not with a square root.
